//! Custom code editor widget rendered with egui primitives.
//!
//! It owns cursor/selection interaction, keyboard input, syntax coloured text
//! (from tree-sitter runs), selection, diagnostics squiggles and the caret.
//! Editing semantics (undo, selection, navigation) live in `vcs-core`.

use std::collections::{BTreeMap, BTreeSet};

use eframe::egui::{
    self, Align2, Color32, Event, FontId, Pos2, Rect, Sense, Stroke, TextFormat, Vec2,
};
use vcs_core::Document;
use vcs_csharp::{CodeLens, Diagnostic, UnusedImport};

use crate::highlight::{HighlightState, COL_TEXT};
use crate::icons::{self, Icon};
use crate::theme;


pub const FONT_SIZE: f32 = 15.0;
const TAB_WIDTH: usize = 4;
const PAD_Y: f32 = 8.0;
const TEXT_PAD_LEFT: f32 = 6.0;
const GUTTER_EXTRA: f32 = 48.0;
/// Color del círculo de punto de interrupción y su fondo tenue (spec 077).
const BREAKPOINT_COLOR: Color32 = Color32::from_rgb(0xE5, 0x39, 0x35);
/// Resaltado de la línea detenida por el depurador (spec 077, FR-003).
const DEBUG_STOPPED_ARROW: Color32 = Color32::from_rgb(0xFB, 0xBF, 0x24);
/// Alto de una fila de CodeLens respecto a la altura de una fila de código.
const LENS_SCALE: f32 = 0.8;
const LENS_FONT_SIZE: f32 = 12.0;

#[derive(Clone, Copy, Debug)]
pub struct CompletionRequest {
    pub explicit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompletionAction {
    Move(i32),
    Accept,
    Dismiss,
}

#[derive(Default)]
pub struct EditorOutput {
    pub text_changed: bool,
    pub request_completion: Option<CompletionRequest>,
    pub completion_action: Option<CompletionAction>,
    /// Screen position of the top-left corner of the caret.
    pub cursor_screen_pos: Option<Pos2>,
    pub row_height: f32,
    /// Línea de declaración de la lente pulsada (si tiene referencias).
    pub lens_clicked: Option<usize>,
    pub lens_hovered: bool,
    /// Posición inferior de la línea de declaración, para anclar el panel.
    pub lens_anchor: Option<Pos2>,
    /// Posición inferior de la línea del cursor, para anclar el panel.
    pub cursor_line_bottom: Option<Pos2>,
    /// Rectángulo del editor en pantalla.
    pub editor_rect: Option<Rect>,
    /// Ctrl+clic sobre un símbolo: abrir su definición.
    pub definition_request: bool,
    /// Línea 0-based en la que el usuario pulsó el canalón para alternar un
    /// punto de interrupción (spec 077, FR-002).
    pub toggle_breakpoint: Option<usize>,
    /// Identificador bajo el puntero cuando el depurador está detenido, para
    /// solicitar `evaluate` (spec 077, FR-005).
    pub hovered_debug_word: Option<String>,
    /// Expresión añadida a inspecciones desde el menú contextual (FR-005).
    pub add_watch: Option<String>,
    /// Línea en la que se pulsó la bombilla de acciones rápidas (spec 078).
    pub lightbulb_clicked: Option<usize>,
    /// Rango plegable alternado mediante los botones `−`/`▶` del canalón (spec 078).
    pub toggle_fold: Option<(usize, usize)>,
    /// Clic derecho → **Mostrar jerarquía de llamadas** (spec 078, FR-007).
    pub call_hierarchy_request: bool,
}

/// Estado de depuración y plegado que `editor::show` necesita pintar
/// (specs 077 y 078).
#[derive(Clone, Copy)]
pub struct DebugEditorState<'a> {
    pub breakpoints: &'a BTreeSet<usize>,
    pub stopped_line: Option<usize>,
    pub is_stopped: bool,
    pub hover_value: Option<(&'a str, &'a str)>,
    pub fold_ranges: &'a [FoldRange],
    pub folded: &'a BTreeSet<(usize, usize)>,
    pub diagnostic_lines: &'a BTreeSet<usize>,
}

/// Determina qué línea 0-based corresponde a una coordenada `y` del canalón
/// (función pura y testeable, spec 077).
pub fn gutter_hit(y: f32, text_y: f32, row_h: f32, row_map: &RowMap) -> Option<usize> {
    let row = row_map.row_at_y(y - text_y, row_h)?;
    match row_map.kind(row) {
        RowKind::Line(line) => Some(line),
        RowKind::Lens(_) => None,
    }
}

/// Texto visible de una lente de referencias.
pub fn lens_text(count: usize) -> String {
    match count {
        0 => "0 referencias".to_string(),
        1 => "1 referencia".to_string(),
        n => format!("{n} referencias"),
    }
}

/// Rango plegable de líneas 0-based (ambos extremos inclusive, spec 078).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FoldRange {
    pub start_line: usize,
    pub end_line: usize,
}

/// Calcula los bloques plegables `{ ... }` multilínea ignorando cadenas y
/// comentarios (función pura y testeable, spec 078 FR-008).
pub fn compute_fold_ranges(text: &str) -> Vec<FoldRange> {
    let mut ranges = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut line = 0usize;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut in_string = false;
    let mut in_verbatim = false;
    let mut in_char = false;

    while i < bytes.len() {
        let b = bytes[i];
        let next = bytes.get(i + 1).copied();
        if b == b'\n' {
            line += 1;
            in_line_comment = false;
            i += 1;
            continue;
        }
        if in_line_comment {
            i += 1;
            continue;
        }
        if in_block_comment {
            if b == b'*' && next == Some(b'/') {
                in_block_comment = false;
                i += 2;
            } else {
                i += 1;
            }
            continue;
        }
        if in_verbatim {
            if b == b'"' {
                if next == Some(b'"') {
                    i += 2;
                } else {
                    in_verbatim = false;
                    i += 1;
                }
            } else {
                i += 1;
            }
            continue;
        }
        if in_string {
            if b == b'\\' {
                i += 2;
            } else {
                if b == b'"' {
                    in_string = false;
                }
                i += 1;
            }
            continue;
        }
        if in_char {
            if b == b'\\' {
                i += 2;
            } else {
                if b == b'\'' {
                    in_char = false;
                }
                i += 1;
            }
            continue;
        }

        if b == b'/' && next == Some(b'/') {
            in_line_comment = true;
            i += 2;
        } else if b == b'/' && next == Some(b'*') {
            in_block_comment = true;
            i += 2;
        } else if b == b'@' && next == Some(b'"') {
            in_verbatim = true;
            i += 2;
        } else if b == b'"' {
            in_string = true;
            i += 1;
        } else if b == b'\'' {
            in_char = true;
            i += 1;
        } else if b == b'{' {
            stack.push(line);
            i += 1;
        } else if b == b'}' {
            if let Some(start_line) = stack.pop() {
                if line > start_line {
                    ranges.push(FoldRange {
                        start_line,
                        end_line: line,
                    });
                }
            }
            i += 1;
        } else {
            i += 1;
        }
    }
    ranges.sort_by_key(|r| (r.start_line, r.end_line));
    ranges
}

/// Conjunto de líneas ocultas (interior de rangos plegados, spec 078).
pub fn hidden_lines_for_folds(folded: &BTreeSet<(usize, usize)>) -> BTreeSet<usize> {
    let mut hidden = BTreeSet::new();
    for &(start, end) in folded {
        for line in (start + 1)..=end {
            hidden.insert(line);
        }
    }
    hidden
}

