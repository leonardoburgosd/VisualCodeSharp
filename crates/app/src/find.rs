//! Buscador flotante del editor (estilo VS Code).
//!
//! Contiene la lógica pura de búsqueda y reemplazo (mayúsculas, palabra
//! completa, expresión regular, conservar mayúsculas y grupos `$1`), la
//! búsqueda en la solución o carpeta en un hilo de trabajo y el dibujo del
//! widget anclado a la esquina superior derecha del editor.

use std::path::{Path, PathBuf};
use std::time::Duration;

use eframe::egui::{
    self, Color32, FontId, Id, Order, Pos2, Rect, RichText, Stroke, Vec2,
};
use regex::RegexBuilder;

use crate::icons::{self, Icon};
use crate::theme;

pub const MAX_FILES: usize = 2000;
pub const MAX_RESULTS: usize = 5000;

const WIDGET_MAX_WIDTH: f32 = 340.0;
const MARGIN: f32 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FindOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub preserve_case: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FindScope {
    #[default]
    Document,
    Solution,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindFocus {
    Search,
    Replace,
    Editor,
}

#[derive(Clone, Debug)]
pub struct FindHit {
    pub line: usize,
    pub col: usize,
    pub end_col: usize,
    pub line_text: String,
}

#[derive(Clone, Debug)]
pub struct FileMatches {
    pub path: PathBuf,
    pub relative: String,
    pub hits: Vec<FindHit>,
}

pub struct SolutionSearchOutcome {
    pub generation: u64,
    pub files: Vec<FileMatches>,
    pub total: usize,
    pub truncated: bool,
}

pub struct FindWidget {
    pub open: bool,
    pub replace_visible: bool,
    pub query: String,
    pub replacement: String,
    pub options: FindOptions,
    pub scope: FindScope,
    /// Coincidencias del documento activo (índices de `char`).
    pub matches: Vec<(usize, usize)>,
    /// Índice en `matches` de la coincidencia actual.
    pub current: Option<usize>,
    /// Error de la última operación (por ejemplo expresión regular inválida).
    pub error: Option<String>,
    /// Mensaje informativo de la última operación.
    pub notice: Option<String>,
    pub focus: FindFocus,
    /// Petición de foco pendiente para el próximo dibujo.
    pub focus_request: Option<FindFocus>,
    /// Resultados de la búsqueda en la solución o carpeta.
    pub results: Vec<FileMatches>,
    pub results_total: usize,
    pub results_truncated: bool,
    pub searching: bool,
    pub generation: u64,
    /// Firma de la última búsqueda (documento, revisión, consulta, opciones y ámbito).
    pub last_sig: Option<(String, u64, String, FindOptions, FindScope)>,
}

impl Default for FindWidget {
    fn default() -> Self {
        Self {
            open: false,
            replace_visible: false,
            query: String::new(),
            replacement: String::new(),
            options: FindOptions::default(),
            scope: FindScope::Document,
            matches: Vec::new(),
            current: None,
            error: None,
            notice: None,
            focus: FindFocus::Editor,
            focus_request: None,
            results: Vec::new(),
            results_total: 0,
            results_truncated: false,
            searching: false,
            generation: 0,
            last_sig: None,
        }
    }
}

impl FindWidget {
    pub fn close(&mut self) {
        self.open = false;
        self.matches.clear();
        self.current = None;
        self.error = None;
        self.notice = None;
        self.results.clear();
        self.results_total = 0;
        self.results_truncated = false;
        self.searching = false;
        self.last_sig = None;
        self.focus_request = None;
    }

    pub fn open_with(&mut self, focus_replace: bool) {
        self.open = true;
        self.replace_visible = focus_replace;
        self.error = None;
        self.notice = None;
        self.focus = if focus_replace {
            FindFocus::Replace
        } else {
            FindFocus::Search
        };
        self.focus_request = Some(self.focus);
        self.last_sig = None;
    }
}

pub enum FindAction {
    Close,
    Next,
    Previous,
    Replace,
    ReplaceAll,
    OpenResult {
        path: PathBuf,
        line: usize,
        col: usize,
        end_col: usize,
    },
}

pub struct FindWidgetOutcome {
    pub action: Option<FindAction>,
    pub changed: bool,
}

// ------------------------------------------------------------------ pure logic

fn fold_char(c: char, case_sensitive: bool) -> char {
    if case_sensitive {
        c
    } else {
        c.to_lowercase().next().unwrap_or(c)
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn word_bounded(chars: &[char], start: usize, end: usize) -> bool {
    let before = start > 0 && is_word(chars[start - 1]);
    let after = end < chars.len() && is_word(chars[end]);
    !before && !after
}

fn regex_for(query: &str, options: &FindOptions) -> Result<regex::Regex, String> {
    // `(?m)` hace que `^` y `$` se refieran al inicio y al final de cada línea.
    RegexBuilder::new(&format!("(?m){query}"))
        .case_insensitive(!options.case_sensitive)
        .build()
        .map_err(|_| "Expresión regular no válida".to_string())
}

/// Devuelve las coincidencias no solapadas de `query` en `text` como rangos de
/// índices de `char` ordenados.
pub fn find_matches(
    text: &str,
    query: &str,
    options: &FindOptions,
) -> Result<Vec<(usize, usize)>, String> {
    if query.is_empty() {
        return Ok(Vec::new());
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<(usize, usize)> = Vec::new();
    if options.regex {
        let re = regex_for(query, options)?;
        for m in re.find_iter(text) {
            if m.start() == m.end() {
                continue;
            }
            let start = text[..m.start()].chars().count();
            let end = start + text[m.start()..m.end()].chars().count();
            if end > chars.len() {
                continue;
            }
            if options.whole_word && !word_bounded(&chars, start, end) {
                continue;
            }
            out.push((start, end));
        }
        return Ok(out);
    }
    let needle: Vec<char> = query
        .chars()
        .map(|c| fold_char(c, options.case_sensitive))
        .collect();
    let folded: Vec<char> = chars
        .iter()
        .map(|c| fold_char(*c, options.case_sensitive))
        .collect();
    if needle.is_empty() || needle.len() > folded.len() {
        return Ok(out);
    }
    let mut i = 0usize;
    while i + needle.len() <= folded.len() {
        if folded[i..i + needle.len()] == needle[..] {
            let end = i + needle.len();
            if !options.whole_word || word_bounded(&chars, i, end) {
                out.push((i, end));
            }
            i = end;
        } else {
            i += 1;
        }
    }
    Ok(out)
}

/// Aplica la opción `AB` (conservar mayúsculas) al texto de reemplazo.
pub fn apply_preserve_case(matched: &str, replacement: &str) -> String {
    let letters: Vec<char> = matched.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.is_empty() {
        return replacement.to_string();
    }
    if letters.iter().all(|c| c.is_uppercase()) {
        return replacement.to_uppercase();
    }
    if let Some(first) = letters.first() {
        if first.is_uppercase() {
            let mut chars = replacement.chars();
            if let Some(c) = chars.next() {
                let mut out = c.to_uppercase().to_string();
                out.extend(chars);
                return out;
            }
        }
    }
    replacement.to_string()
}

/// Construye el texto de reemplazo de cada coincidencia, en el mismo orden que
/// `matches`.
pub fn build_replacements(
    text: &str,
    query: &str,
    replacement: &str,
    options: &FindOptions,
    matches: &[(usize, usize)],
) -> Result<Vec<String>, String> {
    let chars: Vec<char> = text.chars().collect();
    if options.regex {
        let re = regex_for(query, options)?;
        let mut map: std::collections::HashMap<usize, String> = std::collections::HashMap::new();
        for caps in re.captures_iter(text) {
            let Some(m) = caps.get(0) else { continue };
            if m.start() == m.end() {
                continue;
            }
            let start = text[..m.start()].chars().count();
            let end = start + text[m.start()..m.end()].chars().count();
            if options.whole_word && !word_bounded(&chars, start, end) {
                continue;
            }
            let mut expanded = String::new();
            caps.expand(replacement, &mut expanded);
            let matched: String = chars[start..end].iter().collect();
            let value = if options.preserve_case {
                apply_preserve_case(&matched, &expanded)
            } else {
                expanded
            };
            map.insert(start, value);
        }
        Ok(matches
            .iter()
            .map(|(start, _)| {
                map.get(start)
                    .cloned()
                    .unwrap_or_else(|| replacement.to_string())
            })
            .collect())
    } else {
        Ok(matches
            .iter()
            .map(|(start, end)| {
                let matched: String = chars[*start..*end].iter().collect();
                if options.preserve_case {
                    apply_preserve_case(&matched, replacement)
                } else {
                    replacement.to_string()
                }
            })
            .collect())
    }
}

fn assemble_replacement(
    text: &str,
    matches: &[(usize, usize)],
    replacements: &[String],
) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut last = 0usize;
    for ((start, end), replacement) in matches.iter().zip(replacements.iter()) {
        out.extend(&chars[last..*start]);
        out.push_str(replacement);
        last = *end;
    }
    out.extend(&chars[last..]);
    out
}

/// Reemplaza las coincidencias indicadas de `text` y devuelve el texto nuevo y
/// el número de reemplazos. Con `only` se reemplaza solo esa coincidencia.
pub fn replace_in_text(
    text: &str,
    query: &str,
    replacement: &str,
    options: &FindOptions,
    only: Option<(usize, usize)>,
) -> Result<(String, usize), String> {
    let all = find_matches(text, query, options)?;
    let selected: Vec<(usize, usize)> = match only {
        Some(range) => all.into_iter().filter(|m| *m == range).collect(),
        None => all,
    };
    if selected.is_empty() {
        return Ok((text.to_string(), 0));
    }
    let replacements = build_replacements(text, query, replacement, options, &selected)?;
    Ok((assemble_replacement(text, &selected, &replacements), selected.len()))
}

/// Índice de la siguiente coincidencia a partir de `anchor` (índice de `char`),
/// con salto circular. `forward = false` busca hacia atrás.
pub fn pick_match_from(
    matches: &[(usize, usize)],
    anchor: usize,
    forward: bool,
) -> Option<usize> {
    if matches.is_empty() {
        return None;
    }
    if forward {
        matches
            .iter()
            .position(|(start, _)| *start >= anchor)
            .or(Some(0))
    } else {
        matches
            .iter()
            .rposition(|(start, _)| *start <= anchor)
            .or(Some(matches.len() - 1))
    }
}

pub fn next_index(current: Option<usize>, total: usize, forward: bool) -> Option<usize> {
    if total == 0 {
        return None;
    }
    Some(match current {
        Some(i) if forward => (i + 1) % total,
        Some(i) => (i + total - 1) % total,
        None if forward => 0,
        None => total - 1,
    })
}

// ------------------------------------------------------------------ solution search

const ALLOWED_EXTS: &[&str] = &[
    "cs", "csproj", "sln", "razor", "xaml", "json", "xml", "md", "txt", "config", "props",
    "targets", "css", "html", "js", "ts",
];

/// Recorre los archivos de `root` y devuelve las coincidencias agrupadas por
/// archivo, con los límites de `MAX_FILES` y `MAX_RESULTS`.
pub fn search_solution(
    root: &Path,
    query: &str,
    options: &FindOptions,
    generation: u64,
) -> SolutionSearchOutcome {
    let mut files = Vec::new();
    let mut total = 0usize;
    let mut scanned = 0usize;
    let mut truncated = false;
    if query.is_empty() {
        return SolutionSearchOutcome {
            generation,
            files,
            total,
            truncated,
        };
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if scanned >= MAX_FILES || total >= MAX_RESULTS {
            truncated = true;
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        paths.sort();
        for path in paths {
            if scanned >= MAX_FILES || total >= MAX_RESULTS {
                truncated = true;
                break;
            }
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();
            if path.is_dir() {
                if name.starts_with('.')
                    || matches!(name.as_str(), "bin" | "obj" | "node_modules")
                {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase())
                .unwrap_or_default();
            if !ALLOWED_EXTS.contains(&ext.as_str()) {
                continue;
            }
            scanned += 1;
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut hits = Vec::new();
            for (line_no, raw_line) in text.split_inclusive('\n').enumerate() {
                let line_content = raw_line.trim_end_matches(['\r', '\n']);
                if let Ok(line_matches) = find_matches(line_content, query, options) {
                    for (start, end) in line_matches {
                        if total >= MAX_RESULTS {
                            truncated = true;
                            break;
                        }
                        hits.push(FindHit {
                            line: line_no,
                            col: start,
                            end_col: end,
                            line_text: line_content.to_string(),
                        });
                        total += 1;
                    }
                }
                if truncated {
                    break;
                }
            }
            if !hits.is_empty() {
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join("\\");
                files.push(FileMatches {
                    path,
                    relative,
                    hits,
                });
            }
            if truncated {
                break;
            }
        }
    }
    SolutionSearchOutcome {
        generation,
        files,
        total,
        truncated,
    }
}

// ------------------------------------------------------------------ widget

fn field(ui: &mut egui::Ui, value: &mut String, id: Id, hint: &str, width: f32) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .id(id)
            .desired_width(width)
            .font(FontId::proportional(12.0))
            .hint_text(RichText::new(hint).size(12.0).color(theme::current().text_faint))
            .text_color(theme::current().text)
            .background_color(theme::current().ide_bg)
            .margin(egui::Margin::symmetric(6, 4)),
    )
}

fn toggle_button(ui: &mut egui::Ui, label: &str, active: bool, tooltip: &str) -> bool {
    let color = if active { theme::current().accent } else { theme::current().text_dim };
    let fill = if active {
        Color32::from_rgba_unmultiplied(0x8B, 0x6B, 0xFF, 36)
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if active {
        Stroke::new(1.0_f32, theme::current().accent)
    } else {
        Stroke::NONE
    };
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(color))
            .fill(fill)
            .stroke(stroke)
            .corner_radius(3.0)
            .min_size(Vec2::new(22.0, 20.0)),
    )
    .on_hover_text(tooltip)
    .clicked()
}

fn text_button(
    ui: &mut egui::Ui,
    label: &str,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let color = if enabled {
        theme::current().text
    } else {
        theme::current().text_faint
    };
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(label).size(10.5).color(color))
            .fill(theme::current().chrome_bg)
            .stroke(Stroke::new(1.0_f32, theme::current().border))
            .corner_radius(3.0)
            .min_size(Vec2::new(0.0, 20.0)),
    )
    .on_hover_text(tooltip)
}

