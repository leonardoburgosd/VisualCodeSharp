//! Ventana de propiedades del proyecto estilo Visual Studio (spec 083).
//!
//! Modelo puro de páginas, secciones y campos, lectura del `.csproj` con
//! `roxmltree` y escritura mediante edición de texto XML para conservar
//! comentarios, indentación y orden.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::solution::ProjectInfo;

/// Identificador de la página seleccionada al abrir la ventana (FR-002).
pub const DEFAULT_PAGE: &str = "app_general";

/// Control de edición de una propiedad (FR-003).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlKind {
    Text,
    Combo(&'static [&'static str]),
    Checkbox,
}

/// Dónde se guarda un campo: en el primer `PropertyGroup` sin `Condition`
/// o en un grupo condicionado por configuración (FR-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
    Unconditional,
    PerConfiguration(&'static str),
}

/// Definición estática de un campo de la ventana.
#[derive(Clone, Copy, Debug)]
pub struct FieldDef {
    pub id: &'static str,
    pub page: &'static str,
    pub section: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub msbuild_property: &'static str,
    pub control: ControlKind,
    pub kind: FieldKind,
}

/// Valor actual de un campo, con su valor original y estado editable.
#[derive(Clone, Debug)]
pub struct PropertyField {
    pub def: &'static FieldDef,
    pub value: String,
    pub original: String,
    pub editable: bool,
    pub note: Option<String>,
}

/// Vista de una sección dentro de una página.
#[derive(Clone, Debug)]
pub struct PropertySectionView {
    pub title: &'static str,
    /// Índices en `ProjectProperties::fields`.
    pub fields: Vec<usize>,
}

/// Vista de una página de propiedades.
#[derive(Clone, Debug)]
pub struct PropertyPage {
    pub id: &'static str,
    pub category: Option<&'static str>,
    pub title: &'static str,
    pub sections: Vec<PropertySectionView>,
    /// Texto normalizado para la búsqueda (FR-006).
    search_text: String,
}

/// Estado completo de las propiedades de un proyecto.
#[derive(Clone, Debug)]
pub struct ProjectProperties {
    pub path: PathBuf,
    pub project_name: String,
    pub xml: String,
    pub fields: Vec<PropertyField>,
    pub error: Option<String>,
}

impl ProjectProperties {
    /// Hay cambios sin guardar si algún campo editable difiere de su original.
    pub fn is_dirty(&self) -> bool {
        self.error.is_none()
            && self
                .fields
                .iter()
                .any(|field| field.editable && field.value != field.original)
    }
}

struct PageDef {
    id: &'static str,
    category: Option<&'static str>,
    title: &'static str,
}

const PAGE_DEFS: &[PageDef] = &[
    PageDef {
        id: "app_general",
        category: Some("Aplicación"),
        title: "General",
    },
    PageDef {
        id: "build_general",
        category: Some("Compilación"),
        title: "General",
    },
    PageDef {
        id: "build_warnings",
        category: Some("Compilación"),
        title: "Errores y advertencias",
    },
    PageDef {
        id: "package_general",
        category: Some("Paquete"),
        title: "General",
    },
    PageDef {
        id: "code_analysis",
        category: None,
        title: "Análisis de código",
    },
];

const OUTPUT_TYPES: &[&str] = &["Exe", "WinExe", "Library"];
const TARGET_FRAMEWORKS: &[&str] = &[
    "net10.0",
    "net9.0",
    "net8.0",
    "net7.0",
    "net6.0",
    "netstandard2.0",
];
const PLATFORM_TARGETS: &[&str] = &["AnyCPU", "x86", "x64", "ARM64"];
const DEBUG_TYPES: &[&str] = &["portable", "full", "pdbonly", "embedded", "none"];
const WARNING_LEVELS: &[&str] = &["0", "1", "2", "3", "4", "5"];