/// Aplica un conjunto de ediciones UTF-16 (`TextEdit`) a un `Document` en un
/// único paso de deshacer (spec 078; constitución §5).
pub fn apply_text_edits_single_undo(doc: &mut Document, edits: &[vcs_csharp::TextEdit]) -> bool {
    if edits.is_empty() {
        return false;
    }
    let mut resolved: Vec<(usize, usize, &str)> = edits
        .iter()
        .map(|edit| {
            let start = doc.roslyn_pos_to_char(edit.start_line, edit.start_col);
            let end = doc.roslyn_pos_to_char(edit.end_line, edit.end_col);
            let (s, e) = if start <= end { (start, end) } else { (end, start) };
            (s, e, edit.new_text.as_str())
        })
        .collect();
    // Ordena de atrás hacia adelante para no desplazar índices.
    resolved.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));

    let mut buffer = doc.text();
    let total_chars = buffer.chars().count();
    for (start_char, end_char, new_text) in resolved {
        let s = start_char.min(total_chars);
        let e = end_char.min(buffer.chars().count());
        if let (Some((sb, _)), Some((eb, _))) = (
            buffer.char_indices().nth(s).or_else(|| {
                if s == buffer.chars().count() {
                    Some((buffer.len(), '\0'))
                } else {
                    None
                }
            }),
            buffer.char_indices().nth(e).or_else(|| {
                if e == buffer.chars().count() {
                    Some((buffer.len(), '\0'))
                } else {
                    None
                }
            }),
        ) {
            buffer.replace_range(sb..eb, new_text);
        }
    }
    let old = doc.text();
    if buffer == old {
        return false;
    }
    doc.replace_range(0, old.chars().count(), &buffer);
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Lens(usize),
    Line(usize),
}

/// Mapeo entre líneas del documento y filas visuales del editor.
///
/// Cada línea con CodeLens ocupa dos filas: la lente (80 % de alto) y el código.
pub struct RowMap {
    rows: Vec<RowKind>,
    row_of_line: Vec<usize>,
    prefix: Vec<f32>,
    total_factor: f32,
}

impl RowMap {
    #[allow(dead_code)]
    pub fn build(total_lines: usize, lens_lines: &BTreeMap<usize, usize>) -> Self {
        Self::build_with_folds(total_lines, lens_lines, &BTreeSet::new())
    }

    pub fn build_with_folds(
        total_lines: usize,
        lens_lines: &BTreeMap<usize, usize>,
        hidden_lines: &BTreeSet<usize>,
    ) -> Self {
        let mut rows = Vec::with_capacity(total_lines + lens_lines.len());
        let mut row_of_line = vec![0usize; total_lines];
        let mut last_visible_row = 0usize;
        for line in 0..total_lines {
            if hidden_lines.contains(&line) {
                row_of_line[line] = last_visible_row;
                continue;
            }
            if lens_lines.contains_key(&line) {
                rows.push(RowKind::Lens(line));
            }
            let r = rows.len();
            row_of_line[line] = r;
            last_visible_row = r;
            rows.push(RowKind::Line(line));
        }
        let mut prefix = Vec::with_capacity(rows.len());
        let mut total_factor = 0.0f32;
        for row in &rows {
            prefix.push(total_factor);
            total_factor += match row {
                RowKind::Lens(_) => LENS_SCALE,
                RowKind::Line(_) => 1.0,
            };
        }
        Self {
            rows,
            row_of_line,
            prefix,
            total_factor,
        }
    }

    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    pub fn kind(&self, row: usize) -> RowKind {
        self.rows.get(row).copied().unwrap_or(RowKind::Line(0))
    }

    pub fn line_row(&self, line: usize) -> usize {
        self.row_of_line
            .get(line)
            .copied()
            .unwrap_or(0)
    }

    #[allow(dead_code)]
    pub fn lens_row(&self, line: usize) -> Option<usize> {
        let row = self.line_row(line);
        if row > 0 && matches!(self.rows.get(row - 1), Some(RowKind::Lens(l)) if *l == line) {
            Some(row - 1)
        } else {
            None
        }
    }

    pub fn height_of_row(&self, row: usize, row_h: f32) -> f32 {
        match self.kind(row) {
            RowKind::Lens(_) => row_h * LENS_SCALE,
            RowKind::Line(_) => row_h,
        }
    }

    pub fn y_of_row(&self, row: usize, row_h: f32) -> f32 {
        self.prefix.get(row).copied().unwrap_or(self.total_factor) * row_h
    }

    pub fn y_of_line(&self, line: usize, row_h: f32) -> f32 {
        let row = self.line_row(line);
        self.y_of_row(row, row_h)
    }

    pub fn total_height(&self, row_h: f32) -> f32 {
        self.total_factor * row_h
    }

    pub fn row_at_y(&self, rel_y: f32, row_h: f32) -> Option<usize> {
        if self.rows.is_empty() || row_h <= 0.0 {
            return None;
        }
        if rel_y <= 0.0 {
            return Some(0);
        }
        let target = rel_y / row_h;
        let idx = self.prefix.partition_point(|p| *p <= target);
        Some(idx.saturating_sub(1).min(self.rows.len() - 1))
    }
}

