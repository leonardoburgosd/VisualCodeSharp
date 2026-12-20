//! Solution/project discovery and the solution explorer tree model.
//!
//! The model is built directly from `.sln`, `.slnx` and `.csproj` files so the
//! explorer is available immediately, even before the Roslyn sidecar finishes.


#![allow(dead_code)]

use std::collections::HashSet;

use std::path::{Path, PathBuf};


use crate::icons::Icon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub enum ProjectKind {
    Console,
    Library,
    WebApi,
    Blazor,
    Razor,
    Maui,
    WinForms,
    Wpf,
    Other,
}

impl ProjectKind {
    pub fn label(self) -> &'static str {
        match self {
            ProjectKind::Console => "Aplicación de consola",
            ProjectKind::Library => "Biblioteca de clases",
            ProjectKind::WebApi => "ASP.NET Core",
            ProjectKind::Blazor => "Blazor",
            ProjectKind::Razor => "Razor",
            ProjectKind::Maui => ".NET MAUI",
            ProjectKind::WinForms => "Windows Forms",
            ProjectKind::Wpf => "WPF",
            ProjectKind::Other => "Proyecto",
        }
    }
}

#[derive(Clone, Debug)]

pub struct PackageRef {
    pub id: String,
    pub version: Option<String>,
}

#[derive(Clone, Debug)]

pub struct ProjectInfo {
    pub name: String,
    pub path: PathBuf,
    pub relative_path: String,
    pub kind: ProjectKind,
    pub target_frameworks: Vec<String>,
    pub output_type: String,
    pub use_maui: bool,
    pub is_executable: bool,
    pub packages: Vec<PackageRef>,
    pub project_refs: Vec<String>,
    pub directory: PathBuf,
}

impl ProjectInfo {
    pub fn icon(&self) -> Icon {
        Icon::Project
    }

    pub fn target_label(&self) -> String {
        if self.target_frameworks.is_empty() {
            "—".into()
        } else {
            self.target_frameworks.join("; ")
        }
    }

    pub fn is_android_capable(&self) -> bool {
        self.use_maui
            && self
                .target_frameworks
                .iter()
                .any(|tfm| tfm.to_lowercase().contains("android"))
    }
}

#[derive(Clone, Debug)]

pub struct SolutionInfo {
    pub name: String,
    pub path: Option<PathBuf>,
    pub root: PathBuf,
    pub projects: Vec<ProjectInfo>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub enum NodeKind {
    Solution,
    Project,
    Folder,
    File,
    Virtual,
}

#[derive(Clone, Debug)]

pub struct ExplorerNode {
    pub id: String,
    pub label: String,
    pub path: Option<PathBuf>,
    pub icon: Icon,
    pub kind: NodeKind,
    pub children: Vec<ExplorerNode>,
    pub badge: Option<String>,
    pub warning: Option<String>,
}

impl ExplorerNode {
    pub fn is_container(&self) -> bool {
        matches!(
            self.kind,
            NodeKind::Solution | NodeKind::Project | NodeKind::Folder | NodeKind::Virtual
        )
    }

    fn virtual_node(
        id: String,
        label: impl Into<String>,
        icon: Icon,
        children: Vec<ExplorerNode>,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            path: None,
            icon,
            kind: NodeKind::Virtual,
            children,
            badge: None,
            warning: None,
        }
    }
}

impl SolutionInfo {
    pub fn discover(path: &Path) -> Option<Self> {
        let path = normalize(path);
        if path.is_file() {
            let ext = extension(&path);
            match ext.as_str() {
                "sln" | "slnx" => return parse_solution_file(&path),
                "csproj" => {
                    let root = path.parent()?.to_path_buf();
                    return single_project(&path, root);
                }
                _ => {
                    let root = path.parent()?.to_path_buf();
                    return discover_in_dir(&root);
                }
            }
        }
        if path.is_dir() {
            return discover_in_dir(&path);
        }
        None
    }

    pub fn startup_project(&self) -> Option<&ProjectInfo> {
        self.projects
            .iter()
            .find(|project| project.is_executable)
            .or_else(|| self.projects.first())
    }

    pub fn project_by_path(&self, path: &Path) -> Option<&ProjectInfo> {
        let key = path_key(path);
        self.projects
            .iter()
            .find(|project| path_key(&project.path) == key)
    }
}