const FIELD_DEFS: &[FieldDef] = &[
    // Aplicación → General
    FieldDef {
        id: "OutputType",
        page: "app_general",
        section: "General",
        label: "Tipo de resultado",
        description: "Tipo de salida que genera el proyecto: aplicación, biblioteca o aplicación de Windows.",
        msbuild_property: "OutputType",
        control: ControlKind::Combo(OUTPUT_TYPES),
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "TargetFramework",
        page: "app_general",
        section: "General",
        label: "Marco de destino",
        description: "Versión de .NET para la que se compila el proyecto.",
        msbuild_property: "TargetFramework",
        control: ControlKind::Combo(TARGET_FRAMEWORKS),
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "AssemblyName",
        page: "app_general",
        section: "General",
        label: "Nombre del ensamblado",
        description: "Nombre del archivo binario que se genera al compilar el proyecto.",
        msbuild_property: "AssemblyName",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "RootNamespace",
        page: "app_general",
        section: "General",
        label: "Espacio de nombres predeterminado",
        description: "Espacio de nombres raíz que se usa al crear archivos y clases nuevos.",
        msbuild_property: "RootNamespace",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "StartupObject",
        page: "app_general",
        section: "General",
        label: "Objeto de inicio",
        description: "Clase que contiene el método Main que se ejecuta al iniciar la aplicación.",
        msbuild_property: "StartupObject",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    // Compilación → General
    FieldDef {
        id: "DefineConstants@Debug",
        page: "build_general",
        section: "General",
        label: "Símbolos de compilación condicional de Debug",
        description: "Símbolos separados por punto y coma que se definen al compilar la configuración Debug.",
        msbuild_property: "DefineConstants",
        control: ControlKind::Text,
        kind: FieldKind::PerConfiguration("Debug"),
    },
    FieldDef {
        id: "DefineConstants@Release",
        page: "build_general",
        section: "General",
        label: "Símbolos de compilación condicional de Release",
        description: "Símbolos separados por punto y coma que se definen al compilar la configuración Release.",
        msbuild_property: "DefineConstants",
        control: ControlKind::Text,
        kind: FieldKind::PerConfiguration("Release"),
    },
    FieldDef {
        id: "PlatformTarget",
        page: "build_general",
        section: "General",
        label: "Destino de la plataforma",
        description: "Arquitectura de CPU para la que se compila el ensamblado.",
        msbuild_property: "PlatformTarget",
        control: ControlKind::Combo(PLATFORM_TARGETS),
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "AllowUnsafeBlocks",
        page: "build_general",
        section: "General",
        label: "Código no seguro",
        description: "Permite compilar código que usa la palabra clave unsafe.",
        msbuild_property: "AllowUnsafeBlocks",
        control: ControlKind::Checkbox,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "Optimize",
        page: "build_general",
        section: "General",
        label: "Optimizar código",
        description: "Habilita las optimizaciones del compilador para el ensamblado.",
        msbuild_property: "Optimize",
        control: ControlKind::Checkbox,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "DebugType",
        page: "build_general",
        section: "General",
        label: "Símbolos de depuración",
        description: "Formato de los símbolos de depuración que se generan al compilar.",
        msbuild_property: "DebugType",
        control: ControlKind::Combo(DEBUG_TYPES),
        kind: FieldKind::Unconditional,
    },
    // Compilación → Errores y advertencias
    FieldDef {
        id: "WarningLevel",
        page: "build_warnings",
        section: "Errores y advertencias",
        label: "Nivel de advertencia",
        description: "Nivel de advertencias que muestra el compilador (0 a 5).",
        msbuild_property: "WarningLevel",
        control: ControlKind::Combo(WARNING_LEVELS),
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "TreatWarningsAsErrors",
        page: "build_warnings",
        section: "Errores y advertencias",
        label: "Tratar advertencias como errores",
        description: "Convierte todas las advertencias del compilador en errores de compilación.",
        msbuild_property: "TreatWarningsAsErrors",
        control: ControlKind::Checkbox,
        kind: FieldKind::Unconditional,
    },
    // Paquete → General
    FieldDef {
        id: "PackageId",
        page: "package_general",
        section: "Paquete",
        label: "Id. de paquete",
        description: "Identificador del paquete NuGet que se genera al empaquetar el proyecto.",
        msbuild_property: "PackageId",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "VersionPrefix",
        page: "package_general",
        section: "Paquete",
        label: "Versión de paquete",
        description: "Versión semántica del paquete NuGet (por ejemplo, 1.0.0).",
        msbuild_property: "VersionPrefix",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "Authors",
        page: "package_general",
        section: "Paquete",
        label: "Creadores",
        description: "Autores del paquete separados por punto y coma.",
        msbuild_property: "Authors",
        control: ControlKind::Text,
        kind: FieldKind::Unconditional,
    },
    // Análisis de código
    FieldDef {
        id: "EnableNETAnalyzers",
        page: "code_analysis",
        section: "Análisis de código",
        label: "Ejecutar durante la compilación",
        description: "Ejecuta los analizadores de .NET durante la compilación del proyecto.",
        msbuild_property: "EnableNETAnalyzers",
        control: ControlKind::Checkbox,
        kind: FieldKind::Unconditional,
    },
    FieldDef {
        id: "EnforceCodeStyleInBuild",
        page: "code_analysis",
        section: "Análisis de código",
        label: "Aplicar estilo de código en la compilación",
        description: "Aplica las reglas de estilo de código configuradas al compilar.",
        msbuild_property: "EnforceCodeStyleInBuild",
        control: ControlKind::Checkbox,
        kind: FieldKind::Unconditional,
    },
];

/// Lee las propiedades del proyecto desde su `.csproj`.
pub fn load_project_properties(project: &ProjectInfo) -> ProjectProperties {
    let path = project.path.clone();
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(err) => {
            let mut props = ProjectProperties {
                path,
                project_name: project.name.clone(),
                xml: String::new(),
                fields: Vec::new(),
                error: None,
            };
            props.fields = build_fields(project, &ParsedValues::default(), false);
            props.error = Some(format!(
                "No se pudo leer el archivo de proyecto: {err}"
            ));
            return props;
        }
    };
    let document = match roxmltree::Document::parse(&text) {
        Ok(document) => document,
        Err(err) => {
            let mut props = ProjectProperties {
                path,
                project_name: project.name.clone(),
                xml: text,
                fields: Vec::new(),
                error: None,
            };
            props.fields = build_fields(project, &ParsedValues::default(), false);
            props.error = Some(format!(
                "El archivo de proyecto no contiene XML válido: {err}"
            ));
            return props;
        }
    };
    let values = read_values(&document);
    ProjectProperties {
        path,
        project_name: project.name.clone(),
        xml: text,
        fields: build_fields(project, &values, true),
        error: None,
    }
}