/// Render the editor for `doc` inside the remaining space of `ui`.
///
/// `popup_active` tells the editor whether Up/Down/Enter/Tab/Escape belong to
/// the completion popup instead of the text.
pub fn show(
    ui: &mut egui::Ui,
    doc: &mut Document,
    highlight: &HighlightState,
    diagnostics: &[Diagnostic],
    unused_imports: &[UnusedImport],
    lenses: &[CodeLens],
    matches: &[(usize, usize)],
    current_match: Option<(usize, usize)>,
    popup_active: bool,
    scroll_to_cursor: bool,
    debug_state: DebugEditorState<'_>,
) -> EditorOutput {
    let font_id = FontId::monospace(FONT_SIZE);
    let row_h = ui.fonts(|f| f.row_height(&font_id)) + 3.0;
    // Ancho real de avance de la fuente monoespaciada (medido con 10 «M»),
    // para que las columnas, la selección y el caret coincidan exactamente
    // con el texto dibujado.
    let char_w = ui
        .fonts(|f| {
            f.layout_no_wrap("MMMMMMMMMM".to_string(), font_id.clone(), theme::current().text)
                .size()
                .x
                / 10.0
        })
        .max(6.0);

    let total_lines = doc.line_count().max(1);
    let gutter_digits = total_lines.to_string().len();
    let gutter_w = GUTTER_EXTRA + gutter_digits as f32 * char_w;
    let max_chars = highlight.max_line_chars.max(1);
    let content_w = gutter_w + TEXT_PAD_LEFT + (max_chars + 8) as f32 * char_w + 80.0;
    let mut lens_counts: BTreeMap<usize, usize> = BTreeMap::new();
    for lens in lenses {
        if lens.declaration_line < total_lines {
            lens_counts.entry(lens.declaration_line).or_insert(lens.references);
        }
    }
    let hidden_lines = hidden_lines_for_folds(debug_state.folded);
    let fold_starts: BTreeMap<usize, FoldRange> = debug_state
        .fold_ranges
        .iter()
        .copied()
        .filter(|r| r.end_line < total_lines)
        .map(|r| (r.start_line, r))
        .collect();
    let row_map = RowMap::build_with_folds(total_lines, &lens_counts, &hidden_lines);
    let content_h = row_map.total_height(row_h) + PAD_Y * 2.0;
    // Rangos de columnas (en `char`) de directivas `using` sin usar que se
    // pintan atenuados (spec 082). Se convierten desde línea/columna UTF-16.
    let mut faded_by_line: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    for range in unused_imports {
        let start_line = range.start_line;
        let end_line = range.end_line.max(start_line);
        for line in start_line..=end_line {
            if line >= total_lines {
                continue;
            }
            let (line_start, line_end) = doc.line_char_range(line);
            let max_col = line_end.saturating_sub(line_start);
            let from_utf16 = if line == start_line { range.start_col } else { 0 };
            let to_utf16 = if line == end_line { range.end_col } else { usize::MAX };
            let from = doc
                .roslyn_pos_to_char(line, from_utf16)
                .saturating_sub(line_start)
                .min(max_col);
            let to = if to_utf16 == usize::MAX {
                max_col
            } else {
                doc.roslyn_pos_to_char(line, to_utf16)
                    .saturating_sub(line_start)
                    .min(max_col)
            };
            if to > from {
                faded_by_line.entry(line).or_default().push((from, to));
            }
        }
    }
    let faded_bg = theme::current().editor_bg;
    let faded_light = matches!(theme::current_theme(), theme::Theme::Light);

    let mut out = EditorOutput {
        row_height: row_h,
        ..Default::default()
    };

    egui::ScrollArea::both()
        .id_salt("vcs_editor_scroll")
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let available = ui.available_size();
            let size = Vec2::new(content_w.max(available.x), content_h.max(available.y));
            let (rect, _) = ui.allocate_exact_size(size, Sense::hover());

            let id = egui::Id::new("vcs_code_editor");
            let response = ui
                .interact(rect, id, Sense::click_and_drag())
                // Puntero con forma de I latina sobre el área de escritura.
                .on_hover_cursor(egui::CursorIcon::Text);
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: true,
                    },
                );
            });

            let text_x = rect.min.x + gutter_w + TEXT_PAD_LEFT;
            let text_y = rect.min.y + PAD_Y;

            // ---------------------------------------------------------- pointer
            let modifiers = ui.input(|i| i.modifiers);
            let shift = modifiers.shift;
            let ctrl = modifiers.command || modifiers.ctrl;
            let lens_at = |pos: Pos2| -> Option<(usize, usize)> {
                if pos.x < text_x - 2.0 {
                    return None;
                }
                let row = row_map.row_at_y(pos.y - text_y, row_h)?;
                match row_map.kind(row) {
                    RowKind::Lens(line) => lens_counts.get(&line).map(|count| (line, *count)),
                    RowKind::Line(_) => None,
                }
            };
            let hovered_lens = response.hover_pos().and_then(lens_at);
            if let Some((_, count)) = hovered_lens {
                if count > 0 {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
            // Ctrl sobre una palabra (clase, método, etc.): puntero de mano y
            // clic para ir a su definición.
            let ctrl_word = if ctrl {
                response.hover_pos().and_then(|pos| {
                    if pos.x < text_x - 2.0 || lens_at(pos).is_some() {
                        return None;
                    }
                    let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                    word_at(doc, idx)
                })
            } else {
                None
            };
            if ctrl_word.is_some() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let mut lens_clicked: Option<usize> = None;
            let mut lens_anchor: Option<Pos2> = None;
            let mut definition_request = false;
            let mut toggle_breakpoint: Option<usize> = None;
            let mut add_watch: Option<String> = None;
            let mut lightbulb_clicked: Option<usize> = None;
            let mut toggle_fold: Option<(usize, usize)> = None;
            let mut call_hierarchy_request = false;
            let gutter_right = rect.min.x + gutter_w;
            let gutter_line_at = |pos: Pos2| -> Option<usize> {
                if pos.x >= rect.min.x && pos.x <= gutter_right {
                    gutter_hit(pos.y, text_y, row_h, &row_map)
                } else {
                    None
                }
            };
            if let Some(pos) = response.hover_pos() {
                if gutter_line_at(pos).is_some() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
            let hovered_debug_word = if debug_state.is_stopped {
                response.hover_pos().and_then(|pos| {
                    if pos.x < text_x - 2.0 || lens_at(pos).is_some() {
                        return None;
                    }
                    let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                    let (start, end) = word_at(doc, idx)?;
                    let word: String = doc.rope().slice(start..end).chars().collect();
                    if word.is_empty() {
                        None
                    } else {
                        Some(word)
                    }
                })
            } else {
                None
            };
            if response.double_clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if lens_at(pos).is_none() {
                        response.request_focus();
                        let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                        select_word_at(doc, idx);
                    }
                }
            } else if response.drag_started() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if lens_at(pos).is_none() {
                        response.request_focus();
                        let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                        doc.set_cursor(idx, false);
                        doc.anchor = Some(idx);
                    }
                }
            } else if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if lens_at(pos).is_none() {
                        if doc.anchor.is_none() {
                            doc.anchor = Some(doc.cursor);
                        }
                        let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                        doc.cursor = idx;
                    }
                }
            } else if response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if let Some(bp_line) = gutter_line_at(pos) {
                        let has_fold = fold_starts.get(&bp_line).copied();
                        let has_diag = debug_state.diagnostic_lines.contains(&bp_line);
                        let right_zone = pos.x >= gutter_right - 14.0;
                        let bulb_zone = pos.x >= rect.min.x + 14.0
                            && pos.x < rect.min.x + 36.0;
                        if right_zone && has_fold.is_some() {
                            let range = has_fold.unwrap();
                            toggle_fold = Some((range.start_line, range.end_line));
                        } else if has_diag && (right_zone || bulb_zone) {
                            lightbulb_clicked = Some(bp_line);
                        } else {
                            toggle_breakpoint = Some(bp_line);
                        }
                    } else if let Some((line, count)) = lens_at(pos) {
                        if count > 0 {
                            lens_clicked = Some(line);
                            lens_anchor = Some(Pos2::new(
                                text_x,
                                text_y + row_map.y_of_line(line, row_h) + row_h,
                            ));
                        }
                    } else {
                        let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                        let clicked_line = doc.char_to_line_col(idx).0;
                        let folded_here = fold_starts
                            .get(&clicked_line)
                            .copied()
                            .filter(|range| {
                                debug_state
                                    .folded
                                    .contains(&(range.start_line, range.end_line))
                            });
                        let on_ellipsis = folded_here
                            .map(|range| {
                                let end_x = text_x
                                    + doc.line_text(range.start_line).chars().count() as f32
                                        * char_w;
                                pos.x >= end_x && pos.x <= end_x + 24.0
                            })
                            .unwrap_or(false);
                        if on_ellipsis {
                            if let Some(range) = folded_here {
                                toggle_fold = Some((range.start_line, range.end_line));
                            }
                        } else if ctrl {
                            if let Some((start, _)) = word_at(doc, idx) {
                                response.request_focus();
                                doc.set_cursor(start, false);
                                definition_request = true;
                            } else {
                                response.request_focus();
                                doc.set_cursor(idx, shift);
                            }
                        } else {
                            response.request_focus();
                            doc.set_cursor(idx, shift);
                        }
                    }
                }
            }

            // Menú contextual del canalón (quitar punto) o del texto en pausa
            // (agregar inspección, spec 077 FR-002/FR-005).
            let right_click_pos = ui.input(|i| {
                if i.pointer.secondary_clicked() {
                    i.pointer.interact_pos()
                } else {
                    None
                }
            });
            if let Some(pos) = right_click_pos {
                let ctx_id = egui::Id::new("vcs_editor_ctx_pos");
                ui.ctx().data_mut(|d| d.insert_temp(ctx_id, pos));
            }
            response.context_menu(|ui| {
                let ctx_id = egui::Id::new("vcs_editor_ctx_pos");
                let pos = ui.ctx().data(|d| d.get_temp::<Pos2>(ctx_id));
                let mut shown = false;
                if let Some(pos) = pos {
                    if let Some(bp_line) = gutter_line_at(pos) {
                        let label = if debug_state.breakpoints.contains(&bp_line) {
                            "Quitar punto de interrupción"
                        } else {
                            "Insertar punto de interrupción"
                        };
                        if ui.button(label).clicked() {
                            toggle_breakpoint = Some(bp_line);
                            ui.close_menu();
                        }
                        shown = true;
                    } else if pos.x >= text_x - 2.0 {
                        let idx = hit_test(doc, &row_map, pos, text_x, text_y, row_h, char_w);
                        if let Some((start, end)) = word_at(doc, idx) {
                            let word: String = doc.rope().slice(start..end).chars().collect();
                            if !word.is_empty() {
                                if debug_state.is_stopped
                                    && ui.button(format!("Agregar inspección: {word}")).clicked()
                                {
                                    add_watch = Some(word);
                                    ui.close_menu();
                                }
                                if ui.button("Mostrar jerarquía de llamadas").clicked() {
                                    call_hierarchy_request = true;
                                    ui.close_menu();
                                }
                                shown = true;
                            }
                        }
                    }
                }
                if !shown {
                    ui.label(
                        egui::RichText::new("Sin acciones contextuales aquí")
                            .size(11.5)
                            .color(theme::current().text_dim),
                    );
                }
            });

            // ---------------------------------------------------------- keyboard
            let mut text_changed = false;
            let mut keyboard_moved = scroll_to_cursor;
            let mut request_completion: Option<CompletionRequest> = None;
            let mut completion_action: Option<CompletionAction> = None;

            if response.has_focus() {
                let events = ui.input(|i| i.events.clone());
                let mut stop_keys = false;
                // True when the selection spans more than one line (Tab indents the block).
                let block_selection = |doc: &Document| -> bool {
                    doc.selection()
                        .map(|(start, end)| {
                            let (start_line, _) = doc.char_to_line_col(start);
                            let (end_line, _) = doc.char_to_line_col(end);
                            end_line > start_line
                        })
                        .unwrap_or(false)
                };
                for event in events {
                    if stop_keys {
                        break;
                    }
                    match event {
                        Event::Text(text) => {
                            if text.is_empty() {
                                continue;
                            }
                            doc.insert_text(&text);
                            text_changed = true;
                            keyboard_moved = true;
                            if let Some(last) = text.chars().last() {
                                if last == '.' || vcs_core::is_word_char(last) {
                                    request_completion = Some(CompletionRequest { explicit: false });
                                }
                            }
                        }
                        Event::Paste(text) => {
                            doc.insert_text(&text);
                            text_changed = true;
                            keyboard_moved = true;
                            if let Some(last) = text.chars().last() {
                                if last == '.' || vcs_core::is_word_char(last) {
                                    request_completion = Some(CompletionRequest { explicit: false });
                                }
                            }
                        }
                        Event::Copy => {
                            if let Some(selected) = doc.selected_text() {
                                ui.ctx().copy_text(selected);
                            } else {
                                // Visual Studio copies the whole current line when nothing is selected.
                                let (line, _) = doc.char_to_line_col(doc.cursor);
                                let mut text = doc.line_text(line);
                                text.push_str(doc.line_ending());
                                ui.ctx().copy_text(text);
                            }
                        }
                        Event::Cut => {
                            if let Some((start, end)) = doc.selection() {
                                if let Some(selected) = doc.selected_text() {
                                    ui.ctx().copy_text(selected);
                                    doc.replace_range(start, end, "");
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                            } else {
                                let (line, _) = doc.char_to_line_col(doc.cursor);
                                let mut text = doc.line_text(line);
                                text.push_str(doc.line_ending());
                                ui.ctx().copy_text(text);
                                if doc.delete_current_line() {
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                            }
                        }
                        Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } => {
                            if popup_active {
                                let action = match key {
                                    egui::Key::ArrowUp => Some(CompletionAction::Move(-1)),
                                    egui::Key::ArrowDown => Some(CompletionAction::Move(1)),
                                    egui::Key::Enter | egui::Key::Tab => {
                                        Some(CompletionAction::Accept)
                                    }
                                    egui::Key::Escape => Some(CompletionAction::Dismiss),
                                    _ => None,
                                };
                                if let Some(action) = action {
                                    completion_action = Some(action);
                                    stop_keys = true;
                                    continue;
                                }
                            }

                            // Alt+Up / Alt+Down move the current line (or selected lines).
                            if modifiers.alt && !modifiers.command && !modifiers.ctrl {
                                let handled = match key {
                                    egui::Key::ArrowUp => {
                                        if doc.move_lines(true) {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                        true
                                    }
                                    egui::Key::ArrowDown => {
                                        if doc.move_lines(false) {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                        true
                                    }
                                    _ => false,
                                };
                                if handled {
                                    continue;
                                }
                            }

                            if modifiers.command {
                                match key {
                                    egui::Key::Z => {
                                        if modifiers.shift {
                                            doc.redo();
                                        } else {
                                            doc.undo();
                                        }
                                        keyboard_moved = true;
                                        text_changed = true;
                                        continue;
                                    }
                                    egui::Key::Y => {
                                        doc.redo();
                                        keyboard_moved = true;
                                        text_changed = true;
                                        continue;
                                    }
                                    egui::Key::A => {
                                        doc.select_all();
                                        continue;
                                    }
                                    egui::Key::D => {
                                        if doc.duplicate_lines() {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                        continue;
                                    }
                                    egui::Key::L => {
                                        if modifiers.shift {
                                            if doc.delete_current_line() {
                                                text_changed = true;
                                            }
                                            keyboard_moved = true;
                                        } else {
                                            doc.select_current_line();
                                        }
                                        continue;
                                    }
                                    egui::Key::K if modifiers.shift => {
                                        if doc.delete_current_line() {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                        continue;
                                    }
                                    egui::Key::Slash => {
                                        if doc.toggle_comment_lines() {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                        continue;
                                    }
                                    _ => {}
                                }
                            }

                            match key {
                                egui::Key::ArrowLeft => {
                                    doc.move_left(modifiers.shift, modifiers.command);
                                    keyboard_moved = true;
                                }
                                egui::Key::ArrowRight => {
                                    doc.move_right(modifiers.shift, modifiers.command);
                                    keyboard_moved = true;
                                }
                                egui::Key::ArrowUp => {
                                    doc.move_vertical(-1, modifiers.shift);
                                    keyboard_moved = true;
                                }
                                egui::Key::ArrowDown => {
                                    doc.move_vertical(1, modifiers.shift);
                                    keyboard_moved = true;
                                }
                                egui::Key::PageUp => {
                                    doc.move_vertical(-20, modifiers.shift);
                                    keyboard_moved = true;
                                }
                                egui::Key::PageDown => {
                                    doc.move_vertical(20, modifiers.shift);
                                    keyboard_moved = true;
                                }
                                egui::Key::Home => {
                                    if modifiers.command {
                                        doc.move_document_start(modifiers.shift);
                                    } else {
                                        doc.move_home(modifiers.shift);
                                    }
                                    keyboard_moved = true;
                                }
                                egui::Key::End => {
                                    if modifiers.command {
                                        doc.move_document_end(modifiers.shift);
                                    } else {
                                        doc.move_end(modifiers.shift);
                                    }
                                    keyboard_moved = true;
                                }
                                egui::Key::Enter => {
                                    // Auto-indent the new line, adding four spaces after `{`.
                                    let (line, col) = doc.char_to_line_col(doc.cursor);
                                    let line_text = doc.line_text(line);
                                    let indent: String = line_text
                                        .chars()
                                        .take_while(|c| *c == ' ' || *c == '\t')
                                        .collect();
                                    let before_cursor: String =
                                        line_text.chars().take(col).collect();
                                    let extra = if before_cursor.trim_end().ends_with('{') {
                                        "    "
                                    } else {
                                        ""
                                    };
                                    let eol = doc.line_ending();
                                    let insertion = format!("{eol}{indent}{extra}");
                                    doc.insert_text(&insertion);
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                                egui::Key::Tab => {
                                    if modifiers.shift {
                                        let changed = if block_selection(doc) {
                                            doc.indent_lines(true)
                                        } else {
                                            doc.outdent_current_line()
                                        };
                                        if changed {
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                    } else if !modifiers.command && !modifiers.ctrl && !modifiers.alt
                                    {
                                        if block_selection(doc) {
                                            if doc.indent_lines(false) {
                                                text_changed = true;
                                            }
                                        } else {
                                            let (_, col) = doc.char_to_line_col(doc.cursor);
                                            let spaces = TAB_WIDTH - (col % TAB_WIDTH);
                                            doc.insert_text(&" ".repeat(spaces));
                                            text_changed = true;
                                        }
                                        keyboard_moved = true;
                                    }
                                }
                                egui::Key::Backspace => {
                                    doc.backspace();
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                                egui::Key::Delete => {
                                    doc.delete_forward();
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }

            // ---------------------------------------------------------- paint
            let painter = ui.painter().clone();
            painter.rect_filled(Rect::from_min_size(rect.min, size), 0.0, theme::current().editor_bg);
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(gutter_w, size.y)),
                0.0,
                theme::current().editor_bg,
            );

            let row_count = row_map.row_count();
            let first_row = row_map
                .row_at_y(viewport.min.y - PAD_Y, row_h)
                .unwrap_or(0);
            let last_row = row_map
                .row_at_y(viewport.max.y - PAD_Y, row_h)
                .map(|r| r + 1)
                .unwrap_or(0)
                .min(row_count);
            let visible_lines: Vec<(usize, usize)> = (first_row..last_row)
                .filter_map(|r| match row_map.kind(r) {
                    RowKind::Line(line) => Some((r, line)),
                    RowKind::Lens(_) => None,
                })
                .collect();

            let (cursor_line, cursor_col) = doc.char_to_line_col(doc.cursor);
            let cursor_visual_row = row_map.line_row(cursor_line);

            // Current line highlight (Visual Studio style).
            if doc.selection().is_none()
                && cursor_visual_row >= first_row
                && cursor_visual_row < last_row
            {
                let y = text_y + row_map.y_of_row(cursor_visual_row, row_h);
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(rect.min.x, y),
                        Pos2::new(rect.max.x, y + row_h),
                    ),
                    0.0,
                    theme::current().editor_current_line,
                );
            }

            // Resaltado tenue en líneas con punto de interrupción y resaltado
            // naranja en la línea donde está detenido el depurador (spec 077).
            for &(_, line) in &visible_lines {
                let y = text_y + row_map.y_of_line(line, row_h);
                if debug_state.stopped_line == Some(line) {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(rect.min.x, y),
                            Pos2::new(rect.max.x, y + row_h),
                        ),
                        0.0,
                        Color32::from_rgba_unmultiplied(0xF5, 0x9E, 0x0B, 0x38),
                    );
                } else if debug_state.breakpoints.contains(&line) {
                    painter.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(rect.min.x, y),
                            Pos2::new(rect.max.x, y + row_h),
                        ),
                        0.0,
                        Color32::from_rgba_unmultiplied(0xE5, 0x39, 0x35, 0x1E),
                    );
                }
            }

            // Resaltado de las coincidencias del buscador flotante.
            if !matches.is_empty() {
                for &(start, end) in matches {
                    if end <= start {
                        continue;
                    }
                    let (start_line, _) = doc.char_to_line_col(start);
                    let (end_line, _) = doc.char_to_line_col(end);
                    let fill = if Some((start, end)) == current_match {
                        theme::current().find_current_bg
                    } else {
                        theme::current().find_match_bg
                    };
                    for line in start_line..=end_line {
                        let visual_row = row_map.line_row(line);
                        if visual_row < first_row || visual_row >= last_row {
                            continue;
                        }
                        let (line_start, line_end) = doc.line_char_range(line);
                        let s = start.max(line_start);
                        let e = end.min(line_end);
                        if e <= s {
                            continue;
                        }
                        let x0 = text_x + (s - line_start) as f32 * char_w;
                        let x1 = text_x + (e - line_start) as f32 * char_w;
                        let y = text_y + row_map.y_of_line(line, row_h);
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(x0, y),
                                Pos2::new(x1.max(x0 + 1.0), y + row_h),
                            ),
                            0.0,
                            fill,
                        );
                    }
                }
            }

            // Selection background.
            if let Some((sel_start, sel_end)) = doc.selection() {
                for &(_, line) in &visible_lines {
                    let (line_start, line_end) = doc.line_char_range(line);
                    let start = sel_start.max(line_start);
                    let end = sel_end.min(line_end);
                    if end > start {
                        let x0 = text_x + (start - line_start) as f32 * char_w;
                        let x1 = text_x + (end - line_start) as f32 * char_w;
                        let y = text_y + row_map.y_of_line(line, row_h);
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(x0, y),
                                Pos2::new(x1.max(x0 + 1.0), y + row_h),
                            ),
                            0.0,
                            theme::current().editor_selection,
                        );
                    }
                }
            }

            // Indent guides: guías alineadas a las columnas de sangría (como
            // VS Code). Una línea muestra guías en las columnas 0, 4, 8…
            // anteriores a su sangría, nunca encima de su propio texto; las
            // líneas en blanco heredan la sangría del bloque.
            let guide_color = theme::current().guide;
            let mut raw_leads: Vec<(usize, bool)> = Vec::with_capacity(visible_lines.len());
            for &(_, line) in &visible_lines {
                let text = doc.line_text(line);
                let leading = text
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .map(|c| if c == '\t' { TAB_WIDTH } else { 1 })
                    .sum::<usize>();
                raw_leads.push((leading, text.trim().is_empty()));
            }
            let mut guide_indents = vec![0usize; raw_leads.len()];
            let mut prev_lead = 0usize;
            for (index, &(leading, blank)) in raw_leads.iter().enumerate() {
                let effective = if blank {
                    raw_leads[index + 1..]
                        .iter()
                        .find(|(_, is_blank)| !*is_blank)
                        .map(|(next, _)| *next)
                        .unwrap_or(prev_lead)
                } else {
                    leading
                };
                guide_indents[index] = effective;
                if !blank {
                    prev_lead = leading;
                }
            }

            // Text + line numbers.
            for (offset, &(visual_row, line)) in visible_lines.iter().enumerate() {
                let y = text_y + row_map.y_of_row(visual_row, row_h);
                let line_text = doc.line_text(line);
                let chars: Vec<char> = line_text.chars().collect();

                // Indent guides.
                let leading = guide_indents[offset];
                let mut col = 0usize;
                while col < leading {
                    let gx = text_x + col as f32 * char_w + char_w * 0.5;
                    painter.line_segment(
                        [Pos2::new(gx, y), Pos2::new(gx, y + row_h)],
                        Stroke::new(1.0_f32, guide_color),
                    );
                    col += TAB_WIDTH;
                }

                if !chars.is_empty() {
                    let mut job = egui::text::LayoutJob::default();
                    job.wrap.max_width = f32::INFINITY;
                    let faded = faded_by_line
                        .get(&line)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]);
                    let runs = highlight.lines.get(line);
                    if let Some(runs) = runs {
                        let mut col = 0usize;
                        for run in runs {
                            let start = run.start.min(chars.len());
                            let end = run.end.min(chars.len());
                            if end <= col {
                                continue;
                            }
                            if start > col {
                                push_section_faded(
                                    &mut job,
                                    &chars,
                                    col,
                                    start,
                                    COL_TEXT,
                                    &font_id,
                                    faded,
                                    faded_bg,
                                    faded_light,
                                );
                            }
                            let s = start.max(col);
                            if end > s {
                                push_section_faded(
                                    &mut job,
                                    &chars,
                                    s,
                                    end,
                                    run.color,
                                    &font_id,
                                    faded,
                                    faded_bg,
                                    faded_light,
                                );
                                col = end;
                            }
                        }
                        if col < chars.len() {
                            push_section_faded(
                                &mut job,
                                &chars,
                                col,
                                chars.len(),
                                COL_TEXT,
                                &font_id,
                                faded,
                                faded_bg,
                                faded_light,
                            );
                        }
                    } else {
                        push_section_faded(
                            &mut job,
                            &chars,
                            0,
                            chars.len(),
                            COL_TEXT,
                            &font_id,
                            faded,
                            faded_bg,
                            faded_light,
                        );
                    }
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let text_w = galley.size().x;
                    painter.galley(Pos2::new(text_x, y), galley, COL_TEXT);
                    if let Some(range) = fold_starts.get(&line) {
                        if debug_state.folded.contains(&(range.start_line, range.end_line)) {
                            painter.text(
                                Pos2::new(text_x + text_w + 6.0, y),
                                Align2::LEFT_TOP,
                                "…",
                                font_id.clone(),
                                theme::current().text_dim,
                            );
                        }
                    }
                }

                // Breakpoint circle / stopped execution marker / lightbulb / fold toggle in gutter.
                let cy = y + row_h * 0.5;
                let cx = rect.min.x + 10.0;
                if debug_state.breakpoints.contains(&line) {
                    painter.circle_filled(Pos2::new(cx, cy), 5.0, BREAKPOINT_COLOR);
                }
                if debug_state.stopped_line == Some(line) {
                    painter.add(egui::Shape::convex_polygon(
                        vec![
                            Pos2::new(cx - 3.5, cy - 4.0),
                            Pos2::new(cx + 4.5, cy),
                            Pos2::new(cx - 3.5, cy + 4.0),
                        ],
                        DEBUG_STOPPED_ARROW,
                        Stroke::NONE,
                    ));
                }
                // Bombilla de acciones rápidas (spec 078, FR-001).
                if debug_state.diagnostic_lines.contains(&line) {
                    let bulb_x = if fold_starts.contains_key(&line) {
                        rect.min.x + gutter_w - 24.0
                    } else {
                        rect.min.x + gutter_w - 9.0
                    };
                    icons::paint(
                        &painter,
                        Rect::from_center_size(Pos2::new(bulb_x, cy), Vec2::splat(11.0)),
                        Icon::Lightbulb,
                        theme::current().warning,
                    );
                }
                if let Some(range) = fold_starts.get(&line) {
                    let is_folded = debug_state
                        .folded
                        .contains(&(range.start_line, range.end_line));
                    let glyph = if is_folded { "▶" } else { "−" };
                    painter.text(
                        Pos2::new(rect.min.x + gutter_w - 7.0, cy),
                        Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional(10.0),
                        theme::current().text_dim,
                    );
                }

                // Line number (right aligned inside the gutter).
                let number = format!("{}", line + 1);
                let number_w = number.chars().count() as f32 * char_w;
                let number_color = if line == cursor_line {
                    theme::current().editor_gutter_text_active
                } else {
                    theme::current().editor_gutter_text
                };
                painter.text(
                    Pos2::new(rect.min.x + gutter_w - 16.0 - number_w, y),
                    Align2::LEFT_TOP,
                    number,
                    font_id.clone(),
                    number_color,
                );
            }

            // Guías discontinuas verticales entre las llaves de los bloques
            // plegables (spec 078, FR-008).
            for range in debug_state.fold_ranges {
                if range.end_line >= total_lines || range.end_line <= range.start_line {
                    continue;
                }
                let start_row = row_map.line_row(range.start_line);
                let end_row = row_map.line_row(range.end_line);
                if end_row < first_row || start_row >= last_row {
                    continue;
                }
                let indent = indent_columns(&doc.line_text(range.start_line));
                let x = text_x + indent as f32 * char_w + char_w * 0.5;
                let y0 = text_y + row_map.y_of_line(range.start_line, row_h) + row_h * 0.6;
                let y1 = text_y + row_map.y_of_line(range.end_line, row_h) + row_h * 0.4;
                if y1 <= y0 {
                    continue;
                }
                let mut y = y0;
                while y < y1 {
                    let seg_end = (y + 4.0).min(y1);
                    painter.line_segment(
                        [Pos2::new(x, y), Pos2::new(x, seg_end)],
                        Stroke::new(1.0_f32, theme::current().border_soft),
                    );
                    y += 8.0;
                }
            }

            // CodeLens: una fila fina encima de cada declaración visible.
            for r in first_row..last_row {
                if let RowKind::Lens(line) = row_map.kind(r) {
                    let Some(&count) = lens_counts.get(&line) else {
                        continue;
                    };
                    let color = if count == 0 {
                        theme::current().text_faint
                    } else {
                        theme::current().text_link
                    };
                    let hovered = count > 0
                        && hovered_lens.map(|(l, _)| l) == Some(line);
                    let text = lens_text(count);
                    let galley =
                        ui.fonts(|f| f.layout_no_wrap(text, FontId::proportional(LENS_FONT_SIZE), color));
                    let row_y = text_y + row_map.y_of_row(r, row_h);
                    let lens_h = row_map.height_of_row(r, row_h);
                    let indent = indent_columns(&doc.line_text(line));
                    let pos = Pos2::new(
                        text_x + indent as f32 * char_w,
                        row_y + ((lens_h - galley.size().y) * 0.5).max(0.0),
                    );
                    if hovered {
                        painter.line_segment(
                            [
                                Pos2::new(pos.x, pos.y + galley.size().y),
                                Pos2::new(pos.x + galley.size().x, pos.y + galley.size().y),
                            ],
                            Stroke::new(1.0_f32, theme::current().text_link),
                        );
                    }
                    painter.galley(pos, galley, color);
                }
            }

            // Diagnostics squiggles.
            for diag in diagnostics {
                if diag.severity == "hidden" {
                    continue;
                }
                let color = match diag.severity.as_str() {
                    "error" => theme::current().error,
                    "warning" => theme::current().warning,
                    _ => theme::current().info,
                };
                let start_row = diag.line;
                let end_row = diag.end_line.max(start_row);
                for row in start_row..=end_row {
                    if row >= total_lines {
                        continue;
                    }
                    let visual_row = row_map.line_row(row);
                    if visual_row < first_row || visual_row >= last_row {
                        continue;
                    }
                    let (line_start, line_end) = doc.line_char_range(row);
                    let col_start = if row == start_row {
                        doc.roslyn_pos_to_char(row, diag.col).saturating_sub(line_start)
                    } else {
                        0
                    };
                    let col_end = if row == end_row {
                        doc.roslyn_pos_to_char(row, diag.end_col)
                            .saturating_sub(line_start)
                    } else {
                        line_end.saturating_sub(line_start)
                    };
                    let col_start = col_start.min(line_end.saturating_sub(line_start));
                    let col_end = col_end.max(col_start + 1).min(line_end.saturating_sub(line_start));
                    let x0 = text_x + col_start as f32 * char_w;
                    let x1 = text_x + col_end as f32 * char_w;
                    let y = text_y + row_map.y_of_line(row, row_h) + row_h - 2.0;
                    painter.line_segment(
                        [Pos2::new(x0, y), Pos2::new(x1.max(x0 + char_w), y)],
                        Stroke::new(1.6_f32, color),
                    );
                }
            }

            // Caret: alto igual al del texto (row_height de la fuente, sin el
            // relleno extra de la fila), centrado verticalmente, y parpadeo
            // constante de ~530 ms mientras el editor tiene el foco.
            let caret_h = (row_h - 3.0).max(8.0);
            let caret_top = text_y
                + row_map.y_of_line(cursor_line, row_h)
                + (row_h - caret_h) * 0.5;
            // Posición exacta del caret: ancho real del prefijo de la línea
            // hasta la columna del cursor, sin hueco respecto al texto.
            let caret_prefix: String = doc
                .line_text(cursor_line)
                .chars()
                .take(cursor_col)
                .collect();
            let caret_x = text_x
                + ui.fonts(|f| {
                    f.layout_no_wrap(caret_prefix, font_id.clone(), theme::current().editor_caret)
                        .size()
                        .x
                });
            let cursor_pos = Pos2::new(caret_x, caret_top);
            let time = ui.input(|i| i.time);
            let typing_now = response.has_focus()
                && ui.input(|i| i.events.iter().any(is_typing_event));
            let last_key_id = id.with("caret_last_key_time");
            let last_key_time = ui.data_mut(|data| {
                let last = data.get_temp_mut_or(last_key_id, f64::NEG_INFINITY);
                if typing_now {
                    *last = time;
                }
                *last
            });
            let elapsed = if last_key_time.is_finite() {
                (time - last_key_time).max(0.0)
            } else {
                time
            };
            let caret_visible = caret_visible_elapsed(elapsed);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(60));
            if response.has_focus() {
                if caret_visible {
                    painter.rect_filled(
                        Rect::from_min_size(cursor_pos, Vec2::new(2.0, caret_h)),
                        0.0,
                        theme::current().editor_caret,
                    );
                }
            } else {
                painter.rect_stroke(
                    Rect::from_min_size(cursor_pos, Vec2::new(1.5, caret_h)),
                    0.0,
                    Stroke::new(1.0_f32, theme::current().caret_inactive),
                    egui::StrokeKind::Inside,
                );
            }

            // Keep the caret visible while typing with the keyboard.
            if keyboard_moved && response.has_focus() {
                let caret_content_x = caret_x - rect.min.x;
                let caret_content_y = PAD_Y + row_map.y_of_line(cursor_line, row_h);
                let outside = caret_content_y < viewport.min.y + 2.0
                    || caret_content_y + row_h > viewport.max.y - 2.0
                    || caret_content_x < viewport.min.x + gutter_w
                    || caret_content_x + char_w * 6.0 > viewport.max.x - 10.0;
                if outside {
                    let target = Rect::from_min_size(cursor_pos, Vec2::new(char_w, row_h));
                    ui.scroll_to_rect(target, None);
                }
            }

            out.text_changed = text_changed;
            out.request_completion = request_completion;
            out.completion_action = completion_action;
            out.cursor_screen_pos = Some(cursor_pos);
            out.lens_clicked = lens_clicked;
            out.lens_hovered = hovered_lens.map(|(_, count)| count > 0).unwrap_or(false);
            out.lens_anchor = lens_anchor;
            out.definition_request = definition_request;
            out.toggle_breakpoint = toggle_breakpoint;
            out.hovered_debug_word = hovered_debug_word.clone();
            out.add_watch = add_watch;
            out.lightbulb_clicked = lightbulb_clicked;
            out.toggle_fold = toggle_fold;
            out.call_hierarchy_request = call_hierarchy_request;

            // Ayuda emergente con el valor evaluado al pasar el puntero sobre
            // un identificador mientras el depurador está detenido (FR-005).
            if debug_state.is_stopped {
                if let (Some(word), Some((cached_word, value))) =
                    (&hovered_debug_word, debug_state.hover_value)
                {
                    if word == cached_word {
                        if let Some(pos) = response.hover_pos() {
                            egui::Area::new(egui::Id::new("vcs_debug_hover_tip"))
                                .order(egui::Order::Tooltip)
                                .fixed_pos(pos + Vec2::new(14.0, 14.0))
                                .show(ui.ctx(), |ui| {
                                    egui::Frame::popup(ui.style())
                                        .fill(theme::current().panel_bg)
                                        .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                                        .show(ui, |ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{word} = {value}"))
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(theme::current().text),
                                            );
                                        });
                                });
                        }
                    }
                }
            }
            out.cursor_line_bottom = Some(Pos2::new(
                text_x,
                text_y + row_map.y_of_line(cursor_line, row_h) + row_h,
            ));
            // Rectángulo visible del editor en coordenadas de pantalla: el de
            // `rect` es el del contenido y se desplaza al hacer scroll. El
            // buscador flotante (062) se ancla a esta zona fija.
            let visible =
                Rect::from_min_max(viewport.min + rect.min.to_vec2(), viewport.max + rect.min.to_vec2());
            out.editor_rect = Some(if visible.width() > 0.0 && visible.height() > 0.0 {
                visible
            } else {
                rect
            });
        });

    out
}

