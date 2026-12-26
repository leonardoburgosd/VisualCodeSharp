//! Decisión de cómo ejecutar el proyecto de inicio al pulsar F5 (spec 074):
//! consola visible, aplicación web en el navegador o aplicación de escritorio.
//!
//! La lógica de análisis es pura y testeable; `app.rs` la usa para lanzar los
//! procesos y abrir el navegador cuando el servidor web está escuchando.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::solution::{ProjectInfo, ProjectKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunMode {
    Console,
    Web,
    Desktop,
}

/// Modo de ejecución según el tipo de proyecto.
pub fn run_mode(project: &ProjectInfo) -> RunMode {
    match project.kind {
        ProjectKind::Console => RunMode::Console,
        ProjectKind::WebApi | ProjectKind::Blazor | ProjectKind::Razor => RunMode::Web,
        ProjectKind::Wpf | ProjectKind::WinForms | ProjectKind::Maui => RunMode::Desktop,
        _ if project.is_executable => {
            if project.output_type.eq_ignore_ascii_case("winexe") {
                RunMode::Desktop
            } else {
                RunMode::Console
            }
        }
        _ => RunMode::Desktop,
    }
}

/// Datos del perfil de `launchSettings.json` relevantes para abrir el navegador.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LaunchTarget {
    pub application_url: Option<String>,
    pub launch_url: Option<String>,
}

/// Lee `Properties/launchSettings.json` del proyecto.
pub fn read_launch_target(project: &ProjectInfo) -> LaunchTarget {
    let path = project
        .directory
        .join("Properties")
        .join("launchSettings.json");
    match std::fs::read_to_string(path) {
        Ok(text) => parse_launch_settings(&text),
        Err(_) => LaunchTarget::default(),
    }
}

