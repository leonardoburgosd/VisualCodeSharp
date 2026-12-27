//! Right-docked Solution Explorer, styled after Visual Studio 2026.
//!
//! Renders the solution tree built in `solution.rs`, a package vulnerability
//! banner, search, context menus and full arrow-key navigation.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Align2, FontFamily, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};

use crate::icons::{self, Icon};
use crate::runner::VulnerablePackage;
use crate::solution::{ExplorerNode, NodeKind};
use crate::theme;

const ROW_HEIGHT: f32 = 22.0;
const INDENT: f32 = 14.0;
const CHEVRON_AREA: f32 = 16.0;
const TAB_BAR_HEIGHT: f32 = 26.0;

/// Pestañas inferiores del panel derecho.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PanelTab {
    #[default]
    Explorer,
    Chat,
}

pub struct ExplorerState {
    pub expanded: HashSet<String>,
    pub selected: Option<String>,
    pub search: String,
    pub pending_focus: bool,
    pub scroll_to_selected: bool,
    pub active_tab: PanelTab,
}

impl Default for ExplorerState {
    fn default() -> Self {
        Self {
            expanded: HashSet::new(),
            selected: None,
            search: String::new(),
            pending_focus: false,
            scroll_to_selected: false,
            active_tab: PanelTab::Explorer,
        }
    }
}

#[derive(Default)]
pub struct ExplorerOutput {
    /// Apertura explícita (doble clic, teclado o menú contextual): pestaña fijada.
    pub open_file: Option<PathBuf>,
    /// Clic simple en un archivo: se abre como pestaña de vista previa.
    pub preview_file: Option<PathBuf>,
    pub startup_project: Option<PathBuf>,
    pub build_project: Option<PathBuf>,
    pub reveal_path: Option<PathBuf>,
    pub refresh: bool,
    pub open_vulnerabilities: bool,
    pub audit_requested: bool,
    /// Acciones del menú contextual de solución/proyecto (spec 076).
    pub context_actions: Vec<ExplorerContextAction>,
}

/// Acciones del menú contextual de la solución y de los proyectos que
/// `app.rs` consume reutilizando los manejadores existentes (spec 076).
#[derive(Clone, Debug, PartialEq)]
pub enum ExplorerContextAction {
    /// `None` usa el destino por defecto (`build_target`).
    BuildTarget(Option<PathBuf>),
    RebuildTarget(Option<PathBuf>),
    CleanTarget(Option<PathBuf>),
    NuGet,
    Restore,
    GitInit,
    Rename {
        path: Option<PathBuf>,
        kind: NodeKind,
    },
    CopyFullPath(Option<PathBuf>),
    OpenTerminal(Option<PathBuf>),
    Properties {
        kind: NodeKind,
        path: Option<PathBuf>,
    },
    AddExistingFile(PathBuf),
    AddExistingFolder(PathBuf),
}

impl ExplorerState {
    /// Expands the solution and every project, like Visual Studio does on load.
    pub fn reset_for(&mut self, tree: &[ExplorerNode]) {
        self.expanded.clear();
        self.selected = None;
        self.search.clear();
        fn walk(nodes: &[ExplorerNode], expanded: &mut HashSet<String>) {
            for node in nodes {
                match node.kind {
                    NodeKind::Solution => {
                        expanded.insert(node.id.clone());
                        walk(&node.children, expanded);
                    }
                    NodeKind::Project => {
                        expanded.insert(node.id.clone());
                    }
                    _ => {}
                }
            }
        }
        walk(tree, &mut self.expanded);
    }

    pub fn focus(&mut self) {
        self.pending_focus = true;
    }

    /// Expands every ancestor folder of `path` and selects the matching node.
    pub fn reveal(&mut self, tree: &[ExplorerNode], path: &Path) {
        let target = key(path);
        let mut chain = Vec::new();
        fn search(
            nodes: &[ExplorerNode],
            target: &str,
            chain: &mut Vec<String>,
        ) -> Option<String> {
            for node in nodes {
                let matches = node
                    .path
                    .as_ref()
                    .map(|p| key(p) == target)
                    .unwrap_or(false);
                chain.push(node.id.clone());
                if matches {
                    return Some(node.id.clone());
                }
                if let Some(found) = search(&node.children, target, chain) {
                    return Some(found);
                }
                chain.pop();
            }
            None
        }
        if let Some(id) = search(tree, &target, &mut chain) {
            for ancestor in chain.iter().take(chain.len().saturating_sub(1)) {
                self.expanded.insert(ancestor.clone());
            }
            self.selected = Some(id);
            self.scroll_to_selected = true;
        }
    }
}

struct VisibleRow<'a> {
    node: &'a ExplorerNode,
    depth: usize,
    parent: Option<usize>,
    has_children: bool,
    expanded: bool,
}