#[derive(Default)]
struct ParsedValues {
    unconditional: HashMap<String, String>,
    debug: HashMap<String, String>,
    release: HashMap<String, String>,
}

fn read_values(document: &roxmltree::Document<'_>) -> ParsedValues {
    let mut values = ParsedValues::default();
    let root = document.root_element();
    for group in root.children().filter(|node| {
        node.is_element() && node.tag_name().name().eq_ignore_ascii_case("PropertyGroup")
    }) {
        let condition = group.attribute("Condition").unwrap_or("").trim();
        let target = if condition.is_empty() {
            Some(None)
        } else if let Some(config) = condition_config(condition) {
            Some(Some(config))
        } else {
            None
        };
        let Some(target) = target else {
            continue;
        };
        for child in group.children().filter(|node| node.is_element()) {
            let name = child.tag_name().name().to_ascii_lowercase();
            let value = child.text().unwrap_or("").trim().to_string();
            match target {
                None => {
                    values.unconditional.entry(name).or_insert(value);
                }
                Some("Debug") => {
                    values.debug.entry(name).or_insert(value);
                }
                Some("Release") => {
                    values.release.entry(name).or_insert(value);
                }
                Some(_) => {}
            }
        }
    }
    values
}

fn condition_config(condition: &str) -> Option<&'static str> {
    let lower = condition.to_ascii_lowercase();
    if lower.contains("debug") {
        Some("Debug")
    } else if lower.contains("release") {
        Some("Release")
    } else {
        None
    }
}

fn build_fields(
    project: &ProjectInfo,
    values: &ParsedValues,
    editable: bool,
) -> Vec<PropertyField> {
    FIELD_DEFS
        .iter()
        .map(|def| {
            let key = def.msbuild_property.to_ascii_lowercase();
            let explicit = match def.kind {
                FieldKind::Unconditional => values.unconditional.get(&key),
                FieldKind::PerConfiguration("Debug") => values
                    .debug
                    .get(&key)
                    .or_else(|| values.unconditional.get(&key)),
                FieldKind::PerConfiguration("Release") => values
                    .release
                    .get(&key)
                    .or_else(|| values.unconditional.get(&key)),
                FieldKind::PerConfiguration(_) => None,
            };
            let value = explicit
                .cloned()
                .unwrap_or_else(|| default_value(def, project));
            let note = match def.kind {
                FieldKind::PerConfiguration(config) => {
                    Some(format!("Configuración {config}"))
                }
                FieldKind::Unconditional => None,
            };
            PropertyField {
                def,
                original: value.clone(),
                value,
                editable,
                note,
            }
        })
        .collect()
}

fn default_value(def: &FieldDef, project: &ProjectInfo) -> String {
    match def.msbuild_property {
        "OutputType" => {
            if project.output_type.trim().is_empty() {
                if project.is_executable {
                    "Exe".to_string()
                } else {
                    "Library".to_string()
                }
            } else {
                project.output_type.trim().to_string()
            }
        }
        "TargetFramework" => project
            .target_frameworks
            .first()
            .cloned()
            .unwrap_or_default(),
        "AssemblyName" | "RootNamespace" | "PackageId" => project.name.clone(),
        "VersionPrefix" => "1.0.0".to_string(),
        "PlatformTarget" => "AnyCPU".to_string(),
        "DebugType" => "portable".to_string(),
        "WarningLevel" => "4".to_string(),
        "EnableNETAnalyzers" => "true".to_string(),
        "AllowUnsafeBlocks" | "Optimize" | "TreatWarningsAsErrors"
        | "EnforceCodeStyleInBuild" => "false".to_string(),
        _ => String::new(),
    }
}

