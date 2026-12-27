//! Panel anclado de referencias («Ver referencias» de Visual Studio).
//!
//! Se dibuja con `egui::Area` encima del editor, debajo de la declaración del
//! símbolo. El estado vive en `ReferencesState` y la app lo rellena cuando
//! llega la respuesta de `textDocument/references`.

use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui::{
    self, Align, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, TextFormat, Vec2,
};
use vcs_csharp::{DefinitionLocation, ReferenceGroup, ReferenceItem};

use crate::icons::{self, Icon};
use crate::theme;

const MAX_PANEL_HEIGHT: f32 = 380.0;
const MAX_PANEL_WIDTH: f32 = 640.0;

pub struct ReferencesState {
    #[allow(dead_code)]
    pub declaration_path: PathBuf,
    #[allow(dead_code)]
    pub declaration_line: usize,
    pub declaration_text: String,
    pub symbol: Option<String>,
    pub total: usize,
    pub groups: Vec<ReferenceGroup>,
    /// Rutas (path_key) de los grupos plegados.
    pub collapsed: HashSet<String>,
    pub truncated: bool,
    /// Posición en pantalla donde se ancla el borde superior del panel.
    pub anchor: Pos2,
    pub editor_rect: Option<Rect>,
    /// Cursor del documento cuando se abrió el panel (para cerrar al moverlo).
    pub cursor_at_open: usize,
    /// Clave del documento activo cuando se abrió el panel.
    pub doc_key: String,
}

pub enum ReferencesAction {
    GoTo(DefinitionLocation),
}

pub struct ReferencesOutcome {
    pub action: Option<ReferencesAction>,
    pub close: bool,
}

fn utf16_col_to_char(line: &str, utf16_col: usize) -> usize {
    let mut units = 0usize;
    for (idx, ch) in line.chars().enumerate() {
        if units >= utf16_col {
            return idx;
        }
        units += ch.len_utf16();
    }
    line.chars().count()
}

fn icon_button(ui: &mut egui::Ui, icon: Icon, tint: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
    }
    let color = if response.hovered() {
        theme::current().text_bright
    } else {
        tint
    };
    icons::paint(ui.painter(), rect.shrink(3.0), icon, color);
    response.clicked()
}

fn reference_location(group: &ReferenceGroup, item: &ReferenceItem) -> DefinitionLocation {
    DefinitionLocation {
        path: group.path.clone(),
        line: item.line,
        col: item.col,
        end_line: item.end_line,
        end_col: item.end_col,
    }
}

/// Dibuja la fila de una referencia y devuelve `true` si se pulsó.
fn reference_row(ui: &mut egui::Ui, item: &ReferenceItem, width: f32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
    }
    let font = FontId::monospace(12.0);
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;

    let prefix = format!("{}: ", item.line + 1);
    job.append(
        &prefix,
        0.0,
        TextFormat {
            font_id: font.clone(),
            color: theme::current().text_faint,
            ..Default::default()
        },
    );

    let line = &item.line_text;
    let chars: Vec<char> = line.chars().collect();
    let start = utf16_col_to_char(line, item.col).min(chars.len());
    let end = if item.end_line == item.line {
        utf16_col_to_char(line, item.end_col).max(start).min(chars.len())
    } else {
        chars.len()
    };
    let append = |job: &mut egui::text::LayoutJob, text: &str, color: Color32, bg: Color32| {
        if text.is_empty() {
            return;
        }
        job.append(
            text,
            0.0,
            TextFormat {
                font_id: font.clone(),
                color,
                background: bg,
                ..Default::default()
            },
        );
    };
    let normal_bg = Color32::TRANSPARENT;
    let before: String = chars[..start].iter().collect();
    let matched: String = chars[start..end].iter().collect();
    let after: String = chars[end..].iter().collect();
    append(&mut job, &before, theme::current().text, normal_bg);
    append(&mut job, &matched, theme::current().text_bright, theme::current().reference_match_bg);
    append(&mut job, &after, theme::current().text, normal_bg);

    let galley = ui.fonts(|f| f.layout_job(job));
    let clip = rect.intersect(ui.clip_rect());
    ui.painter()
        .with_clip_rect(clip)
        .galley(Pos2::new(rect.min.x + 4.0, rect.min.y + 1.0), galley, theme::current().text);
    response.clicked()
}

