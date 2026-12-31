//! Tree-sitter based syntax highlighting for C#.
//!
//! Highlighting is local and immediate: it never waits for Roslyn.
//!
//! Paleta y prioridades (especificaciones 054 y 059):
//! - Las capturas de tree-sitter se resuelven por **prioridad de categoría**,
//!   no por el orden de la consulta: una categoría específica (`keyword`,
//!   `type`, `function`, `property`, `string`, `comment`…) siempre prevalece
//!   sobre `@variable`, y dentro de la misma prioridad lo interior prevalece
//!   sobre lo exterior.
//! - `@variable` es solo el color de reserva para identificadores que no
//!   reciben otra categoría.
//! - `@type.heuristic`: un identificador receptor de un acceso a miembro que
//!   empieza por mayúscula se considera tipo (`WebApplication.CreateBuilder`,
//!   `Environment.GetEnvironmentVariable`); es la regla de reserva cuando
//!   tree-sitter no conoce el símbolo.
//! - Las expresiones dentro de una interpolación reciben prioridad 93 para
//!   resaltarse por encima del color de la cadena.

use eframe::egui::Color32;
use streaming_iterator::StreamingIterator;
use tree_sitter::{Node, Parser, Query, QueryCursor};
use vcs_core::Document;

// Paleta de sintaxis basada en el tema oscuro de Visual Studio 2026 para C#:
// palabras clave azules (#569CD6), palabras clave de control en lavanda
// (#D8A0DF), tipos verde azulado (#4EC9B0), cadenas (#D69D85), comentarios
// (#57A64A), números (#B5CEA8), funciones (#DCDCAA) y variables (#9CDCFE).
pub const COL_TEXT: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xDC);
pub const COL_KEYWORD: Color32 = Color32::from_rgb(0x56, 0x9C, 0xD6);
pub const COL_CONTROL: Color32 = Color32::from_rgb(0xD8, 0xA0, 0xDF);
pub const COL_TYPE: Color32 = Color32::from_rgb(0x4E, 0xC9, 0xB0);
pub const COL_STRING: Color32 = Color32::from_rgb(0xD6, 0x9D, 0x85);
pub const COL_COMMENT: Color32 = Color32::from_rgb(0x57, 0xA6, 0x4A);
pub const COL_NUMBER: Color32 = Color32::from_rgb(0xB5, 0xCE, 0xA8);
pub const COL_FUNCTION: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xAA);
pub const COL_PROPERTY: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xDC);
pub const COL_VARIABLE: Color32 = Color32::from_rgb(0x9C, 0xDC, 0xFE);
pub const COL_CONSTANT: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xDC);
pub const COL_NAMESPACE: Color32 = Color32::from_rgb(0xDC, 0xDC, 0xDC);
pub const COL_ESCAPE: Color32 = Color32::from_rgb(0xD7, 0xBA, 0x7D);
pub const COL_OPERATOR: Color32 = Color32::from_rgb(0xD4, 0xD4, 0xD4);
pub const COL_PUNCTUATION: Color32 = Color32::from_rgb(0xD4, 0xD4, 0xD4);

/// Patrones propios añadidos a los resaltados de tree-sitter para acercar la
/// clasificación a Visual Studio 2026.
const EXTRA_QUERY: &str = r#"
;; Declaraciones y llamadas
(method_declaration name: (identifier) @function)
(local_function_statement name: (identifier) @function)
(invocation_expression function: (identifier) @function.call)
(invocation_expression function: (generic_name (identifier) @function.call))
(invocation_expression (member_access_expression name: (generic_name (identifier) @function.call)))
(invocation_expression (member_access_expression name: (identifier) @function.call))

;; Tipos de retorno de métodos (campo `returns` en la gramática)
(method_declaration returns: (identifier) @type)
(method_declaration returns: (generic_name) @type)
(method_declaration returns: (qualified_name) @type)

;; Propiedades, campos y constantes
(property_declaration name: (identifier) @property)
(field_declaration (variable_declaration (variable_declarator name: (identifier) @field)))
(event_field_declaration (variable_declaration (variable_declarator name: (identifier) @field)))