/// Construye las páginas con sus secciones y campos.
pub fn pages_for(properties: &ProjectProperties) -> Vec<PropertyPage> {
    PAGE_DEFS
        .iter()
        .map(|page_def| {
            let mut sections: Vec<PropertySectionView> = Vec::new();
            let mut search = String::new();
            if let Some(category) = page_def.category {
                search.push_str(category);
                search.push(' ');
            }
            search.push_str(page_def.title);
            for (index, field) in properties.fields.iter().enumerate() {
                if field.def.page != page_def.id {
                    continue;
                }
                match sections
                    .iter_mut()
                    .find(|section| section.title == field.def.section)
                {
                    Some(section) => section.fields.push(index),
                    None => sections.push(PropertySectionView {
                        title: field.def.section,
                        fields: vec![index],
                    }),
                }
                search.push(' ');
                search.push_str(field.def.label);
                search.push(' ');
                search.push_str(field.def.msbuild_property);
            }
            PropertyPage {
                id: page_def.id,
                category: page_def.category,
                title: page_def.title,
                sections,
                search_text: normalize_search(&search),
            }
        })
        .collect()
}

/// Filtra el árbol por categoría, página, etiqueta o propiedad MSBuild,
/// sin distinguir mayúsculas ni acentos (FR-006).
pub fn filter_tree(pages: &[PropertyPage], query: &str) -> Vec<PropertyPage> {
    let query = normalize_search(query.trim());
    if query.is_empty() {
        return pages.to_vec();
    }
    pages
        .iter()
        .filter(|page| {
            let category_matches = page
                .category
                .map(|category| normalize_search(category).contains(&query))
                .unwrap_or(false);
            category_matches
                || normalize_search(page.title).contains(&query)
                || page.search_text.contains(&query)
        })
        .cloned()
        .collect()
}

fn normalize_search(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        let lower = ch.to_ascii_lowercase();
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            _ => lower,
        };
        out.push(mapped);
    }
    out
}

/// Interpreta un valor booleano de MSBuild.
pub fn as_bool(value: &str) -> bool {
    matches!(value.trim().to_ascii_lowercase().as_str(), "true" | "1")
}

fn normalize_value(property: &str, value: &str) -> String {
    match property {
        "DefineConstants" | "Authors" => value
            .split(';')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .collect::<Vec<_>>()
            .join(";"),
        _ => value.trim().to_string(),
    }
}

/// Aplica ediciones al XML conservando comentarios, indentación y orden.
///
/// La clave de cada edición es el `id` del campo: el nombre de la propiedad
/// MSBuild o `DefineConstants@Debug` / `DefineConstants@Release`.
pub fn apply_edits(xml: &str, edits: &[(String, String)]) -> Result<String, String> {
    if roxmltree::Document::parse(xml).is_err() {
        return Err("El archivo de proyecto no contiene XML válido".to_string());
    }
    let mut grouped: Vec<(Option<&'static str>, Vec<(&str, String)>)> =
        vec![(None, Vec::new()), (Some("Debug"), Vec::new()), (Some("Release"), Vec::new())];
    for (key, value) in edits {
        let (property, config) = match key.split_once('@') {
            Some((property, config)) => (property, Some(config)),
            None => (key.as_str(), None),
        };
        let target = match config {
            None => Some(None),
            Some("Debug") => Some(Some("Debug")),
            Some("Release") => Some(Some("Release")),
            Some(_) => None,
        };
        let Some(target) = target else {
            continue;
        };
        let normalized = normalize_value(
            FIELD_DEFS
                .iter()
                .find(|def| def.id == key.as_str())
                .map(|def| def.msbuild_property)
                .unwrap_or(property),
            value,
        );
        if let Some((_, list)) = grouped.iter_mut().find(|(t, _)| *t == target) {
            list.push((property, normalized));
        }
    }

    let mut out = xml.to_string();
    for (target, list) in grouped {
        if list.is_empty() {
            continue;
        }
        let has_group = {
            let document = roxmltree::Document::parse(&out)
                .map_err(|err| format!("El archivo de proyecto no contiene XML válido: {err}"))?;
            find_property_group(&document, target).is_some()
        };
        if has_group {
            for (property, value) in list {
                out = set_in_existing_group(&out, target, property, &value)?;
            }
        } else {
            out = create_group_with_properties(&out, target, &list)?;
        }
    }
    Ok(out)
}

fn find_property_group<'a, 'input>(
    document: &'a roxmltree::Document<'input>,
    target: Option<&str>,
) -> Option<roxmltree::Node<'a, 'input>> {
    let root = document.root_element();
    root.children().filter(|node| node.is_element()).find(|node| {
        if !node.tag_name().name().eq_ignore_ascii_case("PropertyGroup") {
            return false;
        }
        let condition = node.attribute("Condition").unwrap_or("").trim();
        match target {
            None => condition.is_empty(),
            Some(config) => condition_config(condition) == Some(config),
        }
    })
}

fn xml_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn newline_of(xml: &str) -> &'static str {
    if xml.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    }
}

fn line_start(text: &str, pos: usize) -> usize {
    text[..pos].rfind('\n').map(|idx| idx + 1).unwrap_or(0)
}

fn indentation_at(text: &str, pos: usize) -> String {
    let start = line_start(text, pos);
    let prefix = &text[start..pos];
    if prefix.chars().all(|ch| ch == ' ' || ch == '\t') {
        prefix.to_string()
    } else {
        String::new()
    }
}