/// Recorta `text` para que quepa en `max_width` y añade «…» al final si se
/// acorta. Evita que los textos se monten sobre los controles vecinos.
fn ellipsize(ui: &egui::Ui, text: &str, font: &FontId, max_width: f32) -> String {
    let width = |value: &str| {
        ui.fonts(|f| f.layout_no_wrap(value.to_string(), font.clone(), theme::current().text).size().x)
    };
    ellipsize_with(text, max_width, &width)
}

/// Recorta `text` a `max_width` usando la función de medida dada. Si no cabe,
/// termina en «…» sin cortar a mitad de palabra.
pub fn ellipsize_with(text: &str, max_width: f32, width: &dyn Fn(&str) -> f32) -> String {
    if width(text) <= max_width {
        return text.to_string();
    }
    if max_width <= 0.0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut low = 0usize;
    let mut high = chars.len();
    while low < high {
        let mid = (low + high + 1) / 2;
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if width(&candidate) <= max_width {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    // Si no cabe ni siquiera la primera letra, al menos se muestra «…».
    if low == 0 {
        return "…".to_string();
    }
    // Si el corte cae a mitad de una palabra, retrocede hasta el último espacio
    // para no mostrar palabras incompletas.
    let mut prefix: String = chars[..low].iter().collect();
    if low < chars.len() && !chars[low].is_whitespace() {
        if let Some(space) = prefix.rfind(char::is_whitespace) {
            if space > 0 {
                prefix.truncate(space);
            }
        }
    }
    let mut result = prefix.trim_end().to_string();
    result.push('…');
    result
}

/// Barra inferior de pestañas del panel: «Explorador de soluciones» y «Chat».
/// Cada etiqueta se recorta con «…» si no cabe y muestra el texto completo en
/// un tooltip. Devuelve la pestaña pulsada, si cambia.
pub fn show_tabs(ui: &mut egui::Ui, state: &mut ExplorerState) -> Option<PanelTab> {
    let full_w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(full_w, TAB_BAR_HEIGHT), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, theme::current().tab_inactive_bg);
    ui.painter().line_segment(
        [rect.left_top(), rect.right_top()],
        Stroke::new(1.0_f32, theme::current().border_soft),
    );
    let tabs: [(PanelTab, &str); 2] = [
        (PanelTab::Explorer, "Explorador de soluciones"),
        (PanelTab::Chat, "Chat"),
    ];
    let tab_w = (full_w / tabs.len() as f32).max(1.0);
    let font = FontId::proportional(11.0);
    let mut clicked = None;
    for (index, (tab, label)) in tabs.iter().enumerate() {
        let min_x = rect.min.x + tab_w * index as f32;
        let max_x = if index + 1 == tabs.len() {
            rect.max.x
        } else {
            rect.min.x + tab_w * (index + 1) as f32
        };
        let tab_rect = Rect::from_min_max(
            Pos2::new(min_x, rect.min.y),
            Pos2::new(max_x, rect.max.y),
        );
        let resp = ui.interact(
            tab_rect,
            egui::Id::new(("vcs_panel_tab", index)),
            Sense::click(),
        );
        let active = state.active_tab == *tab;
        if active {
            ui.painter().rect_filled(
                Rect::from_min_max(tab_rect.min, Pos2::new(tab_rect.max.x - 1.0, tab_rect.max.y)),
                0.0,
                theme::current().tab_active_bg,
            );
            ui.painter().line_segment(
                [tab_rect.left_top(), tab_rect.right_top()],
                Stroke::new(1.0_f32, theme::current().accent),
            );
        } else if resp.hovered() {
            ui.painter().rect_filled(tab_rect, 0.0, theme::current().hover);
        }
        let text_color = if active {
            theme::current().text_bright
        } else if resp.hovered() {
            theme::current().text
        } else {
            theme::current().text_dim
        };
        let text = ellipsize(ui, label, &font, (tab_rect.width() - 12.0).max(0.0));
        ui.painter().text(
            tab_rect.center(),
            Align2::CENTER_CENTER,
            text,
            font.clone(),
            text_color,
        );
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let resp = resp.on_hover_text(*label);
        if resp.clicked() && !active {
            state.active_tab = *tab;
            clicked = Some(*tab);
        }
    }
    clicked
}

pub fn show_explorer(
    ui: &mut egui::Ui,
    state: &mut ExplorerState,
    tree: &[ExplorerNode],
    vulnerable: &[VulnerablePackage],
    _audit_done: bool,
    _has_packages: bool,
    _has_solution: bool,
    solution_name: Option<&str>,
    active_path: Option<&Path>,
    git_branch: Option<&str>,
    git_is_repo: bool,
) -> ExplorerOutput {
    let mut output = ExplorerOutput::default();
    let width = ui.available_width();
    let focus_id = egui::Id::new("vcs_explorer_keyboard");
    let focus_response = ui.interact(ui.max_rect(), focus_id, Sense::click());
    if state.pending_focus {
        focus_response.request_focus();
        state.pending_focus = false;
    }
    let has_focus = focus_response.has_focus() || ui.memory(|m| m.has_focus(focus_id));

    // ---------------------------------------------------------------- header
    ui.horizontal(|ui| {
        // Título con puntos suspensivos si no cabe: nunca se monta sobre los
        // botones de la derecha (actualizar, contraer, más acciones).
        let controls_w = 78.0;
        let title_font = theme::semibold(12.0);
        let title = ellipsize(
            ui,
            "Explorador de soluciones",
            &title_font,
            (width - controls_w).max(24.0),
        );
        ui.add(
            egui::Label::new(
                RichText::new(title)
                    .font(title_font)
                    .color(theme::current().text_bright),
            )
            .selectable(false),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let more = ui.menu_button(
                RichText::new("\u{e712}")
                    .font(theme::icons(9.5))
                    .color(theme::current().text_dim),
                |ui| {
                    if ui.button("Actualizar").clicked() {
                        output.refresh = true;
                        ui.close_menu();
                    }
                    if ui.button("Contraer todo").clicked() {
                        state.expanded.clear();
                        ui.close_menu();
                    }
                    if ui.button("Analizar paquetes NuGet").clicked() {
                        output.audit_requested = true;
                        ui.close_menu();
                    }
                    if ui.button("Ver vulnerabilidades").clicked() {
                        output.open_vulnerabilities = true;
                        ui.close_menu();
                    }
                },
            );
            more.response.on_hover_text("Más acciones");
            if icons::compact_button(ui, Icon::Refresh, "Actualizar", true).clicked() {
                output.refresh = true;
            }
            if icons::compact_button(ui, Icon::ChevronUp, "Contraer todo", true).clicked() {
                state.expanded.clear();
            }
        });
    });

    // ---------------------------------------------------------------- search
    let search_id = egui::Id::new("vcs_explorer_search");
    let search_rect = egui::Rect::from_min_size(
        ui.cursor().min,
        Vec2::new(width, 24.0),
    );
    ui.allocate_rect(search_rect, Sense::hover());
    ui.painter()
        .rect_filled(search_rect, 4.0, theme::current().ide_bg);
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(search_rect.min.x + 12.0, search_rect.center().y),
            Vec2::splat(11.5),
        ),
        Icon::Search,
        theme::current().text_faint,
    );
    let text_rect = Rect::from_min_max(
        Pos2::new(search_rect.min.x + 24.0, search_rect.min.y + 3.0),
        Pos2::new(search_rect.max.x - 22.0, search_rect.max.y - 3.0),
    );
    // El texto de ayuda también se recorta con «…» si no cabe en el ancho
    // disponible, para que nunca se corte a mitad de palabra.
    let hint = ellipsize(
        ui,
        "Buscar en el Explorador de soluciones",
        &FontId::proportional(11.5),
        text_rect.width(),
    );
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(text_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    child.add(
        egui::TextEdit::singleline(&mut state.search)
            .id(search_id)
            .hint_text(
                RichText::new(hint)
                    .size(10.8)
                    .color(theme::current().text_faint),
            )
            .frame(false)
            .desired_width(text_rect.width())
            .text_color(theme::current().text)
            .font(FontId::proportional(11.5)),
    );
    if !state.search.is_empty() {
        let clear_rect = Rect::from_center_size(
            Pos2::new(search_rect.max.x - 12.0, search_rect.center().y),
            Vec2::splat(16.0),
        );
        let resp = ui.interact(clear_rect, egui::Id::new("vcs_explorer_clear"), Sense::click());
        if resp.clicked() {
            state.search.clear();
        }
        icons::paint(
            ui.painter(),
            clear_rect.shrink(4.0),
            Icon::Close,
            if resp.hovered() {
                theme::current().text
            } else {
                theme::current().text_faint
            },
        );
    }
    ui.add_space(4.0);

    // ---------------------------------------------------------------- vulnerability banner
    if !vulnerable.is_empty() {
        let count = unique_vulnerable_packages(vulnerable);
        let message = if count == 1 {
            "1 paquete con vulnerabilidades conocidas".to_string()
        } else {
            format!("{count} paquetes con vulnerabilidades conocidas")
        };
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 40.0), Sense::click());
        ui.painter()
            .rect_filled(rect, 4.0, theme::current().warn_banner_bg);
        ui.painter().rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0_f32, theme::current().warn_banner_border),
            egui::StrokeKind::Inside,
        );
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                Pos2::new(rect.min.x + 16.0, rect.center().y),
                Vec2::splat(12.0),
            ),
            Icon::Warning,
            theme::current().warning,
        );
        ui.painter().text(
            Pos2::new(rect.min.x + 30.0, rect.center().y - 7.0),
            Align2::LEFT_CENTER,
            message,
            FontId::proportional(10.8),
            theme::current().warn_banner_text,
        );
        ui.painter().text(
            Pos2::new(rect.min.x + 30.0, rect.center().y + 8.0),
            Align2::LEFT_CENTER,
            "Haz clic para ver los detalles y actualizar",
            FontId::proportional(9.6),
            theme::current().warn_banner_text.gamma_multiply(0.8),
        );
        if resp.clicked() {
            output.open_vulnerabilities = true;
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        ui.add_space(4.0);
    }
    // Sin vulnerabilidades no se muestra ningún texto ni estado: solo aparece
    // el aviso cuando hay paquetes con vulnerabilidades conocidas.

    ui.separator();

    // ---------------------------------------------------------------- flatten rows
    let query = state.search.trim().to_lowercase();
    let mut rows: Vec<VisibleRow> = Vec::new();
    collect_rows(tree, &query, &state.expanded, 0, None, &mut rows);

    // Clamp selection.
    state.selected = state
        .selected
        .clone()
        .filter(|id| rows.iter().any(|row| row.node.id == *id));

    // ---------------------------------------------------------------- keyboard
    if has_focus && !rows.is_empty() {
        let current = state
            .selected
            .as_ref()
            .and_then(|id| rows.iter().position(|row| row.node.id == *id));
        let mut new_selection: Option<usize> = None;
        let mut toggle: Option<usize> = None;
        let mut activate_idx: Option<usize> = None;
        let mut rename_idx: Option<usize> = None;
        let mut properties_idx: Option<usize> = None;

        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
            new_selection = Some(match current {
                Some(index) => (index + 1).min(rows.len() - 1),
                None => 0,
            });
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
            new_selection = Some(match current {
                Some(index) => index.saturating_sub(1),
                None => 0,
            });
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Home)) {
            new_selection = Some(0);
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::End)) {
            new_selection = Some(rows.len() - 1);
        }
        if let Some(index) = current {
            let row = &rows[index];
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                if row.has_children {
                    if !row.expanded {
                        toggle = Some(index);
                    } else if index + 1 < rows.len() {
                        new_selection = Some(index + 1);
                    }
                }
            }
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)) {
                if row.has_children && row.expanded && query.is_empty() {
                    toggle = Some(index);
                } else if let Some(parent) = row.parent {
                    new_selection = Some(parent);
                }
            }
            if ui.input_mut(|i| {
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Space)
            }) {
                activate_idx = Some(index);
            }
            // Renombrar (F2) y Propiedades (Alt+Enter) solo sobre los nodos
            // de solución y de proyecto (spec 076, FR-001/FR-002).
            if matches!(row.node.kind, NodeKind::Solution | NodeKind::Project) {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F2)) {
                    rename_idx = Some(index);
                }
                if ui.input_mut(|i| {
                    i.consume_key(egui::Modifiers::ALT, egui::Key::Enter)
                }) {
                    properties_idx = Some(index);
                }
            }
        }

        if let Some(index) = rename_idx {
            let node = rows[index].node;
            output.context_actions.push(ExplorerContextAction::Rename {
                path: node.path.clone(),
                kind: node.kind,
            });
        }
        if let Some(index) = properties_idx {
            let node = rows[index].node;
            output
                .context_actions
                .push(ExplorerContextAction::Properties {
                    kind: node.kind,
                    path: node.path.clone(),
                });
        }

        if let Some(index) = new_selection {
            state.selected = Some(rows[index].node.id.clone());
            state.scroll_to_selected = true;
        }
        if let Some(index) = toggle {
            let row = &rows[index];
            if state.expanded.contains(&row.node.id) {
                state.expanded.remove(&row.node.id);
            } else {
                state.expanded.insert(row.node.id.clone());
            }
        }
        if let Some(index) = activate_idx {
            activate_node(&rows[index].node, state, &mut output, true);
        }
    }

    // ---------------------------------------------------------------- tree
    // Ancho del contenido: el mayor entre el panel y la fila más larga
    // (sangría + icono + etiqueta + badge). Así el ScrollArea horizontal deja
    // ver completos los nombres de proyectos/archivos largos sin recortarlos.
    let font_semibold =
        FontId::new(12.0, FontFamily::Name(theme::FONT_UI_SEMIBOLD.into()));
    let font_regular = FontId::proportional(12.0);
    let mut content_w = width;
    for row in rows.iter() {
        let node = row.node;
        let text_x = 6.0 + row.depth as f32 * INDENT + CHEVRON_AREA + 22.0;
        let font = if node.kind == NodeKind::Project || node.kind == NodeKind::Solution {
            font_semibold.clone()
        } else {
            font_regular.clone()
        };
        let label_w = ui.fonts(|f| {
            f.layout_no_wrap(node.label.clone(), font, theme::current().text)
                .size()
                .x
        });
        let reserved = if node.warning.is_some() || node.badge.is_some() {
            72.0
        } else {
            10.0
        };
        content_w = content_w.max(text_x + label_w + reserved + 8.0);
    }
    let mut toggles: Vec<String> = Vec::new();
    let mut context_actions: Vec<ContextAction> = Vec::new();
    egui::ScrollArea::both()
        .id_salt("vcs_explorer_tree")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if rows.is_empty() {
                ui.add_space(18.0);
                let text = if !query.is_empty() {
                    "No se encontraron coincidencias."
                } else if tree.is_empty() {
                    "No hay ninguna solución abierta."
                } else {
                    "Sin elementos."
                };
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(text).size(11.5).color(theme::current().text_dim));
                    if tree.is_empty() {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Abre un proyecto o una carpeta desde Archivo.")
                                .size(10.5)
                                .color(theme::current().text_faint),
                        );
                    }
                });
                return;
            }

            for row in rows.iter() {
                let node = row.node;
                let selected = state.selected.as_deref() == Some(node.id.as_str());
                let is_active = active_path
                    .and_then(|path| node.path.as_deref().map(|p| (path, p)))
                    .map(|(a, b)| eq_path(a, b))
                    .unwrap_or(false);
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(content_w, ROW_HEIGHT), Sense::click());
                let hovered = response.hovered();
                if selected {
                    ui.painter().rect_filled(rect, 0.0, theme::current().selected);
                    ui.painter().rect_filled(
                        Rect::from_min_size(rect.min, Vec2::new(2.0, rect.height())),
                        0.0,
                        theme::current().accent,
                    );
                } else if hovered {
                    ui.painter().rect_filled(rect, 0.0, theme::current().hover);
                }
                if is_active && !selected {
                    ui.painter()
                        .rect_filled(rect, 0.0, theme::current().selected.gamma_multiply(0.45));
                }

                let x = rect.min.x + 6.0 + row.depth as f32 * INDENT;
                // Indent guides.
                for guide in 0..row.depth {
                    let gx = rect.min.x + 6.0 + guide as f32 * INDENT + CHEVRON_AREA / 2.0;
                    ui.painter().line_segment(
                        [Pos2::new(gx, rect.min.y), Pos2::new(gx, rect.max.y)],
                        Stroke::new(1.0_f32, theme::current().border_soft.gamma_multiply(0.75)),
                    );
                }

                // Chevron.
                let chevron_rect = Rect::from_center_size(
                    Pos2::new(x + CHEVRON_AREA / 2.0, rect.center().y),
                    Vec2::splat(12.0),
                );
                if row.has_children {
                    let glyph = if row.expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::ChevronRight
                    };
                    icons::paint(
                        ui.painter(),
                        chevron_rect.shrink(3.0),
                        glyph,
                        if selected || hovered {
                            theme::current().text
                        } else {
                            theme::current().text_dim
                        },
                    );
                    let chevron_response = ui.interact(
                        chevron_rect,
                        egui::Id::new(("vcs_explorer_chevron", &node.id)),
                        Sense::click(),
                    );
                    if chevron_response.clicked() {
                        toggles.push(node.id.clone());
                    }
                    chevron_response.on_hover_cursor(egui::CursorIcon::PointingHand);
                }

                // Icon.
                let icon_rect = Rect::from_center_size(
                    Pos2::new(x + CHEVRON_AREA + 10.0, rect.center().y),
                    Vec2::splat(13.5),
                );
                let icon = file_icon_for_row(node, row.expanded);
                icons::paint(ui.painter(), icon_rect, icon, icon.tint());

                // Label.
                let text_x = x + CHEVRON_AREA + 22.0;
                let right_reserved = if node.warning.is_some() || node.badge.is_some() {
                    72.0
                } else {
                    8.0
                };
                let clip = Rect::from_min_max(
                    Pos2::new(text_x, rect.min.y),
                    Pos2::new(rect.max.x - right_reserved, rect.max.y),
                );
                let text_color = if selected || is_active {
                    theme::current().text_bright
                } else {
                    theme::current().text
                };
                let font = if node.kind == NodeKind::Project || node.kind == NodeKind::Solution {
                    FontId::new(12.0, FontFamily::Name(theme::FONT_UI_SEMIBOLD.into()))
                } else {
                    FontId::proportional(12.0)
                };
                let label = node.label.clone();
                ui.painter().with_clip_rect(clip).text(
                    Pos2::new(text_x, rect.center().y),
                    Align2::LEFT_CENTER,
                    &label,
                    font,
                    text_color,
                );

                let mut right_x = rect.max.x - 8.0;

                // Warning marker.
                if node.warning.is_some() {
                    icons::paint(
                        ui.painter(),
                        Rect::from_center_size(
                            Pos2::new(right_x - 6.0, rect.center().y),
                            Vec2::splat(11.5),
                        ),
                        Icon::Warning,
                        theme::current().warning,
                    );
                    right_x -= 18.0;
                }
                // Badge (package version or project count).
                if let Some(badge) = &node.badge {
                    let clip = Rect::from_min_max(
                        Pos2::new(text_x + 40.0, rect.min.y),
                        Pos2::new(right_x, rect.max.y),
                    );
                    let badge_text: String = badge.chars().take(26).collect();
                    ui.painter().with_clip_rect(clip).text(
                        Pos2::new(right_x, rect.center().y),
                        Align2::RIGHT_CENTER,
                        badge_text,
                        FontId::proportional(10.0),
                        theme::current().text_faint,
                    );
                }

                // Interaction.
                let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                let mut response = response;
                if let Some(warning) = &node.warning {
                    response = response.on_hover_text(warning);
                } else if let Some(path) = &node.path {
                    if node.kind == NodeKind::File {
                        response = response.on_hover_text(path.to_string_lossy());
                    } else {
                        response = response.on_hover_text(node.label.clone());
                    }
                } else {
                    response = response.on_hover_text(node.label.clone());
                }
                if response.double_clicked() {
                    state.selected = Some(node.id.clone());
                    focus_response.request_focus();
                    activate_node(node, state, &mut output, false);
                } else if response.clicked() {
                    state.selected = Some(node.id.clone());
                    focus_response.request_focus();
                    if node.kind == NodeKind::File {
                        if let Some(path) = &node.path {
                            output.preview_file = Some(path.clone());
                        }
                    }
                }
                if state.scroll_to_selected && selected {
                    response.scroll_to_me(Some(Align::Center));
                }

                response.context_menu(|ui| {
                    ui.set_min_width(230.0);
                    match node.kind {
                        NodeKind::File => {
                            if ui.button("Abrir").clicked() {
                                context_actions.push(ContextAction::Open(node.path.clone()));
                                ui.close_menu();
                            }
                            if ui.button("Abrir carpeta contenedora").clicked() {
                                context_actions
                                    .push(ContextAction::Reveal(node.path.clone()));
                                ui.close_menu();
                            }
                            if let Some(path) = &node.path {
                                if ui.button("Copiar ruta de acceso").clicked() {
                                    ui.ctx().copy_text(path.to_string_lossy().to_string());
                                    ui.close_menu();
                                }
                            }
                        }
                        NodeKind::Project => {
                            if ui.button("Establecer como proyecto de inicio").clicked() {
                                context_actions
                                    .push(ContextAction::Startup(node.path.clone()));
                                ui.close_menu();
                            }
                            if ui.button("Compilar").clicked() {
                                context_actions
                                    .push(ContextAction::Build(node.path.clone()));
                                ui.close_menu();
                            }
                            if ui.button("Recompilar proyecto").clicked() {
                                output.context_actions.push(
                                    ExplorerContextAction::RebuildTarget(node.path.clone()),
                                );
                                ui.close_menu();
                            }
                            if ui.button("Limpiar proyecto").clicked() {
                                output.context_actions.push(
                                    ExplorerContextAction::CleanTarget(node.path.clone()),
                                );
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Administrar paquetes NuGet…").clicked() {
                                output.context_actions.push(ExplorerContextAction::NuGet);
                                ui.close_menu();
                            }
                            if ui.button("Restaurar paquetes NuGet").clicked() {
                                output.context_actions.push(ExplorerContextAction::Restore);
                                ui.close_menu();
                            }
                            ui.separator();
                            ui.menu_button("Agregar ▸", |ui| {
                                ui.set_min_width(210.0);
                                if let Some(path) = &node.path {
                                    let dir = node_dir(path);
                                    if ui.button("Archivo existente…").clicked() {
                                        output.context_actions.push(
                                            ExplorerContextAction::AddExistingFile(dir.clone()),
                                        );
                                        ui.close_menu();
                                    }
                                    if ui.button("Carpeta existente…").clicked() {
                                        output.context_actions.push(
                                            ExplorerContextAction::AddExistingFolder(dir),
                                        );
                                        ui.close_menu();
                                    }
                                }
                            });
                            ui.separator();
                            node_common_actions(
                                ui,
                                node,
                                &mut context_actions,
                                &mut output.context_actions,
                            );
                            if row.has_children {
                                ui.separator();
                                node_subtree_actions(ui, node, &mut state.expanded);
                            }
                        }
                        NodeKind::Solution => {
                            if ui.button("Compilar solución").clicked() {
                                output.context_actions.push(
                                    ExplorerContextAction::BuildTarget(node.path.clone()),
                                );
                                ui.close_menu();
                            }
                            if ui.button("Recompilar solución").clicked() {
                                output.context_actions.push(
                                    ExplorerContextAction::RebuildTarget(node.path.clone()),
                                );
                                ui.close_menu();
                            }
                            if ui.button("Limpiar solución").clicked() {
                                output.context_actions.push(
                                    ExplorerContextAction::CleanTarget(node.path.clone()),
                                );
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Administrar paquetes NuGet…").clicked() {
                                output.context_actions.push(ExplorerContextAction::NuGet);
                                ui.close_menu();
                            }
                            if ui.button("Restaurar paquetes NuGet").clicked() {
                                output.context_actions.push(ExplorerContextAction::Restore);
                                ui.close_menu();
                            }
                            if !git_is_repo {
                                ui.separator();
                                if ui.button("Crear repositorio Git…").clicked() {
                                    output
                                        .context_actions
                                        .push(ExplorerContextAction::GitInit);
                                    ui.close_menu();
                                }
                            }
                            ui.separator();
                            node_common_actions(
                                ui,
                                node,
                                &mut context_actions,
                                &mut output.context_actions,
                            );
                            if row.has_children {
                                ui.separator();
                                node_subtree_actions(ui, node, &mut state.expanded);
                            }
                        }
                        _ => {
                            if row.has_children {
                                if ui.button("Expandir todo").clicked() {
                                    toggle_subtree(node, &mut state.expanded, true);
                                    ui.close_menu();
                                }
                                if ui.button("Contraer todo").clicked() {
                                    toggle_subtree(node, &mut state.expanded, false);
                                    ui.close_menu();
                                }
                            }
                            if let Some(path) = &node.path {
                                if node.kind == NodeKind::Folder
                                    && ui.button("Abrir carpeta contenedora").clicked()
                                {
                                    context_actions
                                        .push(ContextAction::Reveal(Some(path.clone())));
                                    ui.close_menu();
                                }
                            }
                            if node.icon == Icon::Package {
                                if node.warning.is_some()
                                    && ui
                                        .button("Ver vulnerabilidades")
                                        .clicked()
                                {
                                    output.open_vulnerabilities = true;
                                    ui.close_menu();
                                }
                                if ui.button("Administrar paquetes NuGet").clicked() {
                                    output.open_vulnerabilities = true;
                                    ui.close_menu();
                                }
                            }
                        }
                    }
                    ui.separator();
                    if ui.button("Actualizar").clicked() {
                        output.refresh = true;
                        ui.close_menu();
                    }
                    if matches!(node.kind, NodeKind::Solution | NodeKind::Project)
                        && ui.button("Propiedades (Alt+Enter)").clicked()
                    {
                        output.context_actions.push(ExplorerContextAction::Properties {
                            kind: node.kind,
                            path: node.path.clone(),
                        });
                        ui.close_menu();
                    }
                });

                // Row rendered.
            }
        });
    state.scroll_to_selected = false;

    for id in toggles {
        if state.expanded.contains(&id) {
            state.expanded.remove(&id);
        } else {
            state.expanded.insert(id);
        }
    }
    for action in context_actions {
        match action {
            ContextAction::Open(path) => {
                if let Some(path) = path {
                    output.open_file = Some(path);
                }
            }
            ContextAction::Reveal(path) => {
                if let Some(path) = path {
                    output.reveal_path = Some(path);
                }
            }
            ContextAction::Startup(path) => {
                if let Some(path) = path {
                    output.startup_project = Some(path);
                }
            }
            ContextAction::Build(path) => {
                if let Some(path) = path {
                    output.build_project = Some(path);
                }
            }
        }
    }

    // ---------------------------------------------------------------- footer
    ui.separator();
    ui.horizontal(|ui| {
        if let Some(branch) = git_branch {
            icons::paint(
                ui.painter(),
                Rect::from_center_size(
                    Pos2::new(ui.cursor().min.x + 8.0, ui.cursor().min.y + 9.0),
                    Vec2::splat(12.0),
                ),
                Icon::Git,
                theme::current().git_orange,
            );
            ui.add_space(18.0);
            ui.label(
                RichText::new(branch)
                    .size(10.8)
                    .color(theme::current().text_dim),
            );
        } else {
            ui.label(
                RichText::new("Agregar al control de código fuente")
                    .size(10.8)
                    .color(theme::current().text_dim),
            );
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(name) = solution_name {
                ui.label(
                    RichText::new(format!("Inicio: {name}"))
                        .size(10.0)
                        .color(theme::current().text_faint),
                );
            }
        });
    });

    output
}

