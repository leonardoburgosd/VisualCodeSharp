//! Core document model for VisualCodeSharp.
//!
//! A document is a `ropey::Rope` plus a cursor/selection and an undo stack.
//! All offsets exposed by this crate are *char* (Unicode scalar) indices into
//! the whole document. Conversions to line/column (including Roslyn's UTF-16
//! columns) live here as well so the UI never has to deal with encodings.

use std::path::{Path, PathBuf};

use ropey::Rope;

const MAX_UNDO: usize = 500;

#[derive(Clone)]
struct Snapshot {
    rope: Rope,
    cursor: usize,
    anchor: Option<usize>,
}

/// An editable text document.
pub struct Document {
    pub path: PathBuf,
    rope: Rope,
    /// Cursor as a char offset in `0..=len_chars`.
    pub cursor: usize,
    /// Selection anchor as a char offset. `None` means no selection.
    pub anchor: Option<usize>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    coalesce_typing: bool,
    /// Bumped every time the text changes. Used by caches (highlighting, LSP sync).
    pub revision: u64,
    pub dirty: bool,
}

impl Document {
    pub fn from_text(path: impl Into<PathBuf>, text: &str) -> Self {
        Self {
            path: path.into(),
            rope: Rope::from_str(text),
            cursor: 0,
            anchor: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            coalesce_typing: false,
            revision: 0,
            dirty: false,
        }
    }

