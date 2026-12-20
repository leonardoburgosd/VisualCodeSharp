//! Custom code editor widget rendered with egui primitives.
//!
//! It owns cursor/selection interaction, keyboard input, syntax coloured text
//! (from tree-sitter runs), selection, diagnostics squiggles and the caret.
//! Editing semantics (undo, selection, navigation) live in `vcs-core`.

use eframe::egui::{
    self, Align2, Color32, Event, FontId, Pos2, Rect, Sense, Stroke, TextFormat, Vec2,
};
use vcs_core::Document;
use vcs_csharp::Diagnostic;

use crate::highlight::{HighlightState, COL_TEXT};
use crate::theme;

pub const EDITOR_BG: Color32 = theme::EDITOR_BG;
pub const GUTTER_BG: Color32 = theme::EDITOR_BG;
pub const GUTTER_TEXT: Color32 = theme::EDITOR_GUTTER_TEXT;
pub const GUTTER_TEXT_ACTIVE: Color32 = theme::EDITOR_GUTTER_TEXT_ACTIVE;
pub const CARET: Color32 = theme::EDITOR_CARET;
pub const SELECTION_BG: Color32 = theme::EDITOR_SELECTION;
pub const DIAG_ERROR: Color32 = theme::ERROR;
pub const DIAG_WARNING: Color32 = theme::WARNING;
pub const DIAG_INFO: Color32 = theme::INFO;

