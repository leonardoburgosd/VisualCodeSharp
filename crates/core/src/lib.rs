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

    /// Current line range including its line ending (if any).
    pub fn line_range_with_ending(&self, line: usize) -> (usize, usize) {
        if self.rope.len_lines() == 0 {
            return (0, 0);
        }
        let line = line.min(self.rope.len_lines() - 1);
        let start = self.rope.line_to_char(line);
        (start, start + self.rope.line(line).len_chars())
    }

    /// Line range covered by the current selection (or the cursor line).
    fn block_line_bounds(&self) -> (usize, usize) {
        let (start_pos, end_pos) = self.selection().unwrap_or((self.cursor, self.cursor));
        let (mut start_line, _) = self.char_to_line_col(start_pos);
        let (mut end_line, end_col) = self.char_to_line_col(end_pos);
        if end_pos > start_pos && end_col == 0 && end_line > start_line {
            end_line -= 1;
        }
        if start_line > end_line {
            std::mem::swap(&mut start_line, &mut end_line);
        }
        (start_line, end_line)
    }

    /// Moves the current line (or every selected line) up/down, VS style (Alt+Up/Down).
    pub fn move_lines(&mut self, up: bool) -> bool {
        let (start_line, end_line) = self.block_line_bounds();
        let line_count = self.rope.len_lines();
        if up && start_line == 0 {
            return false;
        }
        if !up && end_line + 1 >= line_count {
            return false;
        }

        let (block_start, _) = self.line_char_range(start_line);
        let (_, block_end) = self.line_char_range(end_line);
        let block_text = self.rope.slice(block_start..block_end).to_string();
        let eol = self.line_ending();
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;

        let delta: isize;
        if up {
            let previous_line = start_line - 1;
            let (previous_start, _) = self.line_char_range(previous_line);
            let previous_text = self.line_text(previous_line);
            let replacement = format!("{block_text}{eol}{previous_text}");
            self.replace_range(previous_start, block_end, &replacement);
            delta = -((previous_text.chars().count() + eol.chars().count()) as isize);
        } else {
            let next_line = end_line + 1;
            let (_, next_end) = self.line_char_range(next_line);
            let next_text = self.line_text(next_line);
            let replacement = format!("{next_text}{eol}{block_text}");
            self.replace_range(block_start, next_end, &replacement);
            delta = (next_text.chars().count() + eol.chars().count()) as isize;
        }

        self.cursor = shifted_position(old_cursor, block_start, delta);
        self.anchor = old_anchor.map(|anchor| shifted_position(anchor, block_start, delta));
        true
    }

    /// Duplicates the current line (or selected lines) below, VS style (Ctrl+D).
    pub fn duplicate_lines(&mut self) -> bool {
        let (start_line, end_line) = self.block_line_bounds();
        let (block_start, _) = self.line_char_range(start_line);
        let (_, block_end) = self.line_char_range(end_line);
        let block_text = self.rope.slice(block_start..block_end).to_string();
        let eol = self.line_ending();
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;
        let insert_at = block_end;
        let replacement = format!("{eol}{block_text}");
        // Insert right after the selected block without replacing it.
        self.replace_range(insert_at, insert_at, &replacement);
        let delta = (block_text.chars().count() + eol.chars().count()) as isize;
        self.cursor = shifted_position(old_cursor, block_start, delta);
        self.anchor = old_anchor.map(|anchor| shifted_position(anchor, block_start, delta));
        true
    }

    /// Deletes the current line including its ending, VS style (Ctrl+Shift+K / Ctrl+L).
    pub fn delete_current_line(&mut self) -> bool {
        let (line, _) = self.char_to_line_col(self.cursor);
        let (line_start, line_end) = self.line_char_range(line);
        let (_, with_ending_end) = self.line_range_with_ending(line);
        let (delete_start, delete_end) = if with_ending_end > line_end {
            (line_start, with_ending_end)
        } else if line_start > 0 {
            // Last line without a trailing newline: also remove the previous ending
            // so we don't leave an empty line behind.
            let mut start = line_start;
            if start > 0 && self.rope.char(start - 1) == '\n' {
                start -= 1;
                if start > 0 && self.rope.char(start - 1) == '\r' {
                    start -= 1;
                }
            }
            (start, line_end)
        } else {
            (line_start, line_end)
        };
        if delete_end <= delete_start {
            return false;
        }
        self.replace_range(delete_start, delete_end, "");
        self.cursor = delete_start.min(self.rope.len_chars());
        self.anchor = None;
        true
    }

    /// Selects the current line (Ctrl+L).
    pub fn select_current_line(&mut self) {
        let (line, _) = self.char_to_line_col(self.cursor);
        let (start, end) = self.line_char_range(line);
        self.anchor = Some(start);
        self.cursor = end;
        self.coalesce_typing = false;
    }

    /// Removes up to four leading spaces (or one tab) from the current line (Shift+Tab).
    pub fn outdent_current_line(&mut self) -> bool {
        let (line, _) = self.char_to_line_col(self.cursor);
        let (start, end) = self.line_char_range(line);
        let text = self.rope.slice(start..end).to_string();
        let remove = if text.starts_with('\t') {
            1
        } else {
            text.chars().take(4).take_while(|c| *c == ' ').count()
        };
        if remove == 0 {
            return false;
        }
        let old_cursor = self.cursor;
        self.replace_range(start, start + remove, "");
        self.cursor = old_cursor.saturating_sub(remove).max(start);
        self.anchor = None;
        true
    }

    /// Indents (Tab) or outdents (Shift+Tab) every line touched by the selection.
    /// The selection is preserved and adjusted, like in Visual Studio.
    pub fn indent_lines(&mut self, outdent: bool) -> bool {
        let (start_line, end_line) = self.block_line_bounds();
        let old_cursor = self.cursor;
        let old_anchor = self.anchor;
        // (start, removed chars, inserted chars)
        let mut edits: Vec<(usize, usize, usize)> = Vec::new();
        for line in start_line..=end_line {
            let (start, end) = self.line_char_range(line);
            let text = self.rope.slice(start..end).to_string();
            if outdent {
                let remove = if text.starts_with('\t') {
                    1
                } else {
                    text.chars().take(4).take_while(|c| *c == ' ').count()
                };
                if remove > 0 {
                    edits.push((start, remove, 0));
                }
            } else if !text.trim().is_empty() {
                edits.push((start, 0, 4));
            }
        }
        if edits.is_empty() {
            return false;
        }

        self.snapshot(false);
        for (start, remove, insert) in edits.iter().rev() {
            self.rope.remove(*start..*start + *remove);
            if *insert > 0 {
                self.rope.insert(*start, "    ");
            }
        }
        self.finish_edit();

        let adjust = |position: usize| -> usize {
            let mut delta: isize = 0;
            for (start, remove, insert) in &edits {
                if position >= start + remove {
                    delta += *insert as isize - *remove as isize;
                } else if position > *start {
                    return ((*start as isize) + delta).max(0) as usize;
                }
            }
            (position as isize + delta).max(0) as usize
        };
        self.cursor = adjust(old_cursor);
        self.anchor = old_anchor.map(adjust);
        true
    }

    /// Toggles `//` line comments on every line touched by the selection.
    pub fn toggle_comment_lines(&mut self) -> bool {
        let (start_line, end_line) = self.block_line_bounds();
        let lines: Vec<usize> = (start_line..=end_line)
            .filter(|line| !self.line_text(*line).trim().is_empty())
            .collect();
        if lines.is_empty() {
            return false;
        }
        let all_commented = lines.iter().all(|line| {
            self.line_text(*line)
                .trim_start()
                .starts_with("//")
        });

        let old_cursor = self.cursor;
        let old_anchor = self.anchor;
        // (start, removed chars, inserted text)
        let mut edits: Vec<(usize, usize, &'static str)> = Vec::new();
        for line in &lines {
            let (start, end) = self.line_char_range(*line);
            let text = self.rope.slice(start..end).to_string();
            if all_commented {
                let trimmed = text.trim_start();
                let indent_chars = text.chars().count() - trimmed.chars().count();
                let remove = if trimmed.starts_with("// ") { 3 } else { 2 };
                edits.push((start + indent_chars, remove, ""));
            } else {
                let indent_chars = text
                    .chars()
                    .take_while(|c| *c == ' ' || *c == '\t')
                    .count();
                edits.push((start + indent_chars, 0, "// "));
            }
        }

        self.snapshot(false);
        for (start, remove, insert) in edits.iter().rev() {
            self.rope.remove(*start..*start + *remove);
            if !insert.is_empty() {
                self.rope.insert(*start, insert);
            }
        }
        self.finish_edit();

        let adjust = |position: usize| -> usize {
            let mut delta: isize = 0;
            for (start, remove, insert) in &edits {
                if position >= start + remove {
                    delta += insert.chars().count() as isize - *remove as isize;
                } else if position > *start {
                    return ((*start as isize) + delta).max(0) as usize;
                }
            }
            (position as isize + delta).max(0) as usize
        };
        self.cursor = adjust(old_cursor);
        self.anchor = old_anchor.map(adjust);
        true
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

    // ------------------------------------------------------------------ search & replace

    /// Finds the first non-empty `query` at or after `from`, wrapping around to the
    /// beginning of the document. Returns the match as a char range `(start, end)`.
    pub fn find(&self, query: &str, from: usize, case_sensitive: bool) -> Option<(usize, usize)> {
        let needle_raw: Vec<char> = query.chars().collect();
        if needle_raw.is_empty() {
            return None;
        }
        let hay_raw: Vec<char> = self.rope.chars().collect();
        let hay = fold_chars(&hay_raw, case_sensitive);
        let needle = fold_chars(&needle_raw, case_sensitive);
        if needle.len() > hay.len() {
            return None;
        }
        let lps = kmp_table(&needle);
        let len = hay.len();
        let max_start = len - needle.len();
        let start = from.min(len);
        let found = find_from(&hay, &needle, &lps, start, max_start).or_else(|| {
            if start > 0 {
                find_from(&hay, &needle, &lps, 0, start - 1)
            } else {
                None
            }
        });
        found.map(|idx| (idx, idx + needle.len()))
    }

    /// Todas las coincidencias no solapadas de `query` en el documento, como
    /// rangos de índices de `char` ordenados de izquierda a derecha.
    pub fn find_all(&self, query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
        let needle_raw: Vec<char> = query.chars().collect();
        if needle_raw.is_empty() {
            return Vec::new();
        }
        let original: Vec<char> = self.rope.chars().collect();
        let hay = fold_chars(&original, case_sensitive);
        let needle = fold_chars(&needle_raw, case_sensitive);
        find_all_non_overlapping(&hay, &needle)
    }

    /// Whether the current selection has exactly the same text as `query`.
    pub fn selection_matches(&self, query: &str, case_sensitive: bool) -> bool {
        let Some((start, end)) = self.selection() else {
            return false;
        };
        let selected: Vec<char> = self.rope.slice(start..end).chars().collect();
        let needle: Vec<char> = query.chars().collect();
        if needle.is_empty() || selected.len() != needle.len() {
            return false;
        }
        selected
            .iter()
            .zip(needle.iter())
            .all(|(a, b)| chars_equal(*a, *b, case_sensitive))
    }

    /// Replaces every non-overlapping occurrence of `query` with `replacement`,
    /// left to right, in a single undo step. Returns the number of replacements.
    pub fn replace_all(&mut self, query: &str, replacement: &str, case_sensitive: bool) -> usize {
        let needle_raw: Vec<char> = query.chars().collect();
        if needle_raw.is_empty() {
            return 0;
        }
        let original: Vec<char> = self.rope.chars().collect();
        let hay = fold_chars(&original, case_sensitive);
        let needle = fold_chars(&needle_raw, case_sensitive);
        let matches = find_all_non_overlapping(&hay, &needle);
        if matches.is_empty() {
            return 0;
        }

        let replacement_chars: Vec<char> = replacement.chars().collect();
        let mut new_text = String::new();
        let mut new_len = 0usize;
        let mut last = 0usize;
        // (old_start, old_end, new_start, new_end)
        let mut segments: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(matches.len());
        for &(start, end) in &matches {
            new_text.extend(&original[last..start]);
            new_len += start - last;
            let new_start = new_len;
            new_text.extend(&replacement_chars);
            new_len += replacement_chars.len();
            segments.push((start, end, new_start, new_len));
            last = end;
        }
        new_text.extend(&original[last..]);
        let new_total = new_len + (original.len() - last);

        let map_position = |position: usize| -> usize {
            let mut delta: isize = 0;
            for &(old_start, old_end, new_start, new_end) in &segments {
                if position < old_start {
                    return ((position as isize) + delta).max(0) as usize;
                }
                if position <= old_end {
                    if position == old_end {
                        return new_end;
                    }
                    return new_start;
                }
                delta += new_end as isize - new_start as isize - (old_end as isize - old_start as isize);
            }
            (((position as isize) + delta).max(0) as usize).min(new_total)
        };

        let new_cursor = map_position(self.cursor).min(new_total);
        let new_anchor = self.anchor.map(|anchor| map_position(anchor).min(new_total));

        self.snapshot(false);
        self.rope = Rope::from_str(&new_text);
        self.cursor = new_cursor;
        self.anchor = None;
        self.coalesce_typing = false;
        self.finish_edit();
        self.anchor = new_anchor;

        matches.len()
    }
}

pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn shifted_position(position: usize, from: usize, delta: isize) -> usize {
    if position >= from {
        (position as isize + delta).max(0) as usize
    } else {
        position
    }
}

fn fold_char(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn chars_equal(a: char, b: char, case_sensitive: bool) -> bool {
    if case_sensitive {
        a == b
    } else {
        fold_char(a) == fold_char(b)
    }
}

fn fold_chars(chars: &[char], case_sensitive: bool) -> Vec<char> {
    if case_sensitive {
        chars.to_vec()
    } else {
        chars.iter().map(|c| fold_char(*c)).collect()
    }
}

/// KMP prefix table for `needle` (must be non-empty).
fn kmp_table(needle: &[char]) -> Vec<usize> {
    let mut lps = vec![0usize; needle.len()];
    let mut len = 0usize;
    let mut i = 1usize;
    while i < needle.len() {
        if needle[i] == needle[len] {
            len += 1;
            lps[i] = len;
            i += 1;
        } else if len > 0 {
            len = lps[len - 1];
        } else {
            lps[i] = 0;
            i += 1;
        }
    }
    lps
}

/// First match whose start is in `from..=max_start` (linear in `hay.len()`).
fn find_from(
    hay: &[char],
    needle: &[char],
    lps: &[usize],
    from: usize,
    max_start: usize,
) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    let max_start = max_start.min(hay.len() - needle.len());
    if from > max_start {
        return None;
    }
    let mut matched = 0usize;
    for (offset, &ch) in hay[from..].iter().enumerate() {
        while matched > 0 && ch != needle[matched] {
            matched = lps[matched - 1];
        }
        if ch == needle[matched] {
            matched += 1;
        }
        if matched == needle.len() {
            let start = from + offset + 1 - needle.len();
            if start <= max_start {
                return Some(start);
            }
            return None;
        }
    }
    None
}

fn find_all_non_overlapping(hay: &[char], needle: &[char]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if needle.is_empty() || needle.len() > hay.len() {
        return out;
    }
    let lps = kmp_table(needle);
    let mut matched = 0usize;
    for (idx, &ch) in hay.iter().enumerate() {
        while matched > 0 && ch != needle[matched] {
            matched = lps[matched - 1];
        }
        if ch == needle[matched] {
            matched += 1;
        }
        if matched == needle.len() {
            let start = idx + 1 - needle.len();
            out.push((start, idx + 1));
            matched = 0;
        }
    }
    out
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

    #[test]
    fn move_lines_up_and_down() {
        let mut doc = Document::from_text("a.cs", "alpha\nbeta\ngamma");
        doc.set_cursor(8, false); // inside "beta"
        assert!(doc.move_lines(true));
        assert_eq!(doc.text(), "beta\nalpha\ngamma");
        assert_eq!(doc.char_to_line_col(doc.cursor).0, 0);
        assert!(doc.move_lines(false));
        assert_eq!(doc.text(), "alpha\nbeta\ngamma");
        assert_eq!(doc.char_to_line_col(doc.cursor).0, 1);
        doc.set_cursor(0, false);
        assert!(!doc.move_lines(true));
    }

    #[test]
    fn duplicate_and_delete_lines() {
        let mut doc = Document::from_text("a.cs", "one\ntwo");
        doc.set_cursor(5, false); // inside "two"
        assert!(doc.duplicate_lines());
        assert_eq!(doc.text(), "one\ntwo\ntwo");
        assert_eq!(doc.char_to_line_col(doc.cursor).0, 2);
        assert!(doc.delete_current_line());
        assert_eq!(doc.text(), "one\ntwo");
        assert!(doc.delete_current_line());
        assert_eq!(doc.text(), "one");
    }

    #[test]
    fn outdent_line() {
        let mut doc = Document::from_text("a.cs", "    hello");
        doc.set_cursor(8, false);
        assert!(doc.outdent_current_line());
        assert_eq!(doc.text(), "hello");
    }

    #[test]
    fn indent_and_outdent_selection() {
        let mut doc = Document::from_text("a.cs", "one\ntwo\nthree");
        doc.set_cursor(1, false);
        doc.anchor = Some(8); // covers "one" and "two" (selection ends at start of "three")
        assert!(doc.indent_lines(false));
        assert_eq!(doc.text(), "    one\n    two\nthree");
        // Selection still covers the same logical block.
        let (start, end) = doc.selection().unwrap();
        assert_eq!((start, end), (5, 16));
        assert!(doc.indent_lines(true));
        assert_eq!(doc.text(), "one\ntwo\nthree");
    }

    #[test]
    fn toggle_comments() {
        let mut doc = Document::from_text("a.cs", "class A\n{\n}\n");
        doc.set_cursor(0, false);
        doc.anchor = Some(doc.len_chars());
        assert!(doc.toggle_comment_lines());
        assert_eq!(doc.text(), "// class A\n// {\n// }\n");
        assert!(doc.toggle_comment_lines());
        assert_eq!(doc.text(), "class A\n{\n}\n");
    }

    #[test]
    fn find_case_sensitive_and_wraps() {
        let doc = Document::from_text("a.cs", "Hola mundo hola");
        assert_eq!(doc.find("hola", 0, false), Some((0, 4)));
        assert_eq!(doc.find("hola", 1, false), Some((11, 15)));
        assert_eq!(doc.find("hola", 12, false), Some((0, 4)));
        assert_eq!(doc.find("Hola", 0, true), Some((0, 4)));
        assert_eq!(doc.find("hola", 0, true), Some((11, 15)));
        assert_eq!(doc.find("HOLA", 0, true), None);
        assert_eq!(doc.find("", 0, false), None);
        assert_eq!(doc.find("ausente", 0, false), None);
    }

    #[test]
    fn find_unicode_and_wrap_boundaries() {
        let doc = Document::from_text("a.cs", "año Ñandú 😀x 😀x");
        // Case-insensitive match across accented uppercase characters.
        assert_eq!(doc.find("AÑO", 0, false), Some((0, 3)));
        assert_eq!(doc.find("ñandú", 0, false), Some((4, 9)));
        assert_eq!(doc.find("ñandú", 4, true), None);
        let (first_start, first_end) = doc.find("😀x", 0, false).unwrap();
        assert_eq!((first_start, first_end), (10, 12));
        assert_eq!(doc.find("😀x", first_end, false), Some((13, 15)));
        assert_eq!(doc.find("😀x", 15, false), Some((10, 12)));
        // Selection at the very end of the document must not panic.
        assert_eq!(doc.find("x", doc.len_chars(), false), Some((11, 12)));
    }

    #[test]
    fn selection_matches_respects_case_flag() {
        let mut doc = Document::from_text("a.cs", "Foo foo");
        assert!(!doc.selection_matches("foo", false));
        doc.set_cursor(0, false);
        doc.set_cursor(3, true);
        assert!(doc.selection_matches("foo", false));
        assert!(doc.selection_matches("FOO", false));
        assert!(doc.selection_matches("Foo", true));
        assert!(!doc.selection_matches("foo", true));
        assert!(!doc.selection_matches("", false));
        doc.set_cursor(5, false);
        assert!(!doc.selection_matches("foo", false));
    }

    #[test]
    fn find_all_returns_non_overlapping_matches() {
        let doc = Document::from_text(PathBuf::from("x.cs"), "foo bar FOO\nfoofoo");
        assert_eq!(doc.find_all("foo", false), vec![(0, 3), (8, 11), (12, 15), (15, 18)]);
        assert_eq!(doc.find_all("FOO", true), vec![(8, 11)]);
        assert!(doc.find_all("", false).is_empty());
        assert!(doc.find_all("zzz", false).is_empty());
    }

    #[test]
    fn replace_all_is_single_undo_step() {
        let mut doc = Document::from_text("a.cs", "foo foo\nfoo");
        assert_eq!(doc.replace_all("foo", "bar", false), 3);
        assert_eq!(doc.text(), "bar bar\nbar");
        assert!(doc.dirty);
        assert!(doc.undo());
        assert_eq!(doc.text(), "foo foo\nfoo");
        assert!(doc.redo());
        assert_eq!(doc.text(), "bar bar\nbar");
    }

    #[test]
    fn replace_all_zero_matches_does_not_dirty() {
        let mut doc = Document::from_text("a.cs", "foo");
        assert_eq!(doc.replace_all("zzz", "x", false), 0);
        assert_eq!(doc.text(), "foo");
        assert!(!doc.dirty);
        assert!(!doc.undo());
        assert_eq!(doc.replace_all("", "x", false), 0);
        assert!(!doc.dirty);
    }

    #[test]
    fn replace_all_case_and_non_overlapping() {
        let mut doc = Document::from_text("a.cs", "Aa aa AA");
        assert_eq!(doc.replace_all("aa", "X", false), 3);
        assert_eq!(doc.text(), "X X X");

        let mut doc = Document::from_text("a.cs", "Aa aa AA");
        assert_eq!(doc.replace_all("aa", "Y", true), 1);
        assert_eq!(doc.text(), "Aa Y AA");

        let mut doc = Document::from_text("a.cs", "aaaa");
        assert_eq!(doc.replace_all("aa", "b", false), 2);
        assert_eq!(doc.text(), "bb");
    }

    #[test]
    fn replace_all_replacement_containing_query() {
        let mut doc = Document::from_text("a.cs", "foo foo");
        assert_eq!(doc.replace_all("foo", "foofoo", false), 2);
        assert_eq!(doc.text(), "foofoo foofoo");
    }

    #[test]
    fn replace_all_maps_cursor_and_preserves_crlf() {
        let mut doc = Document::from_text("a.cs", "one\r\ntwo\r\ntwo");
        // Cursor inside the first "two" (index 7 = after 't').
        doc.set_cursor(7, false);
        assert_eq!(doc.replace_all("two", "2", false), 2);
        assert_eq!(doc.text(), "one\r\n2\r\n2");
        assert_eq!(doc.cursor, 5); // start of the replacement
        assert_eq!(doc.rope.char(3), '\r');
        assert_eq!(doc.rope.char(5), '2');

        // Cursor after a match is shifted by the length delta.
        let mut doc = Document::from_text("a.cs", "foo end");
        doc.set_cursor(7, false);
        assert_eq!(doc.replace_all("foo", "longer", false), 1);
        assert_eq!(doc.text(), "longer end");
        assert_eq!(doc.cursor, 10);

        // Cursor at the end of the document is clamped.
        let mut doc = Document::from_text("a.cs", "aaaa");
        doc.set_cursor(4, false);
        assert_eq!(doc.replace_all("aa", "", false), 2);
        assert_eq!(doc.text(), "");
        assert_eq!(doc.cursor, 0);
    }
}