;; Tipos genéricos y miembros
(type_parameter (identifier) @type.parameter)
(member_access_expression name: (identifier) @property)
(member_access_expression expression: (identifier) @type.heuristic)

;; Atributos y espacios de nombres
(attribute name: (qualified_name) @attribute)
(using_directive (qualified_name) @namespace)
(using_directive (identifier) @namespace)
(using_directive name: (identifier) @type)
(namespace_declaration name: (qualified_name) @namespace)
(namespace_declaration name: (identifier) @namespace)
(file_scoped_namespace_declaration name: (qualified_name) @namespace)
(file_scoped_namespace_declaration name: (identifier) @namespace)
"#;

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
        let query_source = format!("{}\n{}", tree_sitter_c_sharp::HIGHLIGHTS_QUERY, EXTRA_QUERY);
        let query = Query::new(&language, &query_source)
            .expect("tree-sitter-c-sharp highlights query must compile");
        Self { parser, query }
    }

    pub fn highlight(&mut self, doc: &Document) -> HighlightState {
        let source = doc.text();
        let line_count = doc.line_count();
        // (inicio, fin, prioridad, orden, color)
        let mut raw: Vec<Vec<(usize, usize, u8, usize, Color32)>> = vec![Vec::new(); line_count];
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
                    let node = capture.node;
                    let start_byte = node.start_byte().min(source.len());
                    let end_byte = node.end_byte().min(source.len());
                    let text = source.get(start_byte..end_byte).unwrap_or("");
                    let Some(color) = color_for_capture(name, text) else {
                        continue;
                    };
                    let mut priority = priority_for_capture(name);
                    // Las expresiones dentro de una interpolación se resaltan
                    // por encima del color de la cadena que las contiene.
                    if !name.starts_with("string") && inside_interpolation(node) {
                        priority = priority.max(93);
                    }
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
                                priority,
                                order,
                                color,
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
                // Primero las prioridades bajas y los rangos exteriores; al
                // final las categorías más específicas y los rangos interiores.
                let mut sorted = runs;
                sorted.sort_by(|a, b| {
                    let a_len = a.1.saturating_sub(a.0);
                    let b_len = b.1.saturating_sub(b.0);
                    a.2.cmp(&b.2)
                        .then(b_len.cmp(&a_len))
                        .then(a.0.cmp(&b.0))
                        .then(a.3.cmp(&b.3))
                });
                let mut result: Vec<HighlightRun> = Vec::new();
                for (start, end, _, _, color) in sorted {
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

/// Color atenuado para texto que Visual Studio muestra más claro (spec 082):
/// mezcla el color original con el fondo del editor. En tema oscuro el texto
/// se acerca al fondo oscuro; en tema claro se aclara hacia el fondo claro.
pub fn dim_color(color: Color32, background: Color32, light: bool) -> Color32 {
    let ratio = if light { 0.42 } else { 0.48 };
    let mix = |f: u8, b: u8| -> u8 {
        (f as f32 * ratio + b as f32 * (1.0 - ratio)).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgb(
        mix(color.r(), background.r()),
        mix(color.g(), background.g()),
        mix(color.b(), background.b()),
    )
}

/// `true` si el nodo está dentro de una expresión interpolada `{ ... }`.
fn inside_interpolation(mut node: Node) -> bool {
    while let Some(parent) = node.parent() {
        if parent.kind() == "interpolation" {
            return true;
        }
        node = parent;
    }
    false
}

/// Prioridad de especificidad de una captura. Mayor número = más específica.
/// Documentada en el plan de la especificación 059.
fn priority_for_capture(name: &str) -> u8 {
    if name == "string.escape" {
        return 96;
    }
    if name == "type.builtin" || name == "constant.builtin" {
        return 80;
    }
    if name == "type.heuristic" {
        return 76;
    }
    if name == "type.parameter" {
        return 72;
    }
    // Una llamada genérica (`AddInjectionApplication<WatchDog>`) también es
    // capturada como `generic_name` de tipo; la llamada debe ganar.
    if name == "function.call" {
        return 75;
    }
    let base = name.split('.').next().unwrap_or(name);
    match base {
        "comment" => 100,
        "string" => 90,
        "number" | "integer" | "float" => 88,
        "operator" => 86,
        "punctuation" | "delimiter" => 84,
        "keyword" => 78,
        "attribute" => 74,
        "type" | "class" | "struct" | "interface" | "enum" | "record" | "delegate" => 72,
        "function" | "method" | "constructor" => 68,
        "property" | "field" => 64,
        "constant" => 62,
        "namespace" | "module" => 60,
        "parameter" | "variable" => 10,
        _ => 0,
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

/// Palabras clave de flujo de control que Visual Studio muestra en lavanda.
fn is_control_keyword(text: &str) -> bool {
    matches!(
        text,
        "if" | "else"
            | "for"
            | "foreach"
            | "while"
            | "do"
            | "switch"
            | "case"
            | "default"
            | "break"
            | "continue"
            | "return"
            | "try"
            | "catch"
            | "finally"
            | "throw"
            | "goto"
            | "yield"
            | "await"
            | "when"
            | "lock"
    )
}

/// Color de un capture de tree-sitter según la paleta de Visual Studio 2026.
/// `text` es el texto del nodo (se usa para distinguir palabras clave de control
/// y tipos predefinidos como `string` o `int`).
fn color_for_capture(name: &str, text: &str) -> Option<Color32> {
    if name == "string.escape" {
        return Some(COL_ESCAPE);
    }
    if name == "constant.builtin" {
        // true, false, null: azul de palabra clave en Visual Studio.
        return Some(COL_KEYWORD);
    }
    if name == "type.builtin" {
        // string, int, bool, double…: azul de palabra clave en Visual Studio.
        return Some(COL_KEYWORD);
    }
    if name == "type.heuristic" {
        // Receptor estático probable: empieza por mayúscula.
        return text
            .chars()
            .next()
            .filter(|c| c.is_uppercase())
            .map(|_| COL_TYPE);
    }
    let base = name.split('.').next().unwrap_or(name);
    Some(match base {
        "keyword" => {
            if name.contains("control") || is_control_keyword(text) {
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
        "type" | "class" | "struct" | "interface" | "enum" | "record" | "delegate"
        | "attribute" => COL_TYPE,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_studio_keyword_palette() {
        // Palabras clave normales en azul.
        assert_eq!(color_for_capture("keyword", "public"), Some(COL_KEYWORD));
        assert_eq!(color_for_capture("keyword", "using"), Some(COL_KEYWORD));
        assert_eq!(color_for_capture("keyword", "async"), Some(COL_KEYWORD));
        assert_eq!(color_for_capture("keyword", "var"), Some(COL_KEYWORD));
        // Flujo de control en lavanda.
        assert_eq!(color_for_capture("keyword", "if"), Some(COL_CONTROL));
        assert_eq!(color_for_capture("keyword", "return"), Some(COL_CONTROL));
        assert_eq!(color_for_capture("keyword", "await"), Some(COL_CONTROL));
        // Tipos predefinidos en azul de palabra clave; tipos de usuario en verde azulado.
        assert_eq!(color_for_capture("type.builtin", "string"), Some(COL_KEYWORD));
        assert_eq!(color_for_capture("type", "Task"), Some(COL_TYPE));
        // Literales especiales y escape.
        assert_eq!(color_for_capture("constant.builtin", "null"), Some(COL_KEYWORD));
        assert_eq!(color_for_capture("string.escape", "\\n"), Some(COL_ESCAPE));
        // Cadenas, comentarios, números y funciones según Visual Studio.
        assert_eq!(color_for_capture("string", "\"hola\""), Some(COL_STRING));
        assert_eq!(color_for_capture("comment", "// x"), Some(COL_COMMENT));
        assert_eq!(color_for_capture("number", "42"), Some(COL_NUMBER));
        assert_eq!(color_for_capture("function", "Main"), Some(COL_FUNCTION));
        // Heurística de receptor estático.
        assert_eq!(
            color_for_capture("type.heuristic", "WebApplication"),
            Some(COL_TYPE)
        );
        assert_eq!(color_for_capture("type.heuristic", "builder"), None);
    }

    const SAMPLE: &str = r#"using System;
using Microsoft.Extensions.DependencyInjection;

namespace Demo.App;

[Serializable]
public class Program
{
    private const int Max = 42;
    public string Name { get; set; }

    public static async Task Main(string[] args)
    {
        var builder = WebApplication.CreateBuilder(args);
        var conf = builder.Configuration;
        string userName = conf.WatchPageUsername;
        // comentario con AddControllers
        builder.Services.AddControllers();
        builder.Services.AddInjectionApplication<WatchDog>(conf, builder.WebHost);
        builder.Services.AddInjectionInfrastructure(conf);
        builder.Services.AddInjectionPCloudService(conf);
        builder.Services.AddInjectionGoogleService(conf);
        var app = builder.Build();
        app.UseCors("policy");
        app.UseErrorHandlingMiddleware();
        app.UseHttpsRedirection();
        app.UseAuthorization();
        app.MapControllers();
        app.UseWatchDog(o => o.WatchPageUsername = userName);
        string text = $"Hola {userName} {42}";
        if (userName != null && Max > 0)
        {
            Console.WriteLine(text);
        }
        await Task.Delay(100);
        app.Run();
        Environment.GetEnvironmentVariable("X")!.ToString();
    }
}
"#;

    fn line_text(doc: &Document, line: usize) -> String {
        let (start, end) = doc.line_char_range(line);
        doc.text().chars().skip(start).take(end.saturating_sub(start)).collect()
    }

    /// Color final de la `occurrence`-ésima aparición de `needle` en el texto.
    fn color_of(state: &HighlightState, doc: &Document, needle: &str, occurrence: usize) -> Color32 {
        let mut seen = 0usize;
        for line in 0..doc.line_count() {
            let text = line_text(doc, line);
            let mut from = 0usize;
            while let Some(byte_pos) = text[from..].find(needle) {
                let abs = from + byte_pos;
                if seen == occurrence {
                    let col = text[..abs].chars().count();
                    for run in &state.lines[line] {
                        if run.start <= col && col < run.end {
                            return run.color;
                        }
                    }
                    return COL_TEXT;
                }
                seen += 1;
                from = abs + needle.len();
            }
        }
        panic!("no se encontró '{needle}' (ocurrencia {occurrence})");
    }

    #[test]
    fn java_style_sample_has_distinct_colors() {
        let mut highlighter = Highlighter::new();
        let doc = Document::from_text(std::path::Path::new("Program.cs"), SAMPLE);
        let state = highlighter.highlight(&doc);

        // Palabras clave y tipos predefinidos.
        assert_eq!(color_of(&state, &doc, "using", 0), COL_KEYWORD);
        assert_eq!(color_of(&state, &doc, "class", 0), COL_KEYWORD);
        assert_eq!(color_of(&state, &doc, "string", 0), COL_KEYWORD);
        assert_eq!(color_of(&state, &doc, "null", 0), COL_KEYWORD);
        assert_eq!(color_of(&state, &doc, "var", 0), COL_KEYWORD);
        // Flujo de control.
        assert_eq!(color_of(&state, &doc, "if", 0), COL_CONTROL);
        assert_eq!(color_of(&state, &doc, "await", 0), COL_CONTROL);
        // Espacios de nombres (using) y atributo.
        assert_eq!(color_of(&state, &doc, "Microsoft", 0), COL_NAMESPACE);
        assert_eq!(color_of(&state, &doc, "Serializable", 0), COL_TYPE);
        // Tipos declarados y usados.
        assert_eq!(color_of(&state, &doc, "Program", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "Task", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "WebApplication", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "WatchDog", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "Environment", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "Console", 0), COL_TYPE);
        // Métodos y llamadas encadenadas.
        assert_eq!(color_of(&state, &doc, "Main", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "CreateBuilder", 0), COL_FUNCTION);
        // La primera aparición está dentro del comentario de la línea anterior.
        assert_eq!(color_of(&state, &doc, "AddControllers", 0), COL_COMMENT);
        assert_eq!(color_of(&state, &doc, "AddControllers", 1), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "AddInjectionApplication", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "AddInjectionInfrastructure", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "AddInjectionPCloudService", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "AddInjectionGoogleService", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "Build", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "UseCors", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "UseErrorHandlingMiddleware", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "UseHttpsRedirection", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "UseAuthorization", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "MapControllers", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "UseWatchDog", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "Run", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "GetEnvironmentVariable", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "ToString", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "WriteLine", 0), COL_FUNCTION);
        // Variables y parámetros.
        assert_eq!(color_of(&state, &doc, "args", 0), COL_VARIABLE);
        assert_eq!(color_of(&state, &doc, "builder", 0), COL_VARIABLE);
        assert_eq!(color_of(&state, &doc, "conf", 0), COL_VARIABLE);
        assert_eq!(color_of(&state, &doc, "app", 0), COL_VARIABLE);
        assert_eq!(color_of(&state, &doc, "userName", 0), COL_VARIABLE);
        // Variables dentro de una lambda y de una interpolación.
        assert_eq!(color_of(&state, &doc, "userName", 1), COL_VARIABLE);
        assert_eq!(color_of(&state, &doc, "userName", 2), COL_VARIABLE);
        // Propiedades, campos y constantes.
        assert_eq!(color_of(&state, &doc, "Max", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "Name", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "Configuration", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "Services", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "WebHost", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "WatchPageUsername", 0), COL_PROPERTY);
        // Cadenas, números y comentarios.
        assert_eq!(color_of(&state, &doc, "Hola", 0), COL_STRING);
        assert_eq!(color_of(&state, &doc, "\"policy\"", 0), COL_STRING);
        assert_eq!(color_of(&state, &doc, "42", 0), COL_NUMBER);
        assert_eq!(color_of(&state, &doc, "42", 1), COL_NUMBER);
        assert_eq!(color_of(&state, &doc, "comentario", 0), COL_COMMENT);
        // Operadores y puntuación.
        assert_eq!(color_of(&state, &doc, "!=", 0), COL_OPERATOR);
        assert_eq!(color_of(&state, &doc, "&&", 0), COL_OPERATOR);
        assert_eq!(color_of(&state, &doc, "=>", 0), COL_OPERATOR);
        assert_eq!(color_of(&state, &doc, ";", 0), COL_PUNCTUATION);
    }

    #[test]
    fn dim_color_fades_toward_background_in_both_themes() {
        let dark_bg = Color32::from_rgb(0x1D, 0x1D, 0x1D);
        let light_bg = Color32::from_rgb(0xFF, 0xFF, 0xFF);
        let keyword = COL_KEYWORD;
        let dark_dim = dim_color(keyword, dark_bg, false);
        assert_ne!(dark_dim, keyword);
        // En tema oscuro el color atenuado es más oscuro que el original.
        assert!(dark_dim.r() < keyword.r() && dark_dim.g() < keyword.g() && dark_dim.b() < keyword.b());
        let light_dim = dim_color(keyword, light_bg, true);
        assert_ne!(light_dim, keyword);
        // En tema claro el color atenuado es más claro que el original.
        assert!(light_dim.r() > keyword.r() && light_dim.g() > keyword.g() && light_dim.b() > keyword.b());
        // También se atenúa el texto normal (namespace en `using`).
        let namespace = COL_NAMESPACE;
        let dark_ns = dim_color(namespace, dark_bg, false);
        assert_ne!(dark_ns, namespace);
        assert!(dark_ns.r() < namespace.r());
    }

    #[test]
    fn type_parameter_and_constructor_creation() {
        let mut highlighter = Highlighter::new();
        let source = "class Box<T>\n{\n    public Box(T value) { Value = value; }\n    public T Value { get; }\n}\nclass Use\n{\n    static void Run()\n    {\n        var box = new Box<int>(5);\n        System.Console.WriteLine(box.Value);\n    }\n}\n";
        let doc = Document::from_text(std::path::Path::new("Box.cs"), source);
        let state = highlighter.highlight(&doc);
        assert_eq!(color_of(&state, &doc, "Box", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "T", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "Value", 1), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "Run", 0), COL_FUNCTION);
        assert_eq!(color_of(&state, &doc, "System", 0), COL_TYPE);
        assert_eq!(color_of(&state, &doc, "Console", 0), COL_PROPERTY);
        assert_eq!(color_of(&state, &doc, "WriteLine", 0), COL_FUNCTION);
    }
}