pub const FONT_SIZE: f32 = 15.0;
const TAB_WIDTH: usize = 4;
const PAD_Y: f32 = 8.0;
const TEXT_PAD_LEFT: f32 = 6.0;
const GUTTER_EXTRA: f32 = 26.0;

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
    popup_active: bool,
    scroll_to_cursor: bool,
) -> EditorOutput {
    let font_id = FontId::monospace(FONT_SIZE);
    let row_h = ui.fonts(|f| f.row_height(&font_id)) + 3.0;
    // Ancho real de avance de la fuente monoespaciada (medido con 10 «M»),
    // para que las columnas, la selección y el caret coincidan exactamente
    // con el texto dibujado.
    let char_w = ui
        .fonts(|f| {
            f.layout_no_wrap("MMMMMMMMMM".to_string(), font_id.clone(), theme::TEXT)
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
    let content_h = total_lines as f32 * row_h + PAD_Y * 2.0;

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
            let shift = ui.input(|i| i.modifiers.shift);
            if response.double_clicked() {
                response.request_focus();
                if let Some(pos) = response.interact_pointer_pos() {
                    let idx = hit_test(doc, total_lines, pos, text_x, text_y, row_h, char_w);
                    select_word_at(doc, idx);
                }
            } else if response.drag_started() {
                response.request_focus();
                if let Some(pos) = response.interact_pointer_pos() {
                    let idx = hit_test(doc, total_lines, pos, text_x, text_y, row_h, char_w);
                    doc.set_cursor(idx, false);
                    doc.anchor = Some(idx);
                }
            } else if response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    if doc.anchor.is_none() {
                        doc.anchor = Some(doc.cursor);
                    }
                    let idx = hit_test(doc, total_lines, pos, text_x, text_y, row_h, char_w);
                    doc.cursor = idx;
                }
            } else if response.clicked() {
                response.request_focus();
                if let Some(pos) = response.interact_pointer_pos() {
                    let idx = hit_test(doc, total_lines, pos, text_x, text_y, row_h, char_w);
                    doc.set_cursor(idx, shift);
                }
            }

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
            painter.rect_filled(Rect::from_min_size(rect.min, size), 0.0, EDITOR_BG);
            painter.rect_filled(
                Rect::from_min_size(rect.min, Vec2::new(gutter_w, size.y)),
                0.0,
                GUTTER_BG,
            );

            let first_row = ((viewport.min.y - PAD_Y) / row_h).floor().max(0.0) as usize;
            let last_row = ((((viewport.max.y - PAD_Y) / row_h).ceil().max(0.0) as usize) + 1)
                .min(total_lines);

            let (cursor_line, cursor_col) = doc.char_to_line_col(doc.cursor);

            // Current line highlight (Visual Studio style).
            if doc.selection().is_none() && cursor_line >= first_row && cursor_line < last_row {
                let y = text_y + cursor_line as f32 * row_h;
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(rect.min.x, y),
                        Pos2::new(rect.max.x, y + row_h),
                    ),
                    0.0,
                    theme::EDITOR_CURRENT_LINE,
                );
            }

            // Selection background.
            if let Some((sel_start, sel_end)) = doc.selection() {
                for row in first_row..last_row {
                    let (line_start, line_end) = doc.line_char_range(row);
                    let start = sel_start.max(line_start);
                    let end = sel_end.min(line_end);
                    if end > start {
                        let x0 = text_x + (start - line_start) as f32 * char_w;
                        let x1 = text_x + (end - line_start) as f32 * char_w;
                        let y = text_y + row as f32 * row_h;
                        painter.rect_filled(
                            Rect::from_min_max(
                                Pos2::new(x0, y),
                                Pos2::new(x1.max(x0 + 1.0), y + row_h),
                            ),
                            0.0,
                            SELECTION_BG,
                        );
                    }
                }
            }

            // Indent guides: guías alineadas a las columnas de sangría (como
            // VS Code). Una línea muestra guías en las columnas 0, 4, 8…
            // anteriores a su sangría, nunca encima de su propio texto; las
            // líneas en blanco heredan la sangría del bloque.
            let guide_color = Color32::from_rgba_unmultiplied(0x88, 0x88, 0x88, 0x66);
            let mut raw_leads: Vec<(usize, bool)> = Vec::with_capacity(last_row - first_row);
            for row in first_row..last_row {
                let text = doc.line_text(row);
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
            for (offset, row) in (first_row..last_row).enumerate() {
                let y = text_y + row as f32 * row_h;
                let line_text = doc.line_text(row);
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
                    let runs = highlight.lines.get(row);
                    if let Some(runs) = runs {
                        let mut col = 0usize;
                        for run in runs {
                            let start = run.start.min(chars.len());
                            let end = run.end.min(chars.len());
                            if end <= col {
                                continue;
                            }
                            if start > col {
                                push_section(&mut job, &chars, col, start, COL_TEXT, &font_id);
                            }
                            let s = start.max(col);
                            if end > s {
                                push_section(&mut job, &chars, s, end, run.color, &font_id);
                                col = end;
                            }
                        }
                        if col < chars.len() {
                            push_section(&mut job, &chars, col, chars.len(), COL_TEXT, &font_id);
                        }
                    } else {
                        push_section(&mut job, &chars, 0, chars.len(), COL_TEXT, &font_id);
                    }
                    let galley = ui.fonts(|f| f.layout_job(job));
                    painter.galley(Pos2::new(text_x, y), galley, COL_TEXT);
                }

                // Line number (right aligned inside the gutter).
                let number = format!("{}", row + 1);
                let number_w = number.chars().count() as f32 * char_w;
                let number_color = if row == cursor_line {
                    GUTTER_TEXT_ACTIVE
                } else {
                    GUTTER_TEXT
                };
                painter.text(
                    Pos2::new(rect.min.x + gutter_w - 8.0 - number_w, y),
                    Align2::LEFT_TOP,
                    number,
                    font_id.clone(),
                    number_color,
                );
            }

            // Diagnostics squiggles.
            for diag in diagnostics {
                if diag.severity == "hidden" {
                    continue;
                }
                let color = match diag.severity.as_str() {
                    "error" => DIAG_ERROR,
                    "warning" => DIAG_WARNING,
                    _ => DIAG_INFO,
                };
                let start_row = diag.line;
                let end_row = diag.end_line.max(start_row);
                for row in start_row..=end_row {
                    if row < first_row || row >= last_row || row >= total_lines {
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
                    let y = text_y + row as f32 * row_h + row_h - 2.0;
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
            let caret_top = text_y + cursor_line as f32 * row_h + (row_h - caret_h) * 0.5;
            // Posición exacta del caret: ancho real del prefijo de la línea
            // hasta la columna del cursor, sin hueco respecto al texto.
            let caret_prefix: String = doc
                .line_text(cursor_line)
                .chars()
                .take(cursor_col)
                .collect();
            let caret_x = text_x
                + ui.fonts(|f| {
                    f.layout_no_wrap(caret_prefix, font_id.clone(), CARET)
                        .size()
                        .x
                });
            let cursor_pos = Pos2::new(caret_x, caret_top);
            let blink_seconds = 0.53_f64;
            let time = ui.input(|i| i.time);
            let typing = ui.input(|i| !i.events.is_empty());
            let phase = (time % (blink_seconds * 2.0)) < blink_seconds;
            let caret_visible = typing || phase;
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(60));
            if response.has_focus() {
                if caret_visible {
                    painter.rect_filled(
                        Rect::from_min_size(cursor_pos, Vec2::new(2.0, caret_h)),
                        0.0,
                        CARET,
                    );
                }
            } else {
                painter.rect_stroke(
                    Rect::from_min_size(cursor_pos, Vec2::new(1.5, caret_h)),
                    0.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(0x6A, 0x6A, 0x6A)),
                    egui::StrokeKind::Inside,
                );
            }

            // Keep the caret visible while typing with the keyboard.
            if keyboard_moved && response.has_focus() {
                let caret_content_x = caret_x - rect.min.x;
                let caret_content_y = PAD_Y + cursor_line as f32 * row_h;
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
        });

    out
}

fn hit_test(
    doc: &Document,
    total_lines: usize,
    pos: Pos2,
    text_x: f32,
    text_y: f32,
    row_h: f32,
    char_w: f32,
) -> usize {
    let rel_x = pos.x - text_x;
    let rel_y = pos.y - text_y;
    let row = if rel_y < 0.0 {
        0
    } else {
        ((rel_y / row_h).floor() as usize).min(total_lines.saturating_sub(1))
    };
    let (start, end) = doc.line_char_range(row);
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

fn select_word_at(doc: &mut Document, idx: usize) {
    let len = doc.len_chars();
    let mut idx = idx.min(len);
    if idx == len {
        if idx == 0 {
            return;
        }
        idx -= 1;
    }
    let (start, end) = {
        let rope = doc.rope();
        if !vcs_core::is_word_char(rope.char(idx)) {
            return;
        }
        let mut start = idx;
        while start > 0 && vcs_core::is_word_char(rope.char(start - 1)) {
            start -= 1;
        }
        let mut end = idx + 1;
        while end < len && vcs_core::is_word_char(rope.char(end)) {
            end += 1;
        }
        (start, end)
    };
    doc.set_cursor(end, false);
    doc.anchor = Some(start);
}
