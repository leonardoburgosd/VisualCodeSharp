//! Tree-sitter based syntax highlighting for C#.
//!
//! Highlighting is local and immediate: it never waits for Roslyn. Semantic
//! (Roslyn) highlighting layers on top in a later phase.

use eframe::egui::Color32;
use streaming_iterator::StreamingIterator;
use tree_sitter::{Parser, Query, QueryCursor};
use vcs_core::Document;

// Dark palette derived from the logo (dark purple #443479 as the base,
// with #6D4BD6 / #8B5CE8, #61A4FF and #4EC9B0 as accents).
pub const COL_TEXT: Color32 = Color32::from_rgb(0xE2, 0xDE, 0xF0);
pub const COL_KEYWORD: Color32 = Color32::from_rgb(0x8B, 0x5C, 0xE8);
pub const COL_CONTROL: Color32 = Color32::from_rgb(0xA7, 0x8B, 0xFA);
pub const COL_TYPE: Color32 = Color32::from_rgb(0x4E, 0xC9, 0xB0);
pub const COL_STRING: Color32 = Color32::from_rgb(0xCE, 0x91, 0x78);
pub const COL_COMMENT: Color32 = Color32::from_rgb(0x6A, 0x99, 0x55);
pub const COL_NUMBER: Color32 = Color32::from_rgb(0xB5, 0xCE, 0xA8);
pub const COL_FUNCTION: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xAA);
pub const COL_PROPERTY: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xAA);
pub const COL_VARIABLE: Color32 = Color32::from_rgb(0x61, 0xA4, 0xFF);
pub const COL_CONSTANT: Color32 = Color32::from_rgb(0x7F, 0xB8, 0xFF);
pub const COL_NAMESPACE: Color32 = Color32::from_rgb(0xB8, 0xD7, 0xE8);
pub const COL_ESCAPE: Color32 = Color32::from_rgb(0xD7, 0xBA, 0x7D);
pub const COL_OPERATOR: Color32 = Color32::from_rgb(0xB3, 0xAC, 0xC9);
pub const COL_PUNCTUATION: Color32 = Color32::from_rgb(0x9A, 0x92, 0xB8);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HighlightRun {
    /// Start column in chars, relative to the beginning of the line.
    pub start: usize,
    /// End column in chars, exclusive.
    pub end: usize,
    pub color: Color32,
}

#[derive(Default)]
pub struct HighlightState {
    /// Non-overlapping, sorted runs for every line.
    pub lines: Vec<Vec<HighlightRun>>,
    pub max_line_chars: usize,
}

pub struct Highlighter {
    parser: Parser,
    query: Query,
}

impl Highlighter {
    pub fn new() -> Self {
        let language: tree_sitter::Language = tree_sitter_c_sharp::LANGUAGE.into();
        let mut parser = Parser::new();
        parser
            .set_language(&language)
            .expect("tree-sitter-c-sharp language must be compatible");
        let query = Query::new(&language, tree_sitter_c_sharp::HIGHLIGHTS_QUERY)
            .expect("tree-sitter-c-sharp highlights query must compile");
        Self { parser, query }
    }