/// Columnas de sangría con las que empieza la línea (tabulador = `TAB_WIDTH`).
fn indent_columns(line: &str) -> usize {
    line.chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .map(|c| if c == '\t' { TAB_WIDTH } else { 1 })
        .sum()
}

fn hit_test(
    doc: &Document,
    row_map: &RowMap,
    pos: Pos2,
    text_x: f32,
    text_y: f32,
    row_h: f32,
    char_w: f32,
) -> usize {
    let rel_x = pos.x - text_x;
    let rel_y = pos.y - text_y;
    let row = match row_map.row_at_y(rel_y.max(0.0), row_h) {
        Some(r) => r,
        None => 0,
    };
    let line = match row_map.kind(row) {
        RowKind::Lens(line) => line,
        RowKind::Line(line) => line,
    };
    let (start, end) = doc.line_char_range(line);
    let max_col = end.saturating_sub(start);
    let col = if rel_x <= 0.0 {
        0
    } else {
        ((rel_x / char_w) + 0.5).floor().max(0.0) as usize
    };
    start + col.min(max_col)
}

fn push_section(
    job: &mut egui::text::LayoutJob,
    chars: &[char],
    start: usize,
    end: usize,
    color: Color32,
    font_id: &FontId,
) {
    if end <= start {
        return;
    }
    let text: String = chars[start..end].iter().collect();
    job.append(
        &text,
        0.0,
        TextFormat {
            font_id: font_id.clone(),
            color,
            ..Default::default()
        },
    );
}