fn set_in_existing_group(
    xml: &str,
    target: Option<&str>,
    property: &str,
    value: &str,
) -> Result<String, String> {
    let document = roxmltree::Document::parse(xml)
        .map_err(|err| format!("El archivo de proyecto no contiene XML válido: {err}"))?;
    let group = find_property_group(&document, target)
        .ok_or_else(|| "No se encontró el grupo de propiedades del proyecto".to_string())?;
    let existing = group.children().find(|node| {
        node.is_element() && node.tag_name().name().eq_ignore_ascii_case(property)
    });
    if let Some(node) = existing {
        let range = node.range();
        let slice = &xml[range.clone()];
        let open_end = slice
            .find('>')
            .ok_or_else(|| "Elemento XML sin cierre de etiqueta".to_string())?;
        let self_closing = slice[..open_end].trim_end().ends_with('/');
        let tag = node.tag_name().name();
        let replacement = if self_closing {
            format!(
                "<{tag}>{}</{tag}>",
                xml_escape(value)
            )
        } else {
            let close_start = slice
                .rfind("</")
                .ok_or_else(|| "Elemento XML sin etiqueta de cierre".to_string())?;
            format!(
                "{}{}{}",
                &slice[..=open_end],
                xml_escape(value),
                &slice[close_start..]
            )
        };
        let mut out = String::with_capacity(xml.len() + replacement.len());
        out.push_str(&xml[..range.start]);
        out.push_str(&replacement);
        out.push_str(&xml[range.end..]);
        return Ok(out);
    }

    let group_range = group.range();
    let group_slice = &xml[group_range.clone()];
    let close_rel = group_slice
        .rfind("</PropertyGroup")
        .ok_or_else(|| "Grupo de propiedades sin etiqueta de cierre".to_string())?;
    let close_pos = group_range.start + close_rel;
    let group_indent = indentation_at(xml, group_range.start);
    let child_indent = group
        .children()
        .find(|node| node.is_element())
        .map(|node| indentation_at(xml, node.range().start))
        .filter(|indent| !indent.is_empty())
        .unwrap_or_else(|| format!("{group_indent}  "));
    let newline = newline_of(xml);
    let element = format!("<{property}>{}</{property}>", xml_escape(value));
    let line_start_pos = line_start(xml, close_pos);
    let before_close = &xml[line_start_pos..close_pos];
    let mut out = String::with_capacity(xml.len() + element.len() + newline.len() * 2);
    if before_close.chars().all(|ch| ch == ' ' || ch == '\t') {
        out.push_str(&xml[..line_start_pos]);
        out.push_str(&child_indent);
        out.push_str(&element);
        out.push_str(newline);
        out.push_str(&xml[line_start_pos..]);
    } else {
        out.push_str(&xml[..close_pos]);
        out.push_str(newline);
        out.push_str(&child_indent);
        out.push_str(&element);
        out.push_str(newline);
        out.push_str(&xml[close_pos..]);
    }
    Ok(out)
}

fn create_group_with_properties(
    xml: &str,
    target: Option<&str>,
    properties: &[(&str, String)],
) -> Result<String, String> {
    let document = roxmltree::Document::parse(xml)
        .map_err(|err| format!("El archivo de proyecto no contiene XML válido: {err}"))?;
    let root = document.root_element();
    let root_slice = &xml[root.range()];
    let root_tag = root.tag_name().name();
    let closing = format!("</{root_tag}");
    let close_rel = root_slice
        .rfind(&closing)
        .ok_or_else(|| "El proyecto no tiene etiqueta de cierre".to_string())?;
    let close_pos = root.range().start + close_rel;
    let newline = newline_of(xml);
    let project_indent = indentation_at(xml, root.range().start);
    let group_indent = root
        .children()
        .find(|node| node.is_element())
        .map(|node| indentation_at(xml, node.range().start))
        .filter(|indent| !indent.is_empty())
        .unwrap_or_else(|| format!("{project_indent}  "));
    let child_indent = format!("{group_indent}  ");
    let open_tag = match target {
        Some(config) => format!(
            "<PropertyGroup Condition=\"'$(Configuration)'=='{config}'\">"
        ),
        None => "<PropertyGroup>".to_string(),
    };
    let mut block = String::new();
    block.push_str(&group_indent);
    block.push_str(&open_tag);
    block.push_str(newline);
    for (property, value) in properties {
        block.push_str(&child_indent);
        block.push('<');
        block.push_str(property);
        block.push('>');
        block.push_str(&xml_escape(value));
        block.push_str("</");
        block.push_str(property);
        block.push('>');
        block.push_str(newline);
    }
    block.push_str(&group_indent);
    block.push_str("</PropertyGroup>");
    block.push_str(newline);

    let line_start_pos = line_start(xml, close_pos);
    let before_close = &xml[line_start_pos..close_pos];
    let mut out = String::with_capacity(xml.len() + block.len());
    if before_close.chars().all(|ch| ch == ' ' || ch == '\t') {
        out.push_str(&xml[..line_start_pos]);
        out.push_str(&block);
        out.push_str(&xml[line_start_pos..]);
    } else {
        out.push_str(&xml[..close_pos]);
        out.push_str(newline);
        out.push_str(&block);
        out.push_str(&xml[close_pos..]);
    }
    Ok(out)
}