enum ContextAction {
    Open(Option<PathBuf>),
    Reveal(Option<PathBuf>),
    Startup(Option<PathBuf>),
    Build(Option<PathBuf>),
}

/// Directorio de trabajo de un nodo: la propia carpeta si el nodo es una
/// carpeta, o la carpeta contenedora si es un archivo (`.sln`, `.csproj`…).
fn node_dir(path: &Path) -> PathBuf {
    if path.is_dir() {
        path.to_path_buf()
    } else {
        path.parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| path.to_path_buf())
    }
}

/// Acciones comunes de los nodos solución y proyecto: renombrar, copiar la
/// ruta completa, revelar en el explorador de archivos y abrir en la
/// terminal (spec 076, FR-001/FR-002).
fn node_common_actions(
    ui: &mut egui::Ui,
    node: &ExplorerNode,
    context_actions: &mut Vec<ContextAction>,
    output_actions: &mut Vec<ExplorerContextAction>,
) {
    if ui.button("Renombrar (F2)").clicked() {
        output_actions.push(ExplorerContextAction::Rename {
            path: node.path.clone(),
            kind: node.kind,
        });
        ui.close_menu();
    }
    if ui.button("Copiar ruta completa").clicked() {
        output_actions.push(ExplorerContextAction::CopyFullPath(node.path.clone()));
        ui.close_menu();
    }
    if ui.button("Abrir en el explorador de archivos").clicked() {
        context_actions.push(ContextAction::Reveal(node.path.clone()));
        ui.close_menu();
    }
    if ui.button("Abrir en la terminal").clicked() {
        output_actions.push(ExplorerContextAction::OpenTerminal(node.path.clone()));
        ui.close_menu();
    }
}