fn discover_in_dir(dir: &Path) -> Option<SolutionInfo> {
    if let Some(solution) = find_solution_in_dir(dir) {
        return parse_solution_file(&solution);
    }
    if let Some(project) = find_project_recursive(dir, 4) {
        return single_project(&project, dir.to_path_buf());
    }
    None
}

fn find_solution_in_dir(dir: &Path) -> Option<PathBuf> {
    let mut solutions = Vec::new();
    let read_dir = std::fs::read_dir(dir).ok()?;
    for entry in read_dir.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = extension(&path);
        if ext == "sln" || ext == "slnx" {
            solutions.push(path);
        }
    }
    solutions.sort_by(|a, b| {
        let a_sln = extension(a) == "sln";
        let b_sln = extension(b) == "sln";
        b_sln
            .cmp(&a_sln)
            .then_with(|| a.file_name().cmp(&b.file_name()))
    });
    solutions.into_iter().next()
}

fn find_project_recursive(dir: &Path, max_depth: usize) -> Option<PathBuf> {
    let mut found = Vec::new();
    collect_projects(dir, 0, max_depth, &mut found);
    found.sort_by(|a, b| {
        a.components()
            .count()
            .cmp(&b.components().count())
            .then_with(|| a.file_name().cmp(&b.file_name()))
    });
    found.into_iter().next()
}

fn collect_projects(dir: &Path, depth: usize, max_depth: usize, found: &mut Vec<PathBuf>) {
    if depth > max_depth {
        return;
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if is_ignored_name(&name) {
            continue;
        }
        if path.is_dir() {
            collect_projects(&path, depth + 1, max_depth, found);
        } else if extension(&path) == "csproj" {
            found.push(path);
        }
    }
}

fn single_project(project_path: &Path, root: PathBuf) -> Option<SolutionInfo> {
    let project = parse_project(project_path, &root)?;
    let name = project.name.clone();
    Some(SolutionInfo {
        name,
        path: None,
        root,
        projects: vec![project],
    })
}

fn parse_solution_file(path: &Path) -> Option<SolutionInfo> {
    let text = std::fs::read_to_string(path).ok()?;
    let root = path.parent()?.to_path_buf();
    let name = path
        .file_stem()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "Solución".into());
    let ext = extension(path);
    let project_paths = if ext == "slnx" {
        parse_slnx(&text, &root)
    } else {
        parse_sln(&text, &root)
    };

    let mut projects = Vec::new();
    let mut seen = HashSet::new();
    for project_path in project_paths {
        let key = path_key(&project_path);
        if !seen.insert(key) {
            continue;
        }
        if let Some(project) = parse_project(&project_path, &root) {
            projects.push(project);
        }
    }

    if projects.is_empty() {
        if let Some(project_path) = find_project_recursive(&root, 4) {
            if let Some(project) = parse_project(&project_path, &root) {
                projects.push(project);
            }
        }
    }

    if projects.is_empty() {
        return None;
    }

    Some(SolutionInfo {
        name,
        path: Some(path.to_path_buf()),
        root,
        projects,
    })
}

/// Extrae las rutas relativas de los `.csproj` de un archivo `.sln`.
///
/// Cada entrada tiene el formato
/// `Project("{GUID}") = "Nombre", "ruta\al\proyecto.csproj", "{GUID}"`:
/// tras separar por comillas, el nombre es el segundo campo y la ruta el
/// tercero. Antes se tomaba el nombre (campo 2) y por eso no se encontraba
/// ningún proyecto y solo aparecía uno por la búsqueda recursiva de respaldo.
fn sln_csproj_entries(text: &str) -> Vec<String> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut result = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with("Project(") || !trimmed.contains(".csproj") {
            continue;
        }
        let quoted: Vec<&str> = trimmed.split('"').skip(1).step_by(2).collect();
        let Some(relative) = quoted.get(2) else {
            continue;
        };
        let relative = relative.trim();
        if relative.is_empty() {
            continue;
        }
        result.push(relative.replace('\\', "/"));
    }
    result
}

fn parse_sln(text: &str, root: &Path) -> Vec<PathBuf> {
    let mut result = Vec::new();
    for relative in sln_csproj_entries(text) {
        let path = root.join(relative);
        if path.is_file() {
            result.push(normalize(&path));
        }
    }
    result
}