/// Extrae `applicationUrl` y `launchUrl` del perfil más completo.
pub fn parse_launch_settings(text: &str) -> LaunchTarget {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return LaunchTarget::default();
    };
    let Some(profiles) = value.get("profiles").and_then(|p| p.as_object()) else {
        return LaunchTarget::default();
    };
    let mut best: Option<(u8, LaunchTarget)> = None;
    for profile in profiles.values() {
        let urls: Vec<String> = profile
            .get("applicationUrl")
            .and_then(|v| v.as_str())
            .map(|raw| {
                raw.split(';')
                    .map(|part| part.trim().to_string())
                    .filter(|part| !part.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let application_url = pick_base_url(&urls);
        let launch_url = profile
            .get("launchUrl")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
        let score = match (&application_url, &launch_url) {
            (Some(_), Some(_)) => 4,
            (Some(_), None) => 3,
            (None, Some(_)) => 2,
            (None, None) => 0,
        };
        if score > 0 && score > best.as_ref().map(|(s, _)| *s).unwrap_or(0) {
            best = Some((
                score,
                LaunchTarget {
                    application_url,
                    launch_url,
                },
            ));
        }
    }
    best.map(|(_, target)| target).unwrap_or_default()
}

/// Detecta la documentación de una API en `Program.cs`, `Startup.cs` o el
/// `.csproj`. Devuelve la ruta (empezando por `/`) o `None`.
pub fn docs_path(project: &ProjectInfo) -> Option<String> {
    let mut sources = String::new();
    for name in ["Program.cs", "Startup.cs"] {
        if let Ok(text) = std::fs::read_to_string(project.directory.join(name)) {
            sources.push_str(&text);
            sources.push('\n');
        }
    }
    if let Ok(csproj) = std::fs::read_to_string(&project.path) {
        sources.push_str(&csproj);
    }
    if sources.is_empty() {
        return None;
    }
    let lower = sources.to_lowercase();
    if lower.contains("swashbuckle")
        || lower.contains("useswagger")
        || lower.contains("mapswagger")
        || lower.contains("addswaggergen")
    {
        return Some("/swagger".into());
    }
    if lower.contains("mapscalarapireference") || lower.contains("scalar.aspnetcore") {
        return Some("/scalar/v1".into());
    }
    if lower.contains("addopenapi") || lower.contains("mapopenapi") {
        return Some("/openapi/v1.json".into());
    }
    None
}

/// Ruta o URL que debe abrir el navegador para un proyecto web.
pub fn web_browser_path(project: &ProjectInfo) -> String {
    let target = read_launch_target(project);
    if let Some(launch_url) = target.launch_url {
        if launch_url.starts_with("http://") || launch_url.starts_with("https://") {
            return launch_url;
        }
        return format!("/{}", launch_url.trim_start_matches('/'));
    }
    if project.kind == ProjectKind::WebApi {
        if let Some(path) = docs_path(project) {
            return path;
        }
    }
    "/".into()
}

/// Línea de salida de `dotnet run` con la dirección donde escucha el servidor.
pub fn listening_url(line: &str) -> Option<String> {
    let lower = line.to_lowercase();
    for marker in ["now listening on:", "escuchando en:"] {
        if let Some(index) = lower.find(marker) {
            let rest = line[index + marker.len()..].trim();
            let url = rest
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches(',')
                .trim_end_matches('/');
            if url.starts_with("http://") || url.starts_with("https://") {
                return Some(url.to_string());
            }
        }
    }
    None
}

/// Prefiere una URL `http://`; si no hay, devuelve la primera `https://`.
pub fn pick_base_url(urls: &[String]) -> Option<String> {
    let mut https = None;
    for raw in urls {
        let url = raw.trim().trim_end_matches('/').to_string();
        if url.starts_with("http://") {
            return Some(url);
        }
        if url.starts_with("https://") && https.is_none() {
            https = Some(url);
        }
    }
    https
}

/// Une la URL base y una ruta o URL absoluta.
pub fn join_url(base: &str, path: &str) -> String {
    let path = path.trim();
    if path.starts_with("http://") || path.starts_with("https://") {
        return path.to_string();
    }
    let base = base.trim_end_matches('/');
    if path.is_empty() || path == "/" {
        return format!("{base}/");
    }
    format!("{}/{}", base, path.trim_start_matches('/'))
}

/// Ruta relativa al directorio del proyecto del ejecutable compilado.
pub fn relative_executable(project: &ProjectInfo, config: &str) -> Option<PathBuf> {
    let exe_name = if cfg!(windows) {
        format!("{}.exe", project.name)
    } else {
        project.name.clone()
    };
    for tfm in &project.target_frameworks {
        let rel = Path::new("bin").join(config).join(tfm).join(&exe_name);
        if project.directory.join(&rel).is_file() {
            return Some(rel);
        }
    }
    None
}

/// Estado de la apertura pendiente del navegador para una ejecución web.
#[derive(Clone, Debug)]
pub struct RunBrowser {
    pub path: String,
    pub fallback: Option<String>,
    pub candidates: Vec<String>,
    pub due: Option<Instant>,
    pub opened: bool,
}

impl RunBrowser {
    pub fn start(path: String, fallback: Option<String>, now: Instant) -> Self {
        let due = fallback
            .as_ref()
            .map(|_| now + Duration::from_millis(2500));
        Self {
            path,
            fallback,
            candidates: Vec::new(),
            due,
            opened: false,
        }
    }

    /// Registra una dirección de escucha y adelanta la apertura.
    pub fn observe_listening(&mut self, url: String, now: Instant) {
        if self.opened {
            return;
        }
        self.candidates.push(url);
        self.due = Some(now + Duration::from_millis(350));
    }

    /// URL final a abrir, o `None` si todavía no se conoce.
    pub fn target_url(&self) -> Option<String> {
        if self.path.starts_with("http://") || self.path.starts_with("https://") {
            return Some(self.path.clone());
        }
        let base = pick_base_url(&self.candidates).or_else(|| self.fallback.clone())?;
        Some(join_url(&base, &self.path))
    }

    /// Tiempo restante hasta la apertura, si hay un plazo pendiente.
    pub fn due_in(&self, now: Instant) -> Option<Duration> {
        if self.opened {
            return None;
        }
        self.due.map(|due| due.saturating_duration_since(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(kind: ProjectKind, directory: PathBuf) -> ProjectInfo {
        ProjectInfo {
            name: "Demo".into(),
            path: directory.join("Demo.csproj"),
            relative_path: "Demo/Demo.csproj".into(),
            kind,
            target_frameworks: vec!["net10.0".into()],
            output_type: "Exe".into(),
            use_maui: false,
            is_executable: true,
            packages: Vec::new(),
            project_refs: Vec::new(),
            directory,
        }
    }

    #[test]
    fn run_mode_matches_project_kind() {
        assert_eq!(run_mode(&project(ProjectKind::Console, PathBuf::from("."))), RunMode::Console);
        assert_eq!(run_mode(&project(ProjectKind::WebApi, PathBuf::from("."))), RunMode::Web);
        assert_eq!(run_mode(&project(ProjectKind::Blazor, PathBuf::from("."))), RunMode::Web);
        assert_eq!(run_mode(&project(ProjectKind::Razor, PathBuf::from("."))), RunMode::Web);
        assert_eq!(run_mode(&project(ProjectKind::Wpf, PathBuf::from("."))), RunMode::Desktop);
        assert_eq!(run_mode(&project(ProjectKind::WinForms, PathBuf::from("."))), RunMode::Desktop);
        assert_eq!(run_mode(&project(ProjectKind::Maui, PathBuf::from("."))), RunMode::Desktop);
    }

    #[test]
    fn listening_url_parses_english_and_spanish() {
        assert_eq!(
            listening_url("info: Microsoft.Hosting.Lifetime[14]"),
            None
        );
        assert_eq!(
            listening_url("      Now listening on: http://localhost:5192"),
            Some("http://localhost:5192".into())
        );
        assert_eq!(
            listening_url("      Now listening on: https://localhost:7191/"),
            Some("https://localhost:7191".into())
        );
        assert_eq!(
            listening_url("      Escuchando en: http://localhost:5000"),
            Some("http://localhost:5000".into())
        );
    }

    #[test]
    fn pick_base_url_prefers_http() {
        let urls = vec![
            "https://localhost:7191".to_string(),
            "http://localhost:5192/".to_string(),
        ];
        assert_eq!(pick_base_url(&urls), Some("http://localhost:5192".into()));
        assert_eq!(
            pick_base_url(&["https://localhost:7191".to_string()]),
            Some("https://localhost:7191".into())
        );
        assert_eq!(pick_base_url(&[]), None);
    }

    #[test]
    fn join_url_handles_absolute_and_root() {
        assert_eq!(join_url("http://localhost:5192/", "/swagger"), "http://localhost:5192/swagger");
        assert_eq!(join_url("http://localhost:5192", "/"), "http://localhost:5192/");
        assert_eq!(join_url("http://localhost:5192", ""), "http://localhost:5192/");
        assert_eq!(
            join_url("http://localhost:5192", "https://example.com/docs"),
            "https://example.com/docs"
        );
    }

    #[test]
    fn parse_launch_settings_reads_bom_profiles_and_launch_url() {
        let json = "\u{feff}{\n  \"profiles\": {\n    \"http\": {\n      \"applicationUrl\": \"http://localhost:5192\",\n      \"launchUrl\": \"swagger\"\n    },\n    \"https\": {\n      \"applicationUrl\": \"https://localhost:7191;http://localhost:5192\"\n    }\n  }\n}";
        let target = parse_launch_settings(json);
        assert_eq!(target.application_url.as_deref(), Some("http://localhost:5192"));
        assert_eq!(target.launch_url.as_deref(), Some("swagger"));
        assert_eq!(parse_launch_settings("no json"), LaunchTarget::default());
    }

    #[test]
    fn web_browser_path_uses_launch_url_before_docs() {
        let dir = std::env::temp_dir().join(format!("vcs_run_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Properties")).unwrap();
        std::fs::write(
            dir.join("Properties/launchSettings.json"),
            r#"{"profiles":{"http":{"applicationUrl":"http://localhost:5192","launchUrl":"scalar/v1"}}}"#,
        )
        .unwrap();
        std::fs::write(dir.join("Program.cs"), "app.MapOpenApi(); app.MapScalarApiReference();").unwrap();
        let api = project(ProjectKind::WebApi, dir.clone());
        assert_eq!(web_browser_path(&api), "/scalar/v1");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn docs_path_detects_swagger_scalar_and_openapi() {
        let base = std::env::temp_dir().join(format!("vcs_docs_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);

        let swagger = base.join("swagger");
        std::fs::create_dir_all(&swagger).unwrap();
        std::fs::write(swagger.join("Program.cs"), "builder.Services.AddSwaggerGen(); app.UseSwagger();").unwrap();
        assert_eq!(docs_path(&project(ProjectKind::WebApi, swagger)), Some("/swagger".into()));

        let scalar = base.join("scalar");
        std::fs::create_dir_all(&scalar).unwrap();
        std::fs::write(scalar.join("Program.cs"), "app.MapScalarApiReference();").unwrap();
        assert_eq!(docs_path(&project(ProjectKind::WebApi, scalar)), Some("/scalar/v1".into()));

        let openapi = base.join("openapi");
        std::fs::create_dir_all(&openapi).unwrap();
        std::fs::write(openapi.join("Program.cs"), "builder.Services.AddOpenApi(); app.MapOpenApi();").unwrap();
        assert_eq!(docs_path(&project(ProjectKind::WebApi, openapi.clone())), Some("/openapi/v1.json".into()));
        let web = project(ProjectKind::WebApi, openapi);
        assert_eq!(web_browser_path(&web), "/openapi/v1.json");

        let plain = base.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        let web = project(ProjectKind::Blazor, plain);
        assert_eq!(docs_path(&web), None);
        assert_eq!(web_browser_path(&web), "/");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn relative_executable_finds_built_binary() {
        let dir = std::env::temp_dir().join(format!("vcs_exe_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let out = dir.join("bin/Debug/net10.0");
        std::fs::create_dir_all(&out).unwrap();
        let name = if cfg!(windows) { "Demo.exe" } else { "Demo" };
        std::fs::write(out.join(name), b"x").unwrap();
        let p = project(ProjectKind::Console, dir.clone());
        assert_eq!(
            relative_executable(&p, "Debug"),
            Some(PathBuf::from("bin").join("Debug").join("net10.0").join(name))
        );
        assert_eq!(relative_executable(&p, "Release"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_browser_chooses_http_and_falls_back() {
        let now = Instant::now();
        let mut state = RunBrowser::start(
            "/openapi/v1.json".into(),
            Some("http://localhost:5192".into()),
            now,
        );
        assert_eq!(
            state.target_url().as_deref(),
            Some("http://localhost:5192/openapi/v1.json")
        );
        assert!(state.due_in(now).unwrap() >= Duration::from_millis(2000));
        state.observe_listening("https://localhost:7191".into(), now);
        state.observe_listening("http://localhost:5192".into(), now);
        assert_eq!(
            state.target_url().as_deref(),
            Some("http://localhost:5192/openapi/v1.json")
        );
        assert!(state.due_in(now).unwrap() <= Duration::from_millis(350));
        let mut no_fallback = RunBrowser::start("/".into(), None, now);
        assert_eq!(no_fallback.target_url(), None);
        no_fallback.observe_listening("http://localhost:6000".into(), now);
        assert_eq!(no_fallback.target_url().as_deref(), Some("http://localhost:6000/"));
    }
}