/// Guarda los cambios pendientes en el `.csproj` de forma atómica.
pub fn save_project_properties(properties: &mut ProjectProperties) -> Result<(), String> {
    if let Some(err) = &properties.error {
        return Err(err.clone());
    }
    let mut normalized_values: Vec<(usize, String)> = Vec::new();
    let mut edits: Vec<(String, String)> = Vec::new();
    for (index, field) in properties.fields.iter().enumerate() {
        if !field.editable || field.value == field.original {
            continue;
        }
        let normalized = normalize_value(field.def.msbuild_property, &field.value);
        if normalized != field.original {
            edits.push((field.def.id.to_string(), normalized.clone()));
        }
        normalized_values.push((index, normalized));
    }
    if edits.is_empty() {
        for (index, normalized) in normalized_values {
            let field = &mut properties.fields[index];
            field.value = normalized.clone();
            field.original = normalized;
        }
        return Ok(());
    }
    let new_xml = apply_edits(&properties.xml, &edits)?;
    roxmltree::Document::parse(&new_xml)
        .map_err(|err| format!("El XML resultante no es válido: {err}"))?;
    write_atomic(&properties.path, &new_xml)
        .map_err(|err| format!("No se pudo guardar el archivo de proyecto: {err}"))?;
    properties.xml = new_xml;
    for (index, normalized) in normalized_values {
        let field = &mut properties.fields[index];
        field.value = normalized.clone();
        field.original = normalized;
    }
    Ok(())
}

fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let parent = path.parent().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "la ruta no tiene carpeta")
    })?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("proyecto.csproj");
    let temp = parent.join(format!(".{file_name}.{}.tmp", std::process::id()));
    let result = (|| -> io::Result<()> {
        let mut file = File::create(&temp)?;
        file.write_all(content.as_bytes())?;
        let _ = file.sync_all();
        drop(file);
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solution::ProjectKind;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir() -> PathBuf {
        let id = COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = std::env::temp_dir().join(format!(
            "vcs_properties_test_{}_{}",
            std::process::id(),
            id
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn project_info(path: &Path, name: &str) -> ProjectInfo {
        ProjectInfo {
            name: name.to_string(),
            path: path.to_path_buf(),
            relative_path: format!("{name}.csproj"),
            kind: ProjectKind::Console,
            target_frameworks: vec!["net10.0".to_string()],
            output_type: "Exe".to_string(),
            use_maui: false,
            is_executable: true,
            packages: Vec::new(),
            project_refs: Vec::new(),
            directory: path.parent().unwrap().to_path_buf(),
        }
    }

    fn load_xml(xml: &str, name: &str) -> (PathBuf, ProjectProperties) {
        let dir = temp_dir();
        let path = dir.join(format!("{name}.csproj"));
        std::fs::write(&path, xml).unwrap();
        let project = project_info(&path, name);
        let props = load_project_properties(&project);
        (dir, props)
    }

    fn field_value<'a>(props: &'a ProjectProperties, id: &str) -> &'a str {
        props
            .fields
            .iter()
            .find(|field| field.def.id == id)
            .map(|field| field.value.as_str())
            .unwrap()
    }

    #[test]
    fn reads_values_and_defaults_from_csproj() {
        let xml = r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Library</OutputType>
    <TargetFramework>net8.0</TargetFramework>
    <AssemblyName>MiLibreria</AssemblyName>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
    <PlatformTarget>x64</PlatformTarget>
  </PropertyGroup>
  <PropertyGroup Condition="'$(Configuration)'=='Debug'">
    <DefineConstants>DEBUG;TRACE</DefineConstants>
  </PropertyGroup>
  <PropertyGroup Condition="'$(Configuration)'=='Release'">
    <DefineConstants>RELEASE;TRACE</DefineConstants>
  </PropertyGroup>
</Project>"#;
        let (_dir, props) = load_xml(xml, "MiLibreria");
        assert!(props.error.is_none());
        assert_eq!(field_value(&props, "OutputType"), "Library");
        assert_eq!(field_value(&props, "TargetFramework"), "net8.0");
        assert_eq!(field_value(&props, "AssemblyName"), "MiLibreria");
        assert_eq!(field_value(&props, "RootNamespace"), "MiLibreria");
        assert_eq!(field_value(&props, "DefineConstants@Debug"), "DEBUG;TRACE");
        assert_eq!(
            field_value(&props, "DefineConstants@Release"),
            "RELEASE;TRACE"
        );
        assert_eq!(field_value(&props, "PlatformTarget"), "x64");
        assert_eq!(field_value(&props, "AllowUnsafeBlocks"), "true");
        assert_eq!(field_value(&props, "DebugType"), "portable");
        assert_eq!(field_value(&props, "WarningLevel"), "4");
        assert_eq!(field_value(&props, "PackageId"), "MiLibreria");
        assert_eq!(field_value(&props, "VersionPrefix"), "1.0.0");
        assert_eq!(field_value(&props, "EnableNETAnalyzers"), "true");
        assert!(!props.is_dirty());
    }

    #[test]
    fn defaults_come_from_project_when_properties_are_missing() {
        let xml = r#"<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <ImplicitUsings>enable</ImplicitUsings>
  </PropertyGroup>
</Project>"#;
        let (_dir, props) = load_xml(xml, "Demo");
        assert_eq!(field_value(&props, "OutputType"), "Exe");
        assert_eq!(field_value(&props, "TargetFramework"), "net10.0");
        assert_eq!(field_value(&props, "AssemblyName"), "Demo");
        assert_eq!(field_value(&props, "RootNamespace"), "Demo");
        assert_eq!(field_value(&props, "PackageId"), "Demo");
        assert_eq!(field_value(&props, "StartupObject"), "");
        assert_eq!(field_value(&props, "DefineConstants@Debug"), "");
    }

    #[test]
    fn pages_expose_categories_sections_and_search() {
        let xml = r#"<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><TargetFramework>net10.0</TargetFramework></PropertyGroup></Project>"#;
        let (_dir, props) = load_xml(xml, "App");
        let pages = pages_for(&props);
        assert_eq!(pages.len(), 5);
        assert_eq!(pages[0].id, DEFAULT_PAGE);
        assert_eq!(pages[0].category, Some("Aplicación"));
        assert_eq!(pages[0].title, "General");
        assert_eq!(pages[4].id, "code_analysis");
        assert_eq!(pages[4].category, None);

        let all = filter_tree(&pages, "");
        assert_eq!(all.len(), 5);
        let by_property = filter_tree(&pages, "assemblyname");
        assert_eq!(by_property.len(), 1);
        assert_eq!(by_property[0].id, "app_general");
        let by_category = filter_tree(&pages, "COMPILACION");
        assert!(by_category.iter().any(|page| page.id == "build_general"));
        assert!(by_category.iter().any(|page| page.id == "build_warnings"));
        // La etiqueta «Aplicar estilo de código en la compilación» también coincide.
        assert_eq!(by_category.len(), 3);
        let by_package = filter_tree(&pages, "paquete");
        assert_eq!(by_package.len(), 1);
        assert_eq!(by_package[0].id, "package_general");
        let by_accentless_page = filter_tree(&pages, "analisis");
        assert_eq!(by_accentless_page.len(), 1);
        assert_eq!(by_accentless_page[0].id, "code_analysis");
        let by_label = filter_tree(&pages, "advertencias como errores");
        assert_eq!(by_label.len(), 1);
        assert_eq!(by_label[0].id, "build_warnings");
        assert!(filter_tree(&pages, "zzzz").is_empty());
    }

    #[test]
    fn apply_edits_replaces_inserts_and_keeps_comments_and_indentation() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\r\n  <!-- comentario importante -->\r\n  <PropertyGroup>\r\n    <!-- otro comentario -->\r\n    <TargetFramework>net10.0</TargetFramework>\r\n    <AssemblyName>Viejo</AssemblyName>\r\n  </PropertyGroup>\r\n</Project>\r\n";
        let edits = vec![
            ("AssemblyName".to_string(), "Nuevo".to_string()),
            ("RootNamespace".to_string(), "Nuevo.Espacio".to_string()),
        ];
        let updated = apply_edits(xml, &edits).unwrap();
        assert!(updated.contains("<!-- comentario importante -->"));
        assert!(updated.contains("<!-- otro comentario -->"));
        assert!(updated.contains("<AssemblyName>Nuevo</AssemblyName>"));
        assert!(updated.contains("    <RootNamespace>Nuevo.Espacio</RootNamespace>\r\n"));
        assert!(updated.contains("\r\n"));
        assert!(!updated.contains("Viejo"));
        assert!(roxmltree::Document::parse(&updated).is_ok());
    }

    #[test]
    fn apply_edits_creates_property_group_when_missing() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n</Project>\n";
        let edits = vec![("AssemblyName".to_string(), "A&B".to_string())];
        let updated = apply_edits(xml, &edits).unwrap();
        assert!(updated.contains("  <PropertyGroup>\n"));
        assert!(updated.contains("    <AssemblyName>A&amp;B</AssemblyName>\n"));
        assert!(roxmltree::Document::parse(&updated).is_ok());
    }

    #[test]
    fn define_constants_are_saved_per_configuration() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <OutputType>Exe</OutputType>\n  </PropertyGroup>\n  <PropertyGroup Condition=\"'$(Configuration)'=='Debug'\">\n    <DefineConstants>DEBUG;TRACE</DefineConstants>\n  </PropertyGroup>\n</Project>\n";
        let edits = vec![
            (
                "DefineConstants@Debug".to_string(),
                "DEBUG; TRACE ; MI_SIMBOLO".to_string(),
            ),
            (
                "DefineConstants@Release".to_string(),
                "RELEASE; TRACE".to_string(),
            ),
        ];
        let updated = apply_edits(xml, &edits).unwrap();
        assert!(updated.contains("<DefineConstants>DEBUG;TRACE;MI_SIMBOLO</DefineConstants>"));
        assert!(updated.contains(
            "<PropertyGroup Condition=\"'$(Configuration)'=='Release'\">"
        ));
        assert!(updated.contains("<DefineConstants>RELEASE;TRACE</DefineConstants>"));
        assert_eq!(
            updated
                .matches("<PropertyGroup Condition=\"'$(Configuration)'=='Debug'\">")
                .count(),
            1
        );
        assert!(roxmltree::Document::parse(&updated).is_ok());
    }

    #[test]
    fn save_updates_file_only_for_changed_fields_and_keeps_comments() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <!-- conservar -->\n  <PropertyGroup>\n    <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";
        let (_dir, mut props) = load_xml(xml, "App");
        save_project_properties(&mut props).unwrap();
        assert_eq!(props.xml, xml);
        assert!(props.xml.contains("<!-- conservar -->"));

        let field = props
            .fields
            .iter_mut()
            .find(|field| field.def.id == "AssemblyName")
            .unwrap();
        field.value = "NuevoNombre".to_string();
        assert!(props.is_dirty());
        save_project_properties(&mut props).unwrap();
        assert!(!props.is_dirty());
        let written = std::fs::read_to_string(&props.path).unwrap();
        assert!(written.contains("<AssemblyName>NuevoNombre</AssemblyName>"));
        assert!(written.contains("<!-- conservar -->"));
        assert!(written.contains("    <TargetFramework>net10.0</TargetFramework>"));
        assert!(!written.as_bytes().starts_with(&[0xEF, 0xBB, 0xBF]));
        assert_eq!(field_value(&props, "AssemblyName"), "NuevoNombre");

        // Guardar de nuevo sin cambios no modifica el archivo.
        save_project_properties(&mut props).unwrap();
        assert_eq!(std::fs::read_to_string(&props.path).unwrap(), written);
    }

    #[test]
    fn unchanged_missing_property_is_not_created() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";
        let (_dir, mut props) = load_xml(xml, "App");
        // Cambiar y volver al valor mostrado no debe dejar cambios.
        let field = props
            .fields
            .iter_mut()
            .find(|field| field.def.id == "RootNamespace")
            .unwrap();
        field.value = "Otro".to_string();
        field.value = "App".to_string();
        save_project_properties(&mut props).unwrap();
        assert!(!props.xml.contains("RootNamespace"));
        assert_eq!(std::fs::read_to_string(&props.path).unwrap(), xml);
    }

    #[test]
    fn invalid_xml_reports_error_and_blocks_save() {
        let xml = "<Project><PropertyGroup>";
        let (_dir, mut props) = load_xml(xml, "Roto");
        assert!(props.error.is_some());
        assert!(!props.is_dirty());
        assert!(props.fields.iter().all(|field| !field.editable));
        assert!(save_project_properties(&mut props).is_err());
        assert_eq!(std::fs::read_to_string(&props.path).unwrap(), xml);
    }

    #[test]
    fn write_error_leaves_original_file_untouched() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";
        let (dir, mut props) = load_xml(xml, "App");
        let original_path = props.path.clone();
        // Ruta con carpeta inexistente: la escritura debe fallar.
        props.path = dir.join("no_existe").join("App.csproj");
        let field = props
            .fields
            .iter_mut()
            .find(|field| field.def.id == "AssemblyName")
            .unwrap();
        field.value = "Cambio".to_string();
        let err = save_project_properties(&mut props).unwrap_err();
        assert!(err.contains("No se pudo guardar"));
        assert_eq!(std::fs::read_to_string(&original_path).unwrap(), xml);
        assert!(!props.path.exists());
        assert!(props.is_dirty());
    }

    #[test]
    fn list_values_are_normalized_and_xml_escaped() {
        let xml = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <TargetFramework>net10.0</TargetFramework>\n  </PropertyGroup>\n</Project>\n";
        let (_dir, mut props) = load_xml(xml, "App");
        for field in &mut props.fields {
            if field.def.id == "Authors" {
                field.value = "Ana ; Luis ;  ".to_string();
            }
            if field.def.id == "AssemblyName" {
                field.value = "A&B".to_string();
            }
        }
        save_project_properties(&mut props).unwrap();
        let written = std::fs::read_to_string(&props.path).unwrap();
        assert!(written.contains("<Authors>Ana;Luis</Authors>"));
        assert!(written.contains("<AssemblyName>A&amp;B</AssemblyName>"));
        assert!(roxmltree::Document::parse(&written).is_ok());
    }
}