    pub fn open(path: impl AsRef<Path>) -> std::io::Result<Self> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)?;
        Ok(Self::from_text(path, &text))
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        std::fs::write(&self.path, self.rope.to_string())?;
        self.dirty = false;
        Ok(())
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    /// Content of a line without its trailing `\r`/`\n`.
    pub fn line_text(&self, line: usize) -> String {
        let (start, end) = self.line_char_range(line);
        self.rope.slice(start..end).to_string()
    }

    /// Char range of a line excluding its line ending.
    pub fn line_char_range(&self, line: usize) -> (usize, usize) {
        if self.rope.len_lines() == 0 {
            return (0, 0);
        }
        let line = line.min(self.rope.len_lines() - 1);
        let start = self.rope.line_to_char(line);
        let slice = self.rope.line(line);
        let mut len = slice.len_chars();
        if len > 0 && slice.char(len - 1) == '\n' {
            len -= 1;
            if len > 0 && slice.char(len - 1) == '\r' {
                len -= 1;
            }
        }
        (start, start + len)
    }

    pub fn char_to_line_col(&self, char_idx: usize) -> (usize, usize) {
        let idx = char_idx.min(self.rope.len_chars());
        let line = self.rope.char_to_line(idx);
        let start = self.rope.line_to_char(line);
        (line, idx - start)
    }

    pub fn line_col_to_char(&self, line: usize, col: usize) -> usize {
        let line = line.min(self.rope.len_lines().saturating_sub(1));
        let (start, end) = self.line_char_range(line);
        (start + col).min(end)
    }

    /// Converts a 0-based line and UTF-16 column (Roslyn style) into a char index.
    pub fn roslyn_pos_to_char(&self, line: usize, utf16_col: usize) -> usize {
        let line = line.min(self.rope.len_lines().saturating_sub(1));
        let (start, end) = self.line_char_range(line);
        let mut acc = 0usize;
        let mut idx = start;
        while idx < end && acc < utf16_col {
            let ch = self.rope.char(idx);
            acc += ch.len_utf16();
            idx += 1;
        }
        idx
    }

    /// Converts a char index into a 0-based line and UTF-16 column.
    pub fn char_to_roslyn_pos(&self, char_idx: usize) -> (usize, usize) {
        let (line, col) = self.char_to_line_col(char_idx);
        let start = self.rope.line_to_char(line);
        let mut utf16 = 0usize;
        for i in start..start + col {
            utf16 += self.rope.char(i).len_utf16();
        }
        (line, utf16)
    }

    // ------------------------------------------------------------------ selection

    /// Sorted selection range `(start, end)` if there is a non-empty selection.
    pub fn selection(&self) -> Option<(usize, usize)> {
        let anchor = self.anchor?;
        if anchor == self.cursor {
            None
        } else if anchor < self.cursor {
            Some((anchor, self.cursor))
        } else {
            Some((self.cursor, anchor))
        }
    }

    pub fn has_selection(&self) -> bool {
        self.selection().is_some()
    }

    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.selection()?;
        Some(self.rope.slice(start..end).to_string())
    }

    /// Places the cursor, optionally extending the selection (Shift+click/arrows).
    pub fn set_cursor(&mut self, idx: usize, extend_selection: bool) {
        let idx = idx.min(self.rope.len_chars());
        if extend_selection {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
            self.cursor = idx;
        } else {
            self.anchor = None;
            self.cursor = idx;
        }
        self.coalesce_typing = false;
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.rope.len_chars();
        self.coalesce_typing = false;
    }

    // ------------------------------------------------------------------ edits

    fn snapshot(&mut self, coalesce: bool) {
        if coalesce && self.coalesce_typing && !self.undo_stack.is_empty() {
            self.redo_stack.clear();
            return;
        }
        let snap = Snapshot {
            rope: self.rope.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
        };
        self.undo_stack.push(snap);
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.coalesce_typing = coalesce;
    }

    fn finish_edit(&mut self) {
        self.anchor = None;
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
    }

    fn delete_selection_inner(&mut self) -> bool {
        if let Some((start, end)) = self.selection() {
            self.rope.remove(start..end);
            self.cursor = start;
            self.anchor = None;
            true
        } else {
            false
        }
    }

    /// Inserts text at the cursor, replacing the selection. Used for typing and paste.
    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        // Pasting is a separate undo step; single typed characters coalesce.
        let coalesce = !text.chars().any(|c| c == '\n' || c == '\r') && text.chars().count() == 1;
        self.snapshot(coalesce);
        self.delete_selection_inner();
        let at = self.cursor.min(self.rope.len_chars());
        self.rope.insert(at, text);
        self.cursor = at + text.chars().count();
        self.finish_edit();
    }

    /// Explicit newline insertion (breaks the typing coalescing group).
    pub fn insert_newline(&mut self, line_ending: &str) {
        self.snapshot(false);
        self.delete_selection_inner();
        let at = self.cursor.min(self.rope.len_chars());
        self.rope.insert(at, line_ending);
        self.cursor = at + line_ending.chars().count();
        self.finish_edit();
    }

    /// Replaces an arbitrary char range, placing the cursor at the end of `text`.
    pub fn replace_range(&mut self, start: usize, end: usize, text: &str) {
        let start = start.min(self.rope.len_chars());
        let end = end.min(self.rope.len_chars()).max(start);
        self.snapshot(false);
        self.rope.remove(start..end);
        if !text.is_empty() {
            self.rope.insert(start, text);
        }
        self.cursor = start + text.chars().count();
        self.anchor = None;
        self.finish_edit();
    }

    pub fn backspace(&mut self) {
        self.snapshot(false);
        if self.delete_selection_inner() {
            self.finish_edit();
            return;
        }
        if self.cursor > 0 {
            let at = self.cursor;
            self.rope.remove(at - 1..at);
            self.cursor = at - 1;
            self.finish_edit();
        }
    }

    pub fn delete_forward(&mut self) {
        self.snapshot(false);
        if self.delete_selection_inner() {
            self.finish_edit();
            return;
        }
        if self.cursor < self.rope.len_chars() {
            let at = self.cursor;
            self.rope.remove(at..at + 1);
            self.finish_edit();
        }
    }

    pub fn undo(&mut self) -> bool {
        if let Some(snap) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot {
                rope: self.rope.clone(),
                cursor: self.cursor,
                anchor: self.anchor,
            });
            self.rope = snap.rope;
            self.cursor = snap.cursor;
            self.anchor = snap.anchor;
            self.coalesce_typing = false;
            self.post_history_restore();
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self) -> bool {
        if let Some(snap) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot {
                rope: self.rope.clone(),
                cursor: self.cursor,
                anchor: self.anchor,
            });
            self.rope = snap.rope;
            self.cursor = snap.cursor;
            self.anchor = snap.anchor;
            self.coalesce_typing = false;
            self.post_history_restore();
            true
        } else {
            false
        }
    }

    fn post_history_restore(&mut self) {
        self.dirty = true;
        self.revision = self.revision.wrapping_add(1);
    }

    // ------------------------------------------------------------------ navigation

    fn line_home(&self, line: usize) -> usize {
        let (start, end) = self.line_char_range(line);
        let mut idx = start;
        while idx < end && matches!(self.rope.char(idx), ' ' | '\t') {
            idx += 1;
        }
        idx
    }

    pub fn move_left(&mut self, extend: bool, by_word: bool) {
        if !extend {
            if let Some((start, _)) = self.selection() {
                self.set_cursor(start, false);
                return;
            }
        }
        let mut idx = self.cursor;
        if by_word {
            while idx > 0 && !is_word_char(self.rope.char(idx - 1)) {
                idx -= 1;
            }
            while idx > 0 && is_word_char(self.rope.char(idx - 1)) {
                idx -= 1;
            }
        } else {
            idx = idx.saturating_sub(1);
        }
        self.set_cursor(idx, extend);
    }

    pub fn move_right(&mut self, extend: bool, by_word: bool) {
        if !extend {
            if let Some((_, end)) = self.selection() {
                self.set_cursor(end, false);
                return;
            }
        }
        let len = self.rope.len_chars();
        let mut idx = self.cursor.min(len);
        if by_word {
            while idx < len && !is_word_char(self.rope.char(idx)) {
                idx += 1;
            }
            while idx < len && is_word_char(self.rope.char(idx)) {
                idx += 1;
            }
        } else {
            idx = (idx + 1).min(len);
        }
        self.set_cursor(idx, extend);
    }

    pub fn move_vertical(&mut self, delta: isize, extend: bool) {
        let (line, col) = self.char_to_line_col(self.cursor);
        let target = (line as isize + delta).clamp(0, self.rope.len_lines().saturating_sub(1) as isize) as usize;
        let idx = self.line_col_to_char(target, col);
        self.set_cursor(idx, extend);
    }

    pub fn move_home(&mut self, extend: bool) {
        let (line, col) = self.char_to_line_col(self.cursor);
        let (start, _) = self.line_char_range(line);
        let first_non_ws = self.line_home(line);
        let idx = if col == first_non_ws { start } else { first_non_ws };
        self.set_cursor(idx, extend);
    }

    pub fn move_end(&mut self, extend: bool) {
        let (line, _) = self.char_to_line_col(self.cursor);
        let (_, end) = self.line_char_range(line);
        self.set_cursor(end, extend);
    }

    pub fn move_document_start(&mut self, extend: bool) {
        self.set_cursor(0, extend);
    }

    pub fn move_document_end(&mut self, extend: bool) {
        let len = self.rope.len_chars();
        self.set_cursor(len, extend);
    }

    /// Identifier/word characters immediately before `at` (what completion replaces).
    pub fn word_before(&self, at: usize) -> (usize, String) {
        let at = at.min(self.rope.len_chars());
        let mut start = at;
        while start > 0 && is_word_char(self.rope.char(start - 1)) {
            start -= 1;
        }
        (start, self.rope.slice(start..at).to_string())
    }

    /// Current line ending style detected from the document (defaults to `\n`).
    pub fn line_ending(&self) -> &'static str {
        let s = self.rope.slice(0..self.rope.len_chars().min(4096));
        let sample: String = s.chars().take(4096).collect();
        if sample.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        }
    }
}

pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editing_and_undo() {
        let mut doc = Document::from_text("a.cs", "hola\nmundo");
        doc.set_cursor(4, false);
        doc.insert_text("!");
        assert_eq!(doc.text(), "hola!\nmundo");
        assert_eq!(doc.cursor, 5);
        doc.insert_text("?");
        assert_eq!(doc.text(), "hola!?\nmundo");
        // Both typed chars form one undo group.
        assert!(doc.undo());
        assert_eq!(doc.text(), "hola\nmundo");
        assert!(doc.redo());
        assert_eq!(doc.text(), "hola!?\nmundo");
    }

    #[test]
    fn line_helpers_and_roslyn_positions() {
        let doc = Document::from_text("a.cs", "abc\r\ndef\n");
        assert_eq!(doc.line_count(), 3);
        assert_eq!(doc.line_text(0), "abc");
        assert_eq!(doc.line_text(1), "def");
        assert_eq!(doc.line_char_range(0), (0, 3));
        assert_eq!(doc.line_col_to_char(1, 2), 7);
        assert_eq!(doc.char_to_line_col(7), (1, 2));
    }

    #[test]
    fn utf16_positions() {
        // '😀' is 2 UTF-16 code units and 1 char.
        let doc = Document::from_text("a.cs", "a😀b");
        assert_eq!(doc.roslyn_pos_to_char(0, 1), 1);
        assert_eq!(doc.roslyn_pos_to_char(0, 3), 2);
        assert_eq!(doc.char_to_roslyn_pos(2), (0, 3));
    }

    #[test]
    fn selection_replacement_and_word_before() {
        let mut doc = Document::from_text("a.cs", "Console.Wri");
        doc.anchor = Some(8);
        doc.cursor = 11;
        assert_eq!(doc.selected_text().as_deref(), Some("Wri"));
        assert_eq!(doc.word_before(11), (8, "Wri".to_string()));
        doc.insert_text("WriteLine");
        assert_eq!(doc.text(), "Console.WriteLine");
        assert_eq!(doc.cursor, 17);
    }

    #[test]
    fn vertical_movement_clamps_column() {
        let mut doc = Document::from_text("a.cs", "abcdef\nxy\nabcdef");
        doc.set_cursor(5, false);
        doc.move_vertical(1, false);
        assert_eq!(doc.cursor, 9); // end of "xy"
        doc.move_vertical(1, false);
        assert_eq!(doc.cursor, 12); // keeps the clamped column (2) on the next line
    }

    #[test]
    fn backspace_and_delete() {
        let mut doc = Document::from_text("a.cs", "abc");
        doc.set_cursor(2, false);
        doc.backspace();
        assert_eq!(doc.text(), "ac");
        doc.delete_forward();
        assert_eq!(doc.text(), "a");
    }
}