fn icon_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, active: bool) -> bool {
    let color = if active {
        theme::current().text_bright
    } else {
        theme::current().text_dim
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
    }
    icons::paint(ui.painter(), rect.shrink(4.0), icon, color);
    response.on_hover_text(tooltip).clicked()
}

fn select_all_text(ctx: &egui::Context, id: Id, chars: usize) {
    if let Some(mut state) = egui::text_edit::TextEditState::load(ctx, id) {
        state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(chars),
        )));
        state.store(ctx, id);
    }
}

fn count_summary(state: &FindWidget) -> Option<(String, bool)> {
    if state.error.is_some() || state.query.is_empty() {
        return None;
    }
    match state.scope {
        FindScope::Solution => {
            if state.searching {
                Some(("Buscando…".to_string(), false))
            } else if state.results_total == 0 {
                Some(("Sin resultados".to_string(), true))
            } else {
                Some((format!("{} resultados", state.results_total), false))
            }
        }
        FindScope::Document => {
            if state.matches.is_empty() {
                Some(("Sin resultados".to_string(), true))
            } else {
                let current = state.current.map(|i| i + 1).unwrap_or(1);
                Some((format!("{current} de {}", state.matches.len()), false))
            }
        }
    }
}

/// Dibuja el widget flotante en la esquina superior derecha del editor.
pub fn show_widget(
    ctx: &egui::Context,
    editor_rect: Option<Rect>,
    state: &mut FindWidget,
    scope_label: Option<&str>,
) -> FindWidgetOutcome {
    let mut outcome = FindWidgetOutcome {
        action: None,
        changed: false,
    };
    if !state.open {
        return outcome;
    }
    // Si el ámbito ya no está disponible, vuelve al documento actual.
    if scope_label.is_none() && state.scope != FindScope::Document {
        state.scope = FindScope::Document;
        state.last_sig = None;
        outcome.changed = true;
    }
    let area = editor_rect.unwrap_or_else(|| ctx.screen_rect());
    let width = WIDGET_MAX_WIDTH
        .min((area.width() - MARGIN * 2.0).max(240.0))
        .max(240.0);
    let pos = Pos2::new(
        (area.right() - width - MARGIN).max(area.left() + MARGIN),
        area.top() + MARGIN,
    );
    let inner_w = width - 16.0;

    // Escape con el foco en un campo del widget.
    if matches!(state.focus, FindFocus::Search | FindFocus::Replace)
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        outcome.action = Some(FindAction::Close);
        return outcome;
    }

    let frame = egui::Frame::NONE
        .fill(theme::current().panel_bg)
        .stroke(Stroke::new(1.0_f32, theme::current().border))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(8))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(120),
        });

    egui::Area::new(Id::new("vcs_find_widget"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            frame.show(ui, |ui| {
                ui.set_width(inner_w);
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 3.0);

                // Fila 1: alternar reemplazo, buscar, recuento, anterior, siguiente, cerrar.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    let toggle_icon = if state.replace_visible {
                        Icon::ChevronUp
                    } else {
                        Icon::ChevronDown
                    };
                    if icon_button(
                        ui,
                        toggle_icon,
                        "Mostrar u ocultar el reemplazo (Ctrl+H)",
                        state.replace_visible,
                    ) {
                        state.replace_visible = !state.replace_visible;
                    }
                    let search_id = Id::new("vcs_find_search");
                    let summary = count_summary(state);
                    // Solo se reserva el ancho del recuento cuando se dibuja, para
                    // que el campo llene la fila y el margen derecho sea igual al izquierdo.
                    let summary_w = summary
                        .as_ref()
                        .map(|(text, _)| {
                            ui.fonts(|fonts| {
                                fonts
                                    .layout_no_wrap(
                                        text.clone(),
                                        FontId::proportional(10.5),
                                        theme::current().text_dim,
                                    )
                                    .size()
                                    .x
                            })
                        })
                        .unwrap_or(0.0);
                    let gaps = if summary.is_some() { 5.0 } else { 4.0 };
                    let field_w =
                        (inner_w - 20.0 * 4.0 - gaps * 2.0 - summary_w).max(90.0);
                    let search_edit = field(ui, &mut state.query, search_id, "Buscar...", field_w);
                    if search_edit.changed() {
                        outcome.changed = true;
                    }
                    if search_edit.has_focus() {
                        state.focus = FindFocus::Search;
                    }
                    if state.focus_request == Some(FindFocus::Search)
                        && search_edit.has_focus()
                    {
                        state.focus_request = None;
                    }
                    if let Some((summary, warning)) = summary {
                        ui.label(
                            RichText::new(summary)
                                .size(10.5)
                                .color(if warning {
                                    theme::current().warning
                                } else {
                                    theme::current().text_dim
                                }),
                        );
                    }
                    let scope_solution = state.scope == FindScope::Solution;
                    if icon_button(ui, Icon::ArrowUp, "Coincidencia anterior (Shift+Enter)", false) {
                        outcome.action = Some(FindAction::Previous);
                    }
                    if icon_button(ui, Icon::ArrowDown, "Coincidencia siguiente (Enter)", false) {
                        outcome.action = Some(FindAction::Next);
                    }
                    if icon_button(ui, Icon::Close, "Cerrar (Esc)", false) {
                        outcome.action = Some(FindAction::Close);
                    }
                    if state.focus_request == Some(FindFocus::Search) {
                        search_edit.request_focus();
                        select_all_text(ctx, search_id, state.query.chars().count());
                        state.focus_request = None;
                    }
                    if search_edit.has_focus() {
                        let (enter, shift, esc) = ui.input(|i| {
                            (
                                i.key_pressed(egui::Key::Enter),
                                i.modifiers.shift,
                                i.key_pressed(egui::Key::Escape),
                            )
                        });
                        if enter && !scope_solution {
                            outcome.action = Some(if shift {
                                FindAction::Previous
                            } else {
                                FindAction::Next
                            });
                        }
                        if esc {
                            outcome.action = Some(FindAction::Close);
                        }
                    }
                });

                // Fila 2: reemplazar.
                if state.replace_visible {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        let replace_id = Id::new("vcs_find_replace");
                        let button_text = |label: &str| {
                            ui.fonts(|fonts| {
                                fonts
                                    .layout_no_wrap(
                                        label.to_string(),
                                        FontId::proportional(10.5),
                                        theme::current().text,
                                    )
                                    .size()
                                    .x
                            })
                        };
                        // Ancho del texto más el relleno horizontal del botón (8 px por lado).
                        let buttons_w = (button_text("Reemplazar") + 16.0)
                            + (button_text("Todo") + 16.0);
                        let field_w = (inner_w - buttons_w - 2.0 * 3.0).max(80.0);
                        let replace_edit = field(
                            ui,
                            &mut state.replacement,
                            replace_id,
                            "Reemplazar...",
                            field_w,
                        );
                        let _ = replace_edit.changed();
                        if replace_edit.has_focus() {
                            state.focus = FindFocus::Replace;
                        }
                        let editable = state.scope == FindScope::Document;
                        let replace_tip = if editable {
                            "Reemplazar (Enter)"
                        } else {
                            "El reemplazo solo está disponible en el documento actual"
                        };
                        let all_tip = if editable {
                            "Reemplazar todo (Ctrl+Alt+Enter)"
                        } else {
                            "El reemplazo solo está disponible en el documento actual"
                        };
                        if text_button(ui, "Reemplazar", editable, replace_tip).clicked() {
                            outcome.action = Some(FindAction::Replace);
                        }
                        if text_button(ui, "Todo", editable, all_tip).clicked() {
                            outcome.action = Some(FindAction::ReplaceAll);
                        }
                        if state.focus_request == Some(FindFocus::Replace) {
                            replace_edit.request_focus();
                            select_all_text(
                                ctx,
                                replace_id,
                                state.replacement.chars().count(),
                            );
                            state.focus_request = None;
                        }
                        if replace_edit.has_focus() {
                            let (enter, ctrl_alt, esc) = ui.input(|i| {
                                (
                                    i.key_pressed(egui::Key::Enter),
                                    i.modifiers.command && i.modifiers.alt,
                                    i.key_pressed(egui::Key::Escape),
                                )
                            });
                            if enter && editable {
                                outcome.action = Some(if ctrl_alt {
                                    FindAction::ReplaceAll
                                } else {
                                    FindAction::Replace
                                });
                            }
                            if esc {
                                outcome.action = Some(FindAction::Close);
                            }
                        }
                    });
                }

                // Fila 3: opciones y ámbito.
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if toggle_button(
                        ui,
                        "Aa",
                        state.options.case_sensitive,
                        "Coincidir mayúsculas y minúsculas",
                    ) {
                        state.options.case_sensitive = !state.options.case_sensitive;
                        state.last_sig = None;
                        outcome.changed = true;
                    }
                    if toggle_button(
                        ui,
                        "ab",
                        state.options.whole_word,
                        "Solo palabras completas",
                    ) {
                        state.options.whole_word = !state.options.whole_word;
                        state.last_sig = None;
                        outcome.changed = true;
                    }
                    if toggle_button(
                        ui,
                        ".*",
                        state.options.regex,
                        "Usar expresión regular",
                    ) {
                        state.options.regex = !state.options.regex;
                        state.last_sig = None;
                        outcome.changed = true;
                    }
                    if state.replace_visible
                        && toggle_button(
                            ui,
                            "AB",
                            state.options.preserve_case,
                            "Conservar mayúsculas y minúsculas en el reemplazo",
                        )
                    {
                        state.options.preserve_case = !state.options.preserve_case;
                        state.last_sig = None;
                        outcome.changed = true;
                    }
                    let scope_text = match state.scope {
                        FindScope::Document => "Documento actual",
                        FindScope::Solution => scope_label.unwrap_or("Documento actual"),
                    };
                    let scope_w = ui.available_width().max(90.0);
                    egui::ComboBox::from_id_salt("vcs_find_scope")
                        .selected_text(RichText::new(scope_text).size(10.5))
                        .width(scope_w)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_label(
                                    state.scope == FindScope::Document,
                                    RichText::new("Documento actual").size(11.0),
                                )
                                .clicked()
                                && state.scope != FindScope::Document
                            {
                                state.scope = FindScope::Document;
                                state.last_sig = None;
                                outcome.changed = true;
                            }
                            if let Some(label) = scope_label {
                                if ui
                                    .selectable_label(
                                        state.scope == FindScope::Solution,
                                        RichText::new(label).size(11.0),
                                    )
                                    .clicked()
                                    && state.scope != FindScope::Solution
                                {
                                    state.scope = FindScope::Solution;
                                    state.last_sig = None;
                                    outcome.changed = true;
                                }
                            }
                        });
                });

                if let Some(error) = &state.error {
                    ui.label(
                        RichText::new(error)
                            .size(10.5)
                            .color(theme::current().warning),
                    );
                } else if let Some(notice) = &state.notice {
                    ui.label(
                        RichText::new(notice)
                            .size(10.5)
                            .color(theme::current().text_dim),
                    );
                }
                if state.scope == FindScope::Solution && state.results_truncated {
                    ui.label(
                        RichText::new(format!(
                            "Se muestran los primeros {MAX_RESULTS} resultados"
                        ))
                        .size(10.5)
                        .color(theme::current().text_faint),
                    );
                }
            });
        });

    // Panel de resultados de la solución o carpeta, debajo del widget.
    if state.open
        && state.scope == FindScope::Solution
        && state.error.is_none()
        && !state.query.is_empty()
    {
        let list_pos = Pos2::new(pos.x, pos.y + if state.replace_visible { 104.0 } else { 74.0 });
        let mut open_result: Option<FindAction> = None;
        egui::Area::new(Id::new("vcs_find_results"))
            .order(Order::Foreground)
            .fixed_pos(list_pos)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(theme::current().panel_bg)
                    .stroke(Stroke::new(1.0_f32, theme::current().border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        if state.searching {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(
                                    RichText::new("Buscando en la solución…")
                                        .size(10.5)
                                        .color(theme::current().text_dim),
                                );
                            });
                        } else if state.results.is_empty() {
                            ui.label(
                                RichText::new("Sin resultados")
                                    .size(10.5)
                                    .color(theme::current().warning),
                            );
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("vcs_find_results_scroll")
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    for file in &state.results {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({})",
                                                file.relative,
                                                file.hits.len()
                                            ))
                                            .size(10.5)
                                            .color(theme::current().text),
                                        );
                                        for hit in &file.hits {
                                            let label = format!(
                                                "{}: {}",
                                                hit.line + 1,
                                                hit.line_text.trim()
                                            );
                                            let response = ui.add(
                                                egui::Label::new(
                                                    RichText::new(label)
                                                        .size(10.5)
                                                        .color(theme::current().text_dim),
                                                )
                                                .sense(egui::Sense::click()),
                                            );
                                            if response.clicked() {
                                                open_result = Some(FindAction::OpenResult {
                                                    path: file.path.clone(),
                                                    line: hit.line,
                                                    col: hit.col,
                                                    end_col: hit.end_col,
                                                });
                                            }
                                        }
                                    }
                                });
                        }
                    });
            });
        if open_result.is_some() {
            outcome.action = open_result;
        }
    }

    // Foco pendiente de la app (por ejemplo al abrir con Ctrl+F antes de dibujar).
    if let Some(target) = state.focus_request.take() {
        let id = match target {
            FindFocus::Search => Some(Id::new("vcs_find_search")),
            FindFocus::Replace => Some(Id::new("vcs_find_replace")),
            FindFocus::Editor => Some(Id::new("vcs_code_editor")),
        };
        if let Some(id) = id {
            ctx.memory_mut(|m| m.request_focus(id));
            if target == FindFocus::Search {
                select_all_text(ctx, id, state.query.chars().count());
            }
        }
    }

    // Mantiene el cursor de texto cuando el ratón está sobre el widget.
    let _ = Duration::from_millis(0);
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts() -> FindOptions {
        FindOptions::default()
    }

    #[test]
    fn plain_matches_case_insensitive_and_sensitive() {
        let text = "Foo foo FOO";
        let all = find_matches(text, "foo", &opts()).unwrap();
        assert_eq!(all, vec![(0, 3), (4, 7), (8, 11)]);
        let mut o = opts();
        o.case_sensitive = true;
        assert_eq!(find_matches(text, "foo", &o).unwrap(), vec![(4, 7)]);
    }

    #[test]
    fn plain_matches_do_not_overlap() {
        let matches = find_matches("aaaa", "aa", &opts()).unwrap();
        assert_eq!(matches, vec![(0, 2), (2, 4)]);
    }

    #[test]
    fn whole_word_requires_boundaries() {
        let mut o = opts();
        o.whole_word = true;
        let matches = find_matches("foo foobar barfoo foo", "foo", &o).unwrap();
        assert_eq!(matches, vec![(0, 3), (18, 21)]);
    }

    #[test]
    fn whole_word_in_regex_mode() {
        let mut o = opts();
        o.regex = true;
        o.whole_word = true;
        let matches = find_matches("a1 a12 xa1 a1", "a\\d", &o).unwrap();
        assert_eq!(matches, vec![(0, 2), (11, 13)]);
    }

    #[test]
    fn regex_matches_and_invalid_expression() {
        let mut o = opts();
        o.regex = true;
        let matches = find_matches("abc 123 a1c", "a\\dc", &o).unwrap();
        assert_eq!(matches, vec![(8, 11)]);
        assert_eq!(
            find_matches("abc", "(", &o).unwrap_err(),
            "Expresión regular no válida"
        );
    }

    #[test]
    fn regex_anchors_work_per_line() {
        let mut o = opts();
        o.regex = true;
        let matches = find_matches("uno\ndos\nuno\n", "^uno$", &o).unwrap();
        assert_eq!(matches, vec![(0, 3), (8, 11)]);
    }

    #[test]
    fn pick_and_next_index_wrap_around() {
        let matches = vec![(2, 4), (8, 10), (20, 22)];
        assert_eq!(pick_match_from(&matches, 0, true), Some(0));
        assert_eq!(pick_match_from(&matches, 5, true), Some(1));
        assert_eq!(pick_match_from(&matches, 30, true), Some(0));
        assert_eq!(pick_match_from(&matches, 0, false), Some(2));
        assert_eq!(next_index(Some(2), 3, true), Some(0));
        assert_eq!(next_index(Some(0), 3, false), Some(2));
        assert_eq!(next_index(None, 0, true), None);
    }

    #[test]
    fn preserve_case_variants() {
        assert_eq!(apply_preserve_case("FOO", "bar"), "BAR");
        assert_eq!(apply_preserve_case("Foo", "bar"), "Bar");
        assert_eq!(apply_preserve_case("foo", "bar"), "bar");
    }

    #[test]
    fn replace_all_and_preserve_case() {
        let (out, count) = replace_in_text("foo Foo FOO", "foo", "bar", &opts(), None).unwrap();
        assert_eq!(count, 3);
        assert_eq!(out, "bar bar bar");
        let mut o = opts();
        o.preserve_case = true;
        let (out, count) = replace_in_text("foo Foo FOO", "foo", "bar", &o, None).unwrap();
        assert_eq!(count, 3);
        assert_eq!(out, "bar Bar BAR");
    }

    #[test]
    fn regex_replacement_expands_groups() {
        let mut o = opts();
        o.regex = true;
        let (out, count) =
            replace_in_text("Juan Perez;Ana Lopez", "(\\w+) (\\w+)", "$2, $1", &o, None).unwrap();
        assert_eq!(count, 2);
        assert_eq!(out, "Perez, Juan;Lopez, Ana");
    }

    #[test]
    fn replace_only_selected_match() {
        let (out, count) =
            replace_in_text("uno dos uno", "uno", "X", &opts(), Some((8, 11))).unwrap();
        assert_eq!(count, 1);
        assert_eq!(out, "uno dos X");
    }

    #[test]
    fn search_solution_groups_by_file_and_skips_build_dirs() {
        let dir = std::env::temp_dir().join(format!("vcs_find_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::write(dir.join("src/a.cs"), "class A { int x = foo; }\n").unwrap();
        std::fs::write(dir.join("src/b.txt"), "foo\nbar foo\n").unwrap();
        std::fs::write(dir.join("bin/out.cs"), "foo\n").unwrap();
        let outcome = search_solution(&dir, "foo", &opts(), 7);
        assert_eq!(outcome.generation, 7);
        assert_eq!(outcome.total, 3);
        assert_eq!(outcome.files.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