/// Parte `[start, end)` en tramos y atenúa los que caen dentro de un rango de
/// `using` sin usar (spec 082). El resto conserva su color.
#[allow(clippy::too_many_arguments)]
fn push_section_faded(
    job: &mut egui::text::LayoutJob,
    chars: &[char],
    start: usize,
    end: usize,
    color: Color32,
    font_id: &FontId,
    faded: &[(usize, usize)],
    background: Color32,
    light: bool,
) {
    if end <= start {
        return;
    }
    if faded.is_empty() {
        push_section(job, chars, start, end, color, font_id);
        return;
    }
    let mut pos = start;
    while pos < end {
        let inside = faded.iter().any(|(fs, fe)| pos >= *fs && pos < *fe);
        let mut next = end;
        for (fs, fe) in faded {
            if *fs > pos && *fs < next {
                next = *fs;
            }
            if *fe > pos && *fe < next && pos >= *fs {
                next = *fe;
            }
        }
        if next <= pos {
            next = end;
        }
        let segment = if inside {
            crate::highlight::dim_color(color, background, light)
        } else {
            color
        };
        push_section(job, chars, pos, next, segment, font_id);
        pos = next;
    }
}

/// Rango `(inicio, fin)` de la palabra que contiene `idx`, o `None` si la
/// posición no está sobre un carácter de palabra.
fn word_at(doc: &Document, idx: usize) -> Option<(usize, usize)> {
    let len = doc.len_chars();
    let mut idx = idx.min(len);
    if idx == len {
        if idx == 0 {
            return None;
        }
        idx -= 1;
    }
    let rope = doc.rope();
    if !vcs_core::is_word_char(rope.char(idx)) {
        return None;
    }
    let mut start = idx;
    while start > 0 && vcs_core::is_word_char(rope.char(start - 1)) {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < len && vcs_core::is_word_char(rope.char(end)) {
        end += 1;
    }
    Some((start, end))
}

fn select_word_at(doc: &mut Document, idx: usize) {
    let Some((start, end)) = word_at(doc, idx) else {
        return;
    };
    doc.set_cursor(end, false);
    doc.anchor = Some(start);
}

/// Indica si un evento de entrada corresponde a actividad de teclado o edición
/// de texto; los eventos de ratón, rueda, táctiles o de foco no cuentan como
/// tecleo (spec 082, FR-002).
fn is_typing_event(event: &Event) -> bool {
    match event {
        Event::Text(text) => !text.is_empty(),
        Event::Paste(_) | Event::Cut | Event::Copy => true,
        Event::Key { pressed: true, .. } => true,
        _ => false,
    }
}

/// Visibilidad del caret para un tiempo transcurrido desde la última actividad
/// de teclado o, si no la hubo, desde el inicio de la aplicación: ~530 ms
/// visible y ~530 ms oculto (spec 082, FR-001 y FR-003).
fn caret_visible_elapsed(elapsed_seconds: f64) -> bool {
    const BLINK_SECONDS: f64 = 0.53;
    let elapsed = if elapsed_seconds.is_finite() {
        elapsed_seconds.max(0.0)
    } else {
        0.0
    };
    (elapsed % (BLINK_SECONDS * 2.0)) < BLINK_SECONDS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_at_finds_identifier_bounds() {
        let doc = Document::from_text("a.cs", "var x = Filters.Add<Validation>();");
        assert_eq!(word_at(&doc, 8), Some((8, 15)));
        assert_eq!(word_at(&doc, 17), Some((16, 19)));
        assert_eq!(word_at(&doc, 20), Some((20, 30)));
        assert_eq!(word_at(&doc, 7), None);
        assert_eq!(word_at(&doc, 15), None);
        assert_eq!(word_at(&doc, doc.len_chars()), None);
    }

    #[test]
    fn indent_columns_expands_tabs() {
        assert_eq!(indent_columns("class A"), 0);
        assert_eq!(indent_columns("    private int x;"), 4);
        assert_eq!(indent_columns("\t\treturn x;"), 8);
        assert_eq!(indent_columns("  \tmixed"), 6);
    }

    #[test]
    fn lens_text_pluralizes_spansih() {
        assert_eq!(lens_text(0), "0 referencias");
        assert_eq!(lens_text(1), "1 referencia");
        assert_eq!(lens_text(4), "4 referencias");
    }

    #[test]
    fn row_map_inserts_lens_rows_and_maps_lines() {
        let mut lenses = BTreeMap::new();
        lenses.insert(0, 2);
        lenses.insert(2, 1);
        let map = RowMap::build(4, &lenses);
        // Filas: lente(0), línea(0), línea(1), lente(2), línea(2), línea(3).
        assert_eq!(map.row_count(), 6);
        assert_eq!(map.kind(0), RowKind::Lens(0));
        assert_eq!(map.kind(1), RowKind::Line(0));
        assert_eq!(map.kind(2), RowKind::Line(1));
        assert_eq!(map.kind(3), RowKind::Lens(2));
        assert_eq!(map.kind(4), RowKind::Line(2));
        assert_eq!(map.kind(5), RowKind::Line(3));
        assert_eq!(map.line_row(0), 1);
        assert_eq!(map.line_row(1), 2);
        assert_eq!(map.line_row(2), 4);
        assert_eq!(map.line_row(3), 5);
        assert_eq!(map.lens_row(0), Some(0));
        assert_eq!(map.lens_row(1), None);
        assert_eq!(map.lens_row(2), Some(3));
    }

    #[test]
    fn row_map_heights_and_hit_rows() {
        let mut lenses = BTreeMap::new();
        lenses.insert(1, 3);
        let map = RowMap::build(3, &lenses);
        let row_h = 20.0;
        // Filas: línea(0) 0..20, lente(1) 20..36, línea(1) 36..56, línea(2) 56..76.
        assert!((map.total_height(row_h) - 76.0).abs() < 0.01);
        assert!((map.y_of_line(0, row_h) - 0.0).abs() < 0.01);
        assert!((map.y_of_line(1, row_h) - 36.0).abs() < 0.01);
        assert!((map.y_of_line(2, row_h) - 56.0).abs() < 0.01);
        assert_eq!(map.row_at_y(10.0, row_h), Some(0));
        assert_eq!(map.row_at_y(25.0, row_h), Some(1));
        assert_eq!(map.row_at_y(40.0, row_h), Some(2));
        assert_eq!(map.row_at_y(60.0, row_h), Some(3));
        assert!((map.height_of_row(1, row_h) - 16.0).abs() < 0.01);
    }

    #[test]
    fn gutter_hit_maps_code_rows_and_skips_lens_rows() {
        let mut lenses = BTreeMap::new();
        lenses.insert(1, 2);
        let map = RowMap::build(3, &lenses);
        let row_h = 20.0;
        let text_y = 10.0;
        // Fila 0 = línea 0 (10..30), fila 1 = lente 1 (30..46),
        // fila 2 = línea 1 (46..66), fila 3 = línea 2 (66..86).
        assert_eq!(gutter_hit(20.0, text_y, row_h, &map), Some(0));
        assert_eq!(gutter_hit(38.0, text_y, row_h, &map), None);
        assert_eq!(gutter_hit(56.0, text_y, row_h, &map), Some(1));
        assert_eq!(gutter_hit(76.0, text_y, row_h, &map), Some(2));
    }

    #[test]
    fn compute_fold_ranges_ignores_strings_and_comments() {
        let code = "\
namespace Demo
{
    // { no cuenta
    class Foo
    {
        string s = \"{\\n}\";
        void Bar()
        {
            /* { tampoco } */
            if (true)
            {
                return;
            }
        }
    }
}";
        let ranges = compute_fold_ranges(code);
        assert_eq!(ranges.len(), 4);
        assert_eq!(ranges[0], FoldRange { start_line: 1, end_line: 15 });
        assert_eq!(ranges[1], FoldRange { start_line: 4, end_line: 14 });
        assert_eq!(ranges[2], FoldRange { start_line: 7, end_line: 13 });
        assert_eq!(ranges[3], FoldRange { start_line: 10, end_line: 12 });
    }

    #[test]
    fn row_map_hides_folded_lines() {
        let mut folded = BTreeSet::new();
        folded.insert((1, 3));
        let hidden = hidden_lines_for_folds(&folded);
        assert_eq!(hidden, BTreeSet::from([2, 3]));
        let map = RowMap::build_with_folds(5, &BTreeMap::new(), &hidden);
        // Visibles: líneas 0, 1, 4.
        assert_eq!(map.row_count(), 3);
        assert_eq!(map.kind(0), RowKind::Line(0));
        assert_eq!(map.kind(1), RowKind::Line(1));
        assert_eq!(map.kind(2), RowKind::Line(4));
    }

    #[test]
    fn apply_text_edits_single_undo_step() {
        let mut doc = Document::from_text("test.cs", "int x = 1\nConsole.WriteLine(x);");
        let edits = vec![vcs_csharp::TextEdit {
            start_line: 0,
            start_col: 9,
            end_line: 0,
            end_col: 9,
            new_text: ";".to_string(),
        }];
        assert!(apply_text_edits_single_undo(&mut doc, &edits));
        assert_eq!(doc.text(), "int x = 1;\nConsole.WriteLine(x);");
        assert!(doc.undo());
        assert_eq!(doc.text(), "int x = 1\nConsole.WriteLine(x);");
    }

    #[test]
    fn typing_event_ignores_mouse_wheel_and_pointer() {
        assert!(is_typing_event(&Event::Text("a".to_string())));
        assert!(is_typing_event(&Event::Paste("abc".to_string())));
        assert!(is_typing_event(&Event::Cut));
        assert!(is_typing_event(&Event::Copy));
        assert!(is_typing_event(&Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }));
        assert!(!is_typing_event(&Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }));
        assert!(!is_typing_event(&Event::Text(String::new())));
        assert!(!is_typing_event(&Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: Vec2::new(0.0, -40.0),
            modifiers: egui::Modifiers::NONE,
        }));
        assert!(!is_typing_event(&Event::PointerMoved(Pos2::new(10.0, 20.0))));
        assert!(!is_typing_event(&Event::PointerButton {
            pos: Pos2::new(10.0, 20.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }));
        assert!(!is_typing_event(&Event::WindowFocused(true)));
        assert!(!is_typing_event(&Event::Zoom(1.1)));
    }

    #[test]
    fn caret_blink_phase_and_reset() {
        assert!(caret_visible_elapsed(0.0));
        assert!(caret_visible_elapsed(0.529));
        assert!(!caret_visible_elapsed(0.53));
        assert!(!caret_visible_elapsed(1.059));
        assert!(caret_visible_elapsed(1.06));
        assert!(caret_visible_elapsed(1.2));
        assert!(!caret_visible_elapsed(1.7));
        assert!(caret_visible_elapsed(2.2));
        assert!(caret_visible_elapsed(-0.2));
        assert!(caret_visible_elapsed(f64::NAN));
    }
}