/// «Expandir todo» / «Contraer todo» de un subárbol del Explorador.
fn node_subtree_actions(ui: &mut egui::Ui, node: &ExplorerNode, expanded: &mut HashSet<String>) {
    if ui.button("Expandir todo").clicked() {
        toggle_subtree(node, expanded, true);
        ui.close_menu();
    }
    if ui.button("Contraer todo").clicked() {
        toggle_subtree(node, expanded, false);
        ui.close_menu();
    }
}

fn activate_node(
    node: &ExplorerNode,
    state: &mut ExplorerState,
    output: &mut ExplorerOutput,
    from_keyboard: bool,
) {
    match node.kind {
        NodeKind::File => {
            if let Some(path) = &node.path {
                output.open_file = Some(path.clone());
            }
        }
        NodeKind::Solution | NodeKind::Project | NodeKind::Folder | NodeKind::Virtual => {
            if node.children.is_empty() {
                return;
            }
            if from_keyboard {
                if state.expanded.contains(&node.id) {
                    state.expanded.remove(&node.id);
                } else {
                    state.expanded.insert(node.id.clone());
                }
            } else if state.expanded.contains(&node.id) {
                state.expanded.remove(&node.id);
            } else {
                state.expanded.insert(node.id.clone());
            }
        }
    }
}