fn parse_slnx(text: &str, root: &Path) -> Vec<PathBuf> {
    let Ok(document) = roxmltree::Document::parse(text) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for node in document.descendants().filter(|node| node.is_element()) {
        if !node.tag_name().name().eq_ignore_ascii_case("Project") {
            continue;
        }
        let Some(path) = node.attribute("Path") else {
            continue;
        };
        let path = root.join(path.replace('\\', "/"));
        if path.is_file() {
            result.push(normalize(&path));
        }
    }
    result
}

fn parse_project(path: &Path, root: &Path) -> Option<ProjectInfo> {
    let text = std::fs::read_to_string(path).ok()?;
    let directory = path.parent()?.to_path_buf();
    let name = path
        .file_stem()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "Proyecto".into());
    let relative_path = path
        .strip_prefix(root)
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.to_string_lossy().to_string());

    let mut target_frameworks = Vec::new();
    let mut output_type = String::new();
    let mut use_maui = false;
    let mut use_wpf = false;
    let mut use_winforms = false;
    let mut sdk = String::new();
    let mut packages = Vec::new();
    let mut project_refs = Vec::new();

    if let Ok(document) = roxmltree::Document::parse(&text) {
        let project = document.root_element();
        if let Some(value) = project.attribute("Sdk") {
            sdk = value.to_string();
        }
        for node in project.descendants().filter(|node| node.is_element()) {
            let tag = node.tag_name().name().to_ascii_lowercase();
            match tag.as_str() {
                "sdk" => {
                    if let Some(name) = node.attribute("Name") {
                        sdk.push(';');
                        sdk.push_str(name);
                    }
                }
                "targetframework" => {
                    if let Some(value) = node.text().map(str::trim).filter(|v| !v.is_empty()) {
                        target_frameworks.push(value.to_string());
                    }
                }
                "targetframeworks" => {
                    if let Some(value) = node.text() {
                        for tfm in value.split(';') {
                            let tfm = tfm.trim();
                            if !tfm.is_empty() {
                                target_frameworks.push(tfm.to_string());
                            }
                        }
                    }
                }
                "outputtype" => {
                    if let Some(value) = node.text() {
                        output_type = value.trim().to_string();
                    }
                }
                "usemaui" => use_maui = truthy(node.text()),
                "usewpf" => use_wpf = truthy(node.text()),
                "usewindowsforms" => use_winforms = truthy(node.text()),
                "packagereference" => {
                    let id = node
                        .attribute("Include")
                        .or_else(|| node.attribute("Update"))
                        .map(str::trim)
                        .filter(|id| !id.is_empty());
                    if let Some(id) = id {
                        let version = node
                            .attribute("Version")
                            .map(str::trim)
                            .filter(|version| !version.is_empty())
                            .map(str::to_string)
                            .or_else(|| {
                                node.children()
                                    .find(|child| {
                                        child.is_element()
                                            && child.tag_name().name().eq_ignore_ascii_case("Version")
                                    })
                                    .and_then(|child| child.text())
                                    .map(str::trim)
                                    .filter(|version| !version.is_empty())
                                    .map(str::to_string)
                            });
                        packages.push(PackageRef {
                            id: id.to_string(),
                            version,
                        });
                    }
                }
                "projectreference" => {
                    if let Some(include) = node.attribute("Include") {
                        if let Some(name) = Path::new(include).file_stem() {
                            project_refs.push(name.to_string_lossy().to_string());
                        }
                    }
                }
                _ => {}
            }
        }
    } else {
        // Tolerant fallback for unusual project files.
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("<TargetFramework>") {
                target_frameworks.push(rest.trim_end_matches("</TargetFramework>").trim().to_string());
            } else if let Some(rest) = line.strip_prefix("<OutputType>") {
                output_type = rest.trim_end_matches("</OutputType>").trim().to_string();
            } else if line.contains("UseMaui>true") {
                use_maui = true;
            }
        }
    }

    target_frameworks.sort();
    target_frameworks.dedup();
    packages.sort_by(|a, b| a.id.to_lowercase().cmp(&b.id.to_lowercase()));
    packages.dedup_by(|a, b| a.id.eq_ignore_ascii_case(&b.id));
    project_refs.sort();
    project_refs.dedup();

    let output_lower = output_type.to_lowercase();
    let sdk_lower = sdk.to_lowercase();
    let has_razor = directory_has_extension(&directory, &["razor", "cshtml"], 4);
    let kind = if use_maui {
        ProjectKind::Maui
    } else if sdk_lower.contains("blazor") || (has_razor && sdk_lower.contains("web")) {
        ProjectKind::Blazor
    } else if sdk_lower.contains(".web") || sdk_lower.contains("webapi") {
        ProjectKind::WebApi
    } else if use_wpf {
        ProjectKind::Wpf
    } else if use_winforms {
        ProjectKind::WinForms
    } else if output_lower == "exe" || output_lower == "winexe" {
        ProjectKind::Console
    } else if has_razor || sdk_lower.contains("razor") {
        ProjectKind::Razor
    } else if output_lower.is_empty() && sdk_lower.is_empty() {
        ProjectKind::Other
    } else {
        ProjectKind::Library
    };

    let is_executable = use_maui
        || matches!(
            kind,
            ProjectKind::Console
                | ProjectKind::WebApi
                | ProjectKind::Blazor
                | ProjectKind::WinForms
                | ProjectKind::Wpf
        )
        || output_lower == "exe"
        || output_lower == "winexe";

    Some(ProjectInfo {
        name,
        path: normalize(path),
        relative_path,
        kind,
        target_frameworks,
        output_type,
        use_maui,
        is_executable,
        packages,
        project_refs,
        directory,
    })
}