/// Muestra el panel. Devuelve la acción elegida y si debe cerrarse.
pub fn show(ctx: &egui::Context, state: &mut ReferencesState) -> ReferencesOutcome {
    let mut outcome = ReferencesOutcome {
        action: None,
        close: false,
    };

    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        outcome.close = true;
    }

    let max_w = state
        .editor_rect
        .map(|r| (r.width() - 24.0).clamp(320.0, MAX_PANEL_WIDTH))
        .unwrap_or(MAX_PANEL_WIDTH);
    let pos = match state.editor_rect {
        Some(rect) if state.anchor.x + max_w > rect.max.x - 8.0 => {
            Pos2::new((rect.max.x - max_w - 8.0).max(rect.min.x + 8.0), state.anchor.y)
        }
        _ => state.anchor,
    };

    let open_groups = state
        .groups
        .iter()
        .filter(|g| !state.collapsed.contains(&crate::solution::path_key(std::path::Path::new(&g.path))))
        .count();
    let all_collapsed = open_groups == 0;

    let area = egui::Area::new(egui::Id::new("vcs_references_panel"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::current().panel_bg)
                .stroke(Stroke::new(1.0_f32, theme::current().border))
                .corner_radius(6)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(max_w);
                    let mut close_clicked = false;
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("{} referencias", state.total))
                                .font(theme::semibold(13.0))
                                .color(theme::current().text_link),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, Icon::Close, theme::current().text_dim) {
                                close_clicked = true;
                            }
                            if let Some(symbol) = &state.symbol {
                                ui.label(
                                    RichText::new(symbol)
                                        .monospace()
                                        .size(11.0)
                                        .color(theme::current().text_dim),
                                );
                            }
                        });
                    });
                    if close_clicked {
                        outcome.close = true;
                    }

                    if !state.declaration_text.is_empty() {
                        ui.label(
                            RichText::new(state.declaration_text.trim_start())
                                .monospace()
                                .size(12.0)
                                .color(theme::current().text_bright),
                        );
                    }
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .id_salt("vcs_references_scroll")
                        .max_height(MAX_PANEL_HEIGHT)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let row_width = ui.available_width().max(200.0);
                            for group in state.groups.iter() {
                                let key = crate::solution::path_key(std::path::Path::new(&group.path));
                                let collapsed = state.collapsed.contains(&key);
                                let relative = if group.relative_path.is_empty() {
                                    group.path.clone()
                                } else {
                                    group.relative_path.clone()
                                };
                                ui.horizontal(|ui| {
                                    let arrow = if collapsed {
                                        Icon::ChevronRight
                                    } else {
                                        Icon::ChevronDown
                                    };
                                    if icon_button(ui, arrow, theme::current().text_dim) {
                                        if collapsed {
                                            state.collapsed.remove(&key);
                                        } else {
                                            state.collapsed.insert(key.clone());
                                        }
                                    }
                                    let label = format!("{} ({})", relative, group.references.len());
                                    let text = RichText::new(label)
                                        .size(12.0)
                                        .color(theme::current().text);
                                    if ui
                                        .add(egui::Label::new(text).sense(Sense::click()))
                                        .clicked()
                                    {
                                        if collapsed {
                                            state.collapsed.remove(&key);
                                        } else {
                                            state.collapsed.insert(key.clone());
                                        }
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if icon_button(ui, Icon::OpenFile, theme::current().text_link) {
                                            if let Some(first) = group.references.first() {
                                                outcome.action =
                                                    Some(ReferencesAction::GoTo(reference_location(
                                                        group, first,
                                                    )));
                                                outcome.close = true;
                                            }
                                        }
                                    });
                                });
                                let panel_collapsed = state.collapsed.contains(&key);
                                if !panel_collapsed {
                                    for item in &group.references {
                                        if reference_row(ui, item, row_width) {
                                            outcome.action = Some(ReferencesAction::GoTo(
                                                reference_location(group, item),
                                            ));
                                            outcome.close = true;
                                        }
                                    }
                                }
                            }
                        });

                    if state.truncated {
                        ui.label(
                            RichText::new("Se muestran las primeras 500 referencias")
                                .size(11.0)
                                .color(theme::current().text_dim),
                        );
                    }
                    if state.groups.len() > 1 {
                        let text = if all_collapsed {
                            "Expandir todo"
                        } else {
                            "Contraer todo"
                        };
                        if ui
                            .add(
                                egui::Label::new(
                                    RichText::new(text).size(11.5).color(theme::current().text_link),
                                )
                                .sense(Sense::click()),
                            )
                            .clicked()
                        {
                            if all_collapsed {
                                state.collapsed.clear();
                            } else {
                                state.collapsed = state
                                    .groups
                                    .iter()
                                    .map(|g| {
                                        crate::solution::path_key(std::path::Path::new(&g.path))
                                    })
                                    .collect();
                            }
                        }
                    }
                });
        });

    if !outcome.close {
        let popup_rect = area.response.rect;
        let clicked_outside = ctx.input(|i| {
            i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .map(|p| !popup_rect.contains(p))
                    .unwrap_or(false)
        });
        if clicked_outside {
            outcome.close = true;
        }
    }

    outcome
}