fn collect_rows<'a>(
    nodes: &'a [ExplorerNode],
    query: &str,
    expanded: &HashSet<String>,
    depth: usize,
    parent: Option<usize>,
    out: &mut Vec<VisibleRow<'a>>,
) {
    for node in nodes {
        if !query.is_empty() && !subtree_matches(node, query) {
            continue;
        }
        let has_children = !node.children.is_empty();
        let is_expanded =
            has_children && ((query.is_empty() && expanded.contains(&node.id)) || !query.is_empty());
        let index = out.len();
        out.push(VisibleRow {
            node,
            depth,
            parent,
            has_children,
            expanded: is_expanded,
        });
        if is_expanded {
            collect_rows(&node.children, query, expanded, depth + 1, Some(index), out);
        }
    }
}

fn subtree_matches(node: &ExplorerNode, query: &str) -> bool {
    if node.label.to_lowercase().contains(query)
        || node
            .badge
            .as_deref()
            .map(|badge| badge.to_lowercase().contains(query))
            .unwrap_or(false)
    {
        return true;
    }
    node.children.iter().any(|child| subtree_matches(child, query))
}

fn toggle_subtree(node: &ExplorerNode, expanded: &mut HashSet<String>, value: bool) {
    fn walk(node: &ExplorerNode, expanded: &mut HashSet<String>, value: bool) {
        if !node.children.is_empty() {
            if value {
                expanded.insert(node.id.clone());
            } else {
                expanded.remove(&node.id);
            }
        }
        for child in &node.children {
            walk(child, expanded, value);
        }
    }
    walk(node, expanded, value);
}