fn truthy(text: Option<&str>) -> bool {
    text.map(|value| {
        let value = value.trim().to_lowercase();
        value == "true" || value == "1" || value == "yes"
    })
    .unwrap_or(false)
}

fn directory_has_extension(dir: &Path, extensions: &[&str], max_depth: usize) -> bool {
    fn walk(dir: &Path, extensions: &[&str], depth: usize, max_depth: usize) -> bool {
        if depth > max_depth {
            return false;
        }
        let Ok(read_dir) = std::fs::read_dir(dir) else {
            return false;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if is_ignored_name(&name) {
                continue;
            }
            if path.is_dir() {
                if walk(&path, extensions, depth + 1, max_depth) {
                    return true;
                }
            } else if extensions
                .iter()
                .any(|ext| extension(&path).eq_ignore_ascii_case(ext))
            {
                return true;
            }
        }
        false
    }
    walk(dir, extensions, 0, max_depth)
}

// ------------------------------------------------------------------ explorer tree


pub fn build_solution_tree(solution: &SolutionInfo) -> Vec<ExplorerNode> {
    let solution_id = solution
        .path
        .as_deref()
        .map(path_key)
        .unwrap_or_else(|| format!("sol:{}", solution.name));
    let children = solution
        .projects
        .iter()
        .map(build_project_node)
        .collect::<Vec<_>>();
    vec![ExplorerNode {
        id: solution_id,
        label: format!("Solución '{}'", solution.name),
        path: solution.path.clone(),
        icon: Icon::Solution,
        kind: NodeKind::Solution,
        children,
        badge: None,
        warning: None,
    }]
}