    pub fn highlight(&mut self, doc: &Document) -> HighlightState {
        let source = doc.text();
        let line_count = doc.line_count();
        let mut raw: Vec<Vec<(usize, usize, Color32, usize)>> = vec![Vec::new(); line_count];
        let mut max_line_chars = 0usize;
        for line in 0..line_count {
            let (start, end) = doc.line_char_range(line);
            max_line_chars = max_line_chars.max(end.saturating_sub(start));
        }

        if let Some(tree) = self.parser.parse(&source, None) {
            let names = self.query.capture_names();
            let mut cursor = QueryCursor::new();
            let mut order = 0usize;
            let mut matches = cursor.matches(&self.query, tree.root_node(), source.as_bytes());
            while let Some(m) = matches.next() {
                for capture in m.captures.iter().copied() {
                    let name = names[capture.index as usize];
                    let Some(color) = color_for_capture(name) else {
                        continue;
                    };
                    let node = capture.node;
                    let start_byte = node.start_byte().min(source.len());
                    let end_byte = node.end_byte().min(source.len());
                    let start_char = doc.rope().try_byte_to_char(start_byte).unwrap_or(0);
                    let end_char = doc.rope().try_byte_to_char(end_byte).unwrap_or(0);
                    if end_char <= start_char {
                        continue;
                    }

                    let mut pos = start_char;
                    let mut guard = 0usize;
                    while pos < end_char && guard < 100_000 {
                        guard += 1;
                        let (line, _) = doc.char_to_line_col(pos);
                        if line >= line_count {
                            break;
                        }
                        let (line_start, line_end) = doc.line_char_range(line);
                        let seg_start = pos.max(line_start);
                        let seg_end = end_char.min(line_end);
                        if seg_end > seg_start {
                            raw[line].push((
                                seg_start - line_start,
                                seg_end - line_start,
                                color,
                                order,
                            ));
                        }
                        if line + 1 >= line_count {
                            break;
                        }
                        let next_start = doc.line_col_to_char(line + 1, 0);
                        if next_start <= pos {
                            break;
                        }
                        pos = next_start;
                    }
                    order += 1;
                }
            }
        }

        let lines = raw
            .into_iter()
            .map(|runs| {
                if runs.is_empty() {
                    return Vec::new();
                }
                // Apply wider/outer captures first, then inner ones on top.
                let mut sorted = runs;
                sorted.sort_by(|a, b| {
                    let a_len = a.1.saturating_sub(a.0);
                    let b_len = b.1.saturating_sub(b.0);
                    b_len.cmp(&a_len).then(a.0.cmp(&b.0)).then(a.3.cmp(&b.3))
                });
                let mut result: Vec<HighlightRun> = Vec::new();
                for (start, end, color, _) in sorted {
                    overlay(&mut result, start, end, color);
                }
                result.sort_by_key(|r| r.start);
                merge_adjacent(result)
            })
            .collect();

        HighlightState {
            lines,
            max_line_chars,
        }
    }
}

/// Paints `[start, end)` with `color`, splitting any previously painted runs.
fn overlay(runs: &mut Vec<HighlightRun>, start: usize, end: usize, color: Color32) {
    if end <= start {
        return;
    }
    let mut next = Vec::with_capacity(runs.len() + 2);
    for run in runs.drain(..) {
        if run.end <= start || run.start >= end {
            next.push(run);
            continue;
        }
        if run.start < start {
            next.push(HighlightRun {
                start: run.start,
                end: start,
                color: run.color,
            });
        }
        if run.end > end {
            next.push(HighlightRun {
                start: end,
                end: run.end,
                color: run.color,
            });
        }
    }
    next.push(HighlightRun { start, end, color });
    next.sort_by_key(|r| r.start);
    *runs = next;
}

fn merge_adjacent(runs: Vec<HighlightRun>) -> Vec<HighlightRun> {
    let mut out: Vec<HighlightRun> = Vec::with_capacity(runs.len());
    for run in runs {
        if let Some(last) = out.last_mut() {
            if last.end == run.start && last.color == run.color {
                last.end = run.end;
                continue;
            }
        }
        out.push(run);
    }
    out
}

fn color_for_capture(name: &str) -> Option<Color32> {
    let base = name.split('.').next().unwrap_or(name);
    Some(match base {
        "keyword" => {
            if name.contains("control") || name.contains("return") {
                COL_CONTROL
            } else if name.contains("operator") {
                COL_OPERATOR
            } else {
                COL_KEYWORD
            }
        }
        "string" => COL_STRING,
        "comment" => COL_COMMENT,
        "number" | "integer" | "float" => COL_NUMBER,
        "type" | "class" | "struct" | "interface" | "enum" | "record" | "delegate" => COL_TYPE,
        "function" | "method" | "constructor" => COL_FUNCTION,
        "property" | "field" => COL_PROPERTY,
        "variable" | "parameter" => COL_VARIABLE,
        "constant" => COL_CONSTANT,
        "namespace" | "module" => COL_NAMESPACE,
        "escape" => COL_ESCAPE,
        "operator" => COL_OPERATOR,
        "punctuation" | "delimiter" => COL_PUNCTUATION,
        _ => return None,
    })
}