fn file_icon_for_row(node: &ExplorerNode, expanded: bool) -> Icon {
    if node.kind == NodeKind::Folder && node.icon == Icon::Folder {
        if expanded {
            Icon::FolderOpen
        } else {
            Icon::Folder
        }
    } else {
        node.icon
    }
}

fn unique_vulnerable_packages(vulnerable: &[VulnerablePackage]) -> usize {
    let mut ids: HashSet<String> = HashSet::new();
    for package in vulnerable {
        ids.insert(package.id.to_lowercase());
    }
    ids.len().max(1)
}

fn key(path: &Path) -> String {
    let text = path.to_string_lossy();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text.to_string()
    }
}

fn eq_path(a: &Path, b: &Path) -> bool {
    key(a) == key(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ellipsize_adds_ellipsis_when_text_does_not_fit() {
        // Cada carácter mide 10 px.
        let width = |s: &str| s.chars().count() as f32 * 10.0;
        assert_eq!(ellipsize_with("Chat", 100.0, &width), "Chat");
        let cut = ellipsize_with("Explorador de soluciones", 120.0, &width);
        assert!(cut.ends_with('…'));
        assert!(width(&cut) <= 120.0);
        // No debe cortar a mitad de palabra si hay un espacio antes del límite.
        assert_eq!(cut, "Explorador…");
        assert_eq!(ellipsize_with("Explorador de soluciones", 0.0, &width), String::new());
        assert_eq!(ellipsize_with("Explorador", 5.0, &width), "…");
    }

    #[test]
    fn node_dir_returns_folder_or_parent() {
        // Un archivo (.sln, .csproj) usa su carpeta contenedora.
        let file = Path::new("C:/sol/Foo.sln");
        assert_eq!(node_dir(file), Path::new("C:/sol"));
        // Una carpeta se mantiene igual (la prueba no toca el disco: una
        // ruta inexistente se trata como archivo y devuelve su padre).
        let missing = Path::new("C:/sol/NoExiste");
        assert_eq!(node_dir(missing), Path::new("C:/sol"));
    }
}
