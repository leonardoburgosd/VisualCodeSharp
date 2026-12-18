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

pub const EDITOR_BG: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
pub const GUTTER_BG: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
pub const GUTTER_TEXT: Color32 = Color32::from_rgb(0x85, 0x85, 0x85);
pub const GUTTER_TEXT_ACTIVE: Color32 = Color32::from_rgb(0xC6, 0xC6, 0xC6);
pub const CARET: Color32 = Color32::from_rgb(0xAE, 0xAF, 0xAD);
pub const SELECTION_BG: Color32 = Color32::from_rgba_premultiplied(0x26, 0x4A, 0x6E, 0xB0);
pub const DIAG_ERROR: Color32 = Color32::from_rgb(0xF1, 0x4E, 0x4E);
pub const DIAG_WARNING: Color32 = Color32::from_rgb(0xE5, 0xB7, 0x3B);
pub const DIAG_INFO: Color32 = Color32::from_rgb(0x4F, 0xC1, 0xFF);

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
) -> EditorOutput {
    let font_id = FontId::monospace(FONT_SIZE);
    let row_h = ui.fonts(|f| f.row_height(&font_id)) + 3.0;
    let char_w = ui.fonts(|f| f.glyph_width(&font_id, 'M')).max(6.0);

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
            let response = ui.interact(rect, id, Sense::click_and_drag());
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
            let mut keyboard_moved = false;
            let mut request_completion: Option<CompletionRequest> = None;
            let mut completion_action: Option<CompletionAction> = None;

            if response.has_focus() {
                let events = ui.input(|i| i.events.clone());
                let mut stop_keys = false;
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
                        }
                        Event::Copy => {
                            if let Some(selected) = doc.selected_text() {
                                ui.ctx().copy_text(selected);
                            }
                        }
                        Event::Cut => {
                            if let Some((start, end)) = doc.selection() {
                                if let Some(selected) = doc.selected_text() {
                                    ui.ctx().copy_text(selected);
                                    doc.replace_range(start, end, "");
                                    text_changed = true;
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

                            if modifiers.command {
                                match key {
                                    egui::Key::Z => {
                                        if modifiers.shift {
                                            doc.redo();
                                        } else {
                                            doc.undo();
                                        }
                                        keyboard_moved = true;
                                        continue;
                                    }
                                    egui::Key::Y => {
                                        doc.redo();
                                        keyboard_moved = true;
                                        continue;
                                    }
                                    egui::Key::A => {
                                        doc.select_all();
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
                                    doc.insert_newline(doc.line_ending());
                                    text_changed = true;
                                    keyboard_moved = true;
                                }
                                egui::Key::Tab => {
                                    if !modifiers.command && !modifiers.ctrl && !modifiers.alt {
                                        let (_, col) = doc.char_to_line_col(doc.cursor);
                                        let spaces = TAB_WIDTH - (col % TAB_WIDTH);
                                        doc.insert_text(&" ".repeat(spaces));
                                        text_changed = true;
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

            // Text + line numbers.
            for row in first_row..last_row {
                let y = text_y + row as f32 * row_h;
                let line_text = doc.line_text(row);
                let chars: Vec<char> = line_text.chars().collect();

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

            // Caret.
            let cursor_pos = Pos2::new(
                text_x + cursor_col as f32 * char_w,
                text_y + cursor_line as f32 * row_h,
            );
            if response.has_focus() {
                painter.rect_filled(
                    Rect::from_min_size(cursor_pos, Vec2::new(2.0, row_h)),
                    0.0,
                    CARET,
                );
            } else {
                painter.rect_stroke(
                    Rect::from_min_size(cursor_pos, Vec2::new(1.5, row_h)),
                    0.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(0x60, 0x60, 0x60)),
                    egui::StrokeKind::Inside,
                );
            }

            // Keep the caret visible while typing with the keyboard.
            if keyboard_moved && response.has_focus() {
                let caret_content_x = gutter_w + TEXT_PAD_LEFT + cursor_col as f32 * char_w;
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