fn build_project_node(project: &ProjectInfo) -> ExplorerNode {
    let mut children = Vec::new();

    let connected = ExplorerNode::virtual_node(
        format!("connected:{}", path_key(&project.path)),
        "Connected Services",
        Icon::Connected,
        Vec::new(),
    );
    children.push(connected);

    let mut package_nodes = project
        .packages
        .iter()
        .map(|package| ExplorerNode {
            id: format!("pkg:{}:{}", path_key(&project.path), package.id),
            label: package.id.clone(),
            path: None,
            icon: Icon::Package,
            kind: NodeKind::Virtual,
            children: Vec::new(),
            badge: package.version.clone(),
            warning: None,
        })
        .collect::<Vec<_>>();
    package_nodes.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));

    let framework_nodes = project
        .target_frameworks
        .iter()
        .map(|tfm| ExplorerNode {
            id: format!("tfm:{}:{}", path_key(&project.path), tfm),
            label: tfm.clone(),
            path: None,
            icon: Icon::Framework,
            kind: NodeKind::Virtual,
            children: Vec::new(),
            badge: None,
            warning: None,
        })
        .collect::<Vec<_>>();

    let reference_nodes = project
        .project_refs
        .iter()
        .map(|reference| ExplorerNode {
            id: format!("ref:{}:{}", path_key(&project.path), reference),
            label: reference.clone(),
            path: None,
            icon: Icon::Reference,
            kind: NodeKind::Virtual,
            children: Vec::new(),
            badge: None,
            warning: None,
        })
        .collect::<Vec<_>>();

    let analyzer = ExplorerNode::virtual_node(
        format!("analyzers:{}", path_key(&project.path)),
        "Analizadores",
        Icon::Analyzer,
        Vec::new(),
    );

    let dependencies = ExplorerNode::virtual_node(
        format!("deps:{}", path_key(&project.path)),
        "Dependencias",
        Icon::Dependencies,
        vec![
            ExplorerNode::virtual_node(
                format!("pkgs:{}", path_key(&project.path)),
                "Paquetes",
                Icon::Package,
                package_nodes,
            ),
            ExplorerNode::virtual_node(
                format!("frameworks:{}", path_key(&project.path)),
                "Marcos",
                Icon::Framework,
                framework_nodes,
            ),
            ExplorerNode::virtual_node(
                format!("refs:{}", path_key(&project.path)),
                "Proyectos",
                Icon::Reference,
                reference_nodes,
            ),
            analyzer,
        ],
    );
    children.push(dependencies);

    let properties = build_properties_node(project);
    children.push(properties);

    let mut files = build_directory_children(&project.directory, 0, Some(&project.path));
    // Properties already has its dedicated VS-like node above.
    files.retain(|node| {
        !(node.kind == NodeKind::Folder && node.label.eq_ignore_ascii_case("Properties"))
    });
    children.append(&mut files);

    ExplorerNode {
        id: format!("project:{}", path_key(&project.path)),
        label: project.name.clone(),
        path: Some(project.path.clone()),
        icon: project.icon(),
        kind: NodeKind::Project,
        children,
        badge: None,
        warning: None,
    }
}

fn build_properties_node(project: &ProjectInfo) -> ExplorerNode {
    let directory = project.directory.join("Properties");
    let children = if directory.is_dir() {
        build_directory_children(&directory, 0, Some(&project.path))
    } else {
        Vec::new()
    };
    ExplorerNode {
        id: format!("properties:{}", path_key(&project.path)),
        label: "Properties".into(),
        path: Some(directory),
        icon: Icon::Properties,
        kind: NodeKind::Folder,
        children,
        badge: None,
        warning: None,
    }
}


pub fn build_filesystem_tree(root: &Path) -> Vec<ExplorerNode> {
    build_directory_children(root, 0, None)
}

fn build_directory_children(
    dir: &Path,
    depth: usize,
    project_path: Option<&Path>,
) -> Vec<ExplorerNode> {
    if depth > 8 {
        return Vec::new();
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut directories = Vec::new();
    let mut files = Vec::new();
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if is_ignored_name(&name) {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_symlink() {
            continue;
        }
        if file_type.is_dir() {
            let children = build_directory_children(&path, depth + 1, project_path);
            directories.push(ExplorerNode {
                id: format!("dir:{}", path_key(&path)),
                label: name,
                path: Some(path),
                icon: Icon::Folder,
                kind: NodeKind::Folder,
                children,
                badge: None,
                warning: None,
            });
        } else if file_type.is_file() {
            if project_path.is_some() && is_hidden_project_file(&name) {
                continue;
            }
            if let Some(project) = project_path {
                if path_key(&path) == path_key(project) {
                    continue;
                }
            }
            files.push(ExplorerNode {
                id: format!("file:{}", path_key(&path)),
                label: name.clone(),
                path: Some(path),
                icon: icon_for_file(&name),
                kind: NodeKind::File,
                children: Vec::new(),
                badge: None,
                warning: None,
            });
        }
    }
    directories.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    files.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    directories.extend(files);
    directories
}

fn is_hidden_project_file(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.ends_with(".csproj")
        || lower.ends_with(".sln")
        || lower.ends_with(".slnx")
        || lower.ends_with(".user")
        || lower.ends_with(".suo")
}

fn is_ignored_name(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | ".vs"
            | ".idea"
            | ".vscode"
            | "bin"
            | "obj"
            | "node_modules"
            | "target"
            | "dist"
            | ".venv"
            | "__pycache__"
    ) || name.ends_with(".user")
}


pub fn icon_for_file(name: &str) -> Icon {
    let lower = name.to_lowercase();
    let ext = lower.rsplit_once('.').map(|(_, ext)| ext).unwrap_or("");
    match ext {
        "cs" => Icon::CsFile,
        "razor" | "cshtml" => Icon::RazorFile,
        "xaml" => Icon::XamlFile,
        "json" => Icon::JsonFile,
        "xml" | "resx" | "props" | "targets" | "config" | "manifest" => Icon::XmlFile,
        "csproj" => Icon::CsprojFile,
        "sln" | "slnx" => Icon::Solution,
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "ico" | "bmp" | "webp" => Icon::ImageFile,
        "log" => Icon::LogFile,
        "md" | "txt" | "rst" => Icon::TextFile,
        "html" | "htm" | "css" | "scss" | "js" | "ts" | "jsx" | "tsx" | "sql" => Icon::Code,
        "yml" | "yaml" | "toml" | "ini" | "editorconfig" => Icon::ConfigFile,
        "ps1" | "sh" | "bat" | "cmd" => Icon::Terminal,
        _ => {
            if lower == "dockerfile" || lower == ".gitignore" || lower == ".dockerignore" {
                Icon::ConfigFile
            } else {
                Icon::Document
            }
        }
    }
}

/// Adds warning badges to package nodes whose id is present in `vulnerable`.

pub fn apply_vulnerabilities(nodes: &mut [ExplorerNode], vulnerable: &HashSet<String>) {
    for node in nodes {
        if node.icon == Icon::Package && vulnerable.contains(&node.label.to_lowercase()) {
            node.warning = Some("Paquete con vulnerabilidades conocidas".into());
        }
        apply_vulnerabilities(&mut node.children, vulnerable);
    }
}


pub fn flatten_ids(nodes: &[ExplorerNode], expanded: &HashSet<String>) -> Vec<String> {
    let mut result = Vec::new();
    fn walk(
        nodes: &[ExplorerNode],
        expanded: &HashSet<String>,
        result: &mut Vec<String>,
    ) {
        for node in nodes {
            result.push(node.id.clone());
            if node.is_container() && expanded.contains(&node.id) {
                walk(&node.children, expanded, result);
            }
        }
    }
    walk(nodes, expanded, &mut result);
    result
}


pub fn find_node<'a>(nodes: &'a [ExplorerNode], id: &str) -> Option<&'a ExplorerNode> {
    for node in nodes {
        if node.id == id {
            return Some(node);
        }
        if let Some(found) = find_node(&node.children, id) {
            return Some(found);
        }
    }
    None
}


pub fn normalize(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy();
    if let Some(stripped) = text.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        canonical
    }
}


pub fn path_key(path: &Path) -> String {
    let normalized = normalize(path);
    let text = normalized.to_string_lossy().to_string();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}


pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sln_entries_extract_all_csproj_paths() {
        let text = "\u{feff}\r\nMicrosoft Visual Studio Solution File, Format Version 12.00\r\n\
Project(\"{2150E333-8FDC-42A3-9474-1A3956D46DE8}\") = \"src\", \"src\", \"{827E0CD3-B72D-47B6-A68D-7590B98EB39B}\"\r\n\
EndProject\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"AntaraSoft.Domain\", \"src\\AntaraSoft.Domain\\AntaraSoft.Domain.csproj\", \"{E82A144A-A44D-434B-AA8F-0C27B86A4090}\"\r\n\
EndProject\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"AntaraSoft.Api\", \"src\\AntaraSoft.Api\\AntaraSoft.Api.csproj\", \"{4AD1B714-5974-4BF4-A400-F58CFA58FD2E}\"\r\n\
EndProject\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"AntaraSoft.UnitTests\", \"tests\\AntaraSoft.UnitTests\\AntaraSoft.UnitTests.csproj\", \"{48DFCF1D-701C-42D4-851D-FF28A6C1F6D6}\"\r\n\
EndProject\r\n";
        let entries = sln_csproj_entries(text);
        assert_eq!(
            entries,
            vec![
                "src/AntaraSoft.Domain/AntaraSoft.Domain.csproj",
                "src/AntaraSoft.Api/AntaraSoft.Api.csproj",
                "tests/AntaraSoft.UnitTests/AntaraSoft.UnitTests.csproj",
            ]
        );
    }
}
