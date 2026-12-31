//! Client for the RoslynBridge sidecar: a .NET process that hosts Roslyn and
//! speaks newline-delimited JSON-RPC 2.0 over stdio.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Diagnostic {
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub severity: String,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub code: Option<String>,
}

impl Diagnostic {
    pub fn is_error(&self) -> bool {
        self.severity == "error"
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionItem {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub insert_text: String,
    #[serde(default)]
    pub detail: Option<String>,
    #[serde(default)]
    pub sort_text: Option<String>,
    #[serde(default)]
    pub filter_text: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub solution_path: Option<String>,
    #[serde(default)]
    pub projects: Vec<String>,
    #[serde(default)]
    pub document_count: Option<usize>,
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletionResult {
    #[serde(default)]
    pub items: Vec<CompletionItem>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionLocation {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DefinitionResult {
    #[serde(default)]
    pub locations: Vec<DefinitionLocation>,
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub metadata: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLens {
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub references: usize,
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub declaration_line: usize,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLensResult {
    #[serde(default)]
    pub lenses: Vec<CodeLens>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceItem {
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub line_text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceGroup {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub relative_path: String,
    #[serde(default)]
    pub references: Vec<ReferenceItem>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReferencesResult {
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub total: usize,
    #[serde(default)]
    pub declaration: Option<DefinitionLocation>,
    #[serde(default)]
    pub groups: Vec<ReferenceGroup>,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub changed: bool,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Edición puntual en coordenadas UTF-16 0-based devuelta por el sidecar
/// para acciones rápidas y refactorizaciones (spec 078).
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TextEdit {
    #[serde(default)]
    pub start_line: usize,
    #[serde(default)]
    pub start_col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub new_text: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEdits {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub edits: Vec<TextEdit>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeAction {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub files: Vec<FileEdits>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeActionsResult {
    #[serde(default)]
    pub actions: Vec<CodeAction>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareRenameResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub start_line: usize,
    #[serde(default)]
    pub start_col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub placeholder: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameResult {
    #[serde(default)]
    pub ok: bool,
    #[serde(default)]
    pub files: Vec<FileEdits>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallHierarchyItem {
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub relative_path: String,
    #[serde(default)]
    pub line: usize,
    #[serde(default)]
    pub col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub line_text: String,
}

/// Directiva `using` innecesaria devuelta por el sidecar (spec 082).
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UnusedImport {
    #[serde(default)]
    pub start_line: usize,
    #[serde(default)]
    pub start_col: usize,
    #[serde(default)]
    pub end_line: usize,
    #[serde(default)]
    pub end_col: usize,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnusedImportsResult {
    #[serde(default)]
    pub ranges: Vec<UnusedImport>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallHierarchyResult {
    #[serde(default)]
    pub symbol: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub calls: Vec<CallHierarchyItem>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Response { id: u64, result: Result<Value, String> },
    Notification { method: String, params: Value },
    Exited,
}

/// A spawned RoslynBridge process.
pub struct Sidecar {
    child: Child,
    stdin: ChildStdin,
    next_id: u64,
    rx: Receiver<Event>,
}

impl Sidecar {
    pub fn spawn(
        dotnet: &Path,
        dll: &Path,
        dotnet_root: Option<&Path>,
        on_event: impl Fn() + Send + 'static,
    ) -> std::io::Result<Self> {
        let mut cmd = Command::new(dotnet);
        cmd.arg(dll)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .env("DOTNET_NOLOGO", "1");
        if let Some(root) = dotnet_root {
            cmd.env("DOTNET_ROOT", root);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take().expect("stdin was piped");
        let stdout = child.stdout.take().expect("stdout was piped");
        let (tx, rx) = channel::<Event>();

        thread::Builder::new()
            .name("roslynbridge-reader".into())
            .spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    let Ok(line) = line else { break };
                    if line.trim().is_empty() {
                        continue;
                    }
                    match parse_message(&line) {
                        Some(event) => {
                            let _ = tx.send(event);
                            on_event();
                        }
                        None => eprintln!("[csharp] unparseable message from sidecar: {line}"),
                    }
                }
                let _ = tx.send(Event::Exited);
                on_event();
            })?;

        Ok(Self {
            child,
            stdin,
            next_id: 1,
            rx,
        })
    }

    fn write_message(&mut self, message: &Value) -> std::io::Result<()> {
        let line = serde_json::to_string(message).unwrap_or_default();
        self.stdin.write_all(line.as_bytes())?;
        self.stdin.write_all(b"\n")?;
        self.stdin.flush()
    }

    /// Sends a request and returns its id. The response arrives as `Event::Response`.
    pub fn request(&mut self, method: &str, params: Value) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let message = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
        if let Err(err) = self.write_message(&message) {
            eprintln!("[csharp] cannot send request '{method}': {err}");
        }
        id
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        let message = json!({ "jsonrpc": "2.0", "method": method, "params": params });
        if let Err(err) = self.write_message(&message) {
            eprintln!("[csharp] cannot send notification '{method}': {err}");
        }
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.rx.try_recv().ok()
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for Sidecar {
    fn drop(&mut self) {
        let _ = self.notify_raw_exit();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Sidecar {
    fn notify_raw_exit(&mut self) -> std::io::Result<()> {
        // Best effort: the process may already be gone.
        let _ = self.write_message(&json!({
            "jsonrpc": "2.0",
            "method": "exit",
            "params": {}
        }));
        Ok(())
    }
}

fn parse_message(line: &str) -> Option<Event> {
    let value: Value = serde_json::from_str(line).ok()?;
    if let Some(id) = value.get("id").and_then(Value::as_u64) {
        if let Some(error) = value.get("error") {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Error desconocido del sidecar")
                .to_string();
            return Some(Event::Response { id, result: Err(message) });
        }
        let result = value.get("result").cloned().unwrap_or(Value::Null);
        return Some(Event::Response { id, result: Ok(result) });
    }
    let method = value.get("method").and_then(Value::as_str)?.to_string();
    let params = value.get("params").cloned().unwrap_or(Value::Null);
    Some(Event::Notification { method, params })
}

// ------------------------------------------------------------------ discovery helpers

/// Versión mayor del entorno de ejecución .NET que necesita RoslynBridge.
pub const SIDECAR_RUNTIME_MAJOR: u32 = 10;

/// Resultado de comprobar si el equipo tiene .NET para el sidecar Roslyn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DotnetStatus {
    Checking,
    Available { path: String, version: String },
    Missing { reason: String },
}

impl DotnetStatus {
    pub fn is_missing(&self) -> bool {
        matches!(self, DotnetStatus::Missing { .. })
    }
}

/// Candidatos de `dotnet` en orden de preferencia. Incluye `VCS_DOTNET`, la
/// instalación por usuario y las rutas habituales de Windows o Unix.
fn dotnet_candidates(
    is_windows: bool,
    get: &dyn Fn(&str) -> Option<String>,
) -> Vec<(PathBuf, Option<PathBuf>)> {
    let mut out: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let mut push = |path: PathBuf| {
        if !out.iter().any(|(p, _)| p == &path) {
            let root = path.parent().map(Path::to_path_buf);
            out.push((path, root));
        }
    };
    if let Some(explicit) = get("VCS_DOTNET").filter(|v| !v.is_empty()) {
        let path = PathBuf::from(explicit);
        if path.exists() {
            push(path);
        }
    }
    let home = get("USERPROFILE").or_else(|| get("HOME"));
    if let Some(home) = home.filter(|v| !v.is_empty()) {
        let exe = if is_windows { "dotnet.exe" } else { "dotnet" };
        let candidate = PathBuf::from(home).join(".dotnet").join(exe);
        if candidate.exists() {
            push(candidate);
        }
    }
    if is_windows {
        for var in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = get(var).filter(|v| !v.is_empty()) {
                let candidate = PathBuf::from(base).join("dotnet").join("dotnet.exe");
                if candidate.exists() {
                    push(candidate);
                }
            }
        }
    } else {
        for candidate in [
            "/usr/share/dotnet/dotnet",
            "/usr/lib/dotnet/dotnet",
            "/usr/local/share/dotnet/dotnet",
            "/usr/bin/dotnet",
            "/snap/bin/dotnet",
        ] {
            let path = PathBuf::from(candidate);
            if path.exists() {
                push(path);
            }
        }
    }
    // Último recurso: el `dotnet` que esté en PATH.
    push(PathBuf::from("dotnet"));
    out
}

/// Busca en la salida de `dotnet --list-runtimes` un runtime
/// `Microsoft.NETCore.App` de la versión mayor que necesita el sidecar.
pub fn runtime_version_for_sidecar(output: &str) -> Option<String> {
    let prefix = format!("{SIDECAR_RUNTIME_MAJOR}.");
    for line in output.lines() {
        let mut parts = line.split_whitespace();
        if parts.next() == Some("Microsoft.NETCore.App") {
            if let Some(version) = parts.next() {
                if version.starts_with(&prefix) {
                    return Some(version.to_string());
                }
            }
        }
    }
    None
}

fn probe_dotnet(path: &Path) -> std::io::Result<String> {
    let mut cmd = Command::new(path);
    cmd.arg("--list-runtimes")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let output = cmd.output()?;
    if !output.status.success() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Other,
            "dotnet --list-runtimes falló",
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Comprueba si hay .NET 10 disponible para iniciar el sidecar Roslyn.
/// Es bloqueante: el llamador debe ejecutarlo en un hilo de fondo.
pub fn detect_dotnet() -> DotnetStatus {
    let get = |key: &str| std::env::var(key).ok();
    let mut host_found = false;
    for (path, _) in dotnet_candidates(cfg!(windows), &get) {
        let Ok(output) = probe_dotnet(&path) else {
            continue;
        };
        host_found = true;
        if let Some(version) = runtime_version_for_sidecar(&output) {
            return DotnetStatus::Available {
                path: path.to_string_lossy().to_string(),
                version,
            };
        }
    }
    let reason = if host_found {
        format!(
            "Se encontró .NET, pero falta el entorno de ejecución .NET {SIDECAR_RUNTIME_MAJOR}. Sin él no funcionan Roslyn, la depuración ni las pruebas."
        )
    } else {
        format!(
            "No se encontró .NET {SIDECAR_RUNTIME_MAJOR} en este equipo. Sin él no funcionan Roslyn, la depuración ni las pruebas."
        )
    };
    DotnetStatus::Missing { reason }
}

/// Locates the .NET host: `VCS_DOTNET`, the per-user install (`~/.dotnet`), or PATH.
pub fn find_dotnet() -> (PathBuf, Option<PathBuf>) {
    if let Ok(explicit) = std::env::var("VCS_DOTNET") {
        let path = PathBuf::from(explicit);
        if path.exists() {
            let root = path.parent().map(Path::to_path_buf);
            return (path, root);
        }
    }

    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    if let Some(home) = home {
        let candidate = PathBuf::from(home).join(".dotnet").join(if cfg!(windows) {
            "dotnet.exe"
        } else {
            "dotnet"
        });
        if candidate.exists() {
            let root = candidate.parent().map(Path::to_path_buf);
            return (candidate, root);
        }
    }

    #[cfg(not(windows))]
    {
        for candidate in [
            "/usr/share/dotnet/dotnet",
            "/usr/lib/dotnet/dotnet",
            "/usr/local/share/dotnet/dotnet",
            "/usr/bin/dotnet",
            "/snap/bin/dotnet",
        ] {
            let path = PathBuf::from(candidate);
            if path.exists() {
                let root = path.parent().map(Path::to_path_buf);
                return (path, root);
            }
        }
    }

    (PathBuf::from("dotnet"), None)
}

/// Locates `RoslynBridge.dll`: `VCS_SIDECAR`, next to the executable, or the dev build output.
pub fn locate_sidecar() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("VCS_SIDECAR") {
        let path = PathBuf::from(explicit);
        if path.exists() {
            return Some(path);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let mut candidates: Vec<PathBuf> = vec![
                dir.join("sidecar/RoslynBridge.dll"),
                dir.join("RoslynBridge.dll"),
            ];
            // Instalación Linux: bin/visualcodesharp + lib/visualcodesharp/sidecar.
            if let Some(prefix) = dir.parent() {
                candidates.push(
                    prefix
                        .join("lib")
                        .join("visualcodesharp")
                        .join("sidecar")
                        .join("RoslynBridge.dll"),
                );
            }
            for candidate in candidates {
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
    }

    let dev = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../src-dotnet/RoslynBridge/bin/Debug/net10.0/RoslynBridge.dll");
    if dev.exists() {
        return Some(dev.canonicalize().unwrap_or(dev));
    }

    None
}

pub fn completion_items(result: &Value) -> CompletionResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn workspace_info(result: &Value) -> WorkspaceInfo {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn definition_result(result: &Value) -> DefinitionResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn format_result(result: &Value) -> FormatResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn code_lens_result(result: &Value) -> CodeLensResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn references_result(result: &Value) -> ReferencesResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

pub fn unused_imports_result(result: &Value) -> UnusedImportsResult {
    serde_json::from_value(result.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definition_result_parses_source_location() {
        let value = json!({
            "locations": [
                {
                    "path": "C:/src/App/Helper.cs",
                    "line": 2,
                    "col": 18,
                    "endLine": 2,
                    "endCol": 24
                }
            ],
            "symbol": "App.Helper.Greet(string)",
            "metadata": false,
            "reason": null
        });
        let parsed = definition_result(&value);
        assert_eq!(parsed.locations.len(), 1);
        let loc = &parsed.locations[0];
        assert_eq!(loc.path, "C:/src/App/Helper.cs");
        assert_eq!((loc.line, loc.col, loc.end_line, loc.end_col), (2, 18, 2, 24));
        assert_eq!(parsed.symbol.as_deref(), Some("App.Helper.Greet(string)"));
        assert!(!parsed.metadata);
        assert!(parsed.reason.is_none());
    }

    #[test]
    fn definition_result_parses_metadata_and_reasons() {
        let value = json!({
            "locations": [],
            "symbol": "System.Console.WriteLine(string?)",
            "metadata": true,
            "reason": "metadata"
        });
        let parsed = definition_result(&value);
        assert!(parsed.locations.is_empty());
        assert!(parsed.metadata);
        assert_eq!(parsed.reason.as_deref(), Some("metadata"));

        // Null fields omitted by the sidecar serializer deserialize to defaults.
        let value = json!({ "locations": [], "reason": "noSymbol" });
        let parsed = definition_result(&value);
        assert!(parsed.symbol.is_none());
        assert!(!parsed.metadata);
        assert_eq!(parsed.reason.as_deref(), Some("noSymbol"));
    }

    #[test]
    fn runtime_version_detects_net10_only() {
        let with_net10 = "Microsoft.NETCore.App 8.0.11 [C:\\Program Files\\dotnet\\shared\\Microsoft.NETCore.App]\nMicrosoft.NETCore.App 10.0.0 [C:\\Program Files\\dotnet\\shared\\Microsoft.NETCore.App]\nMicrosoft.AspNetCore.App 10.0.0 [C:\\Program Files\\dotnet\\shared\\Microsoft.AspNetCore.App]\n";
        assert_eq!(runtime_version_for_sidecar(with_net10).as_deref(), Some("10.0.0"));

        let only_net8 = "Microsoft.NETCore.App 8.0.11 [C:\\Program Files\\dotnet\\shared\\Microsoft.NETCore.App]\n";
        assert!(runtime_version_for_sidecar(only_net8).is_none());

        let only_desktop = "Microsoft.WindowsDesktop.App 10.0.0 [C:\\Program Files\\dotnet\\shared\\Microsoft.WindowsDesktop.App]\n";
        assert!(runtime_version_for_sidecar(only_desktop).is_none());
    }

    #[test]
    fn windows_candidates_include_program_files() {
        let get = |key: &str| match key {
            "ProgramFiles" => Some("C:\\Program Files".to_string()),
            "ProgramFiles(x86)" => Some("C:\\Program Files (x86)".to_string()),
            _ => None,
        };
        let candidates = dotnet_candidates(true, &get);
        assert!(candidates
            .iter()
            .any(|(p, _)| p == &PathBuf::from("C:\\Program Files\\dotnet\\dotnet.exe")));
        assert!(candidates
            .iter()
            .any(|(p, _)| p == &PathBuf::from("C:\\Program Files (x86)\\dotnet\\dotnet.exe")));
        assert_eq!(candidates.last().unwrap().0, PathBuf::from("dotnet"));
    }

    #[test]
    fn code_lens_result_parses_lenses_and_empty_reason() {
        let value = json!({
            "lenses": [
                {
                    "symbol": "EmailRequest",
                    "kind": "class",
                    "references": 4,
                    "line": 12,
                    "col": 18,
                    "endLine": 12,
                    "endCol": 30,
                    "declarationLine": 12
                }
            ],
            "reason": null
        });
        let parsed = code_lens_result(&value);
        assert_eq!(parsed.lenses.len(), 1);
        let lens = &parsed.lenses[0];
        assert_eq!(lens.symbol, "EmailRequest");
        assert_eq!(lens.kind, "class");
        assert_eq!(lens.references, 4);
        assert_eq!((lens.line, lens.col, lens.end_line, lens.end_col), (12, 18, 12, 30));
        assert_eq!(lens.declaration_line, 12);
        assert!(parsed.reason.is_none());

        let empty = code_lens_result(&json!({ "lenses": [], "reason": "notInWorkspace" }));
        assert!(empty.lenses.is_empty());
        assert_eq!(empty.reason.as_deref(), Some("notInWorkspace"));
    }

    #[test]
    fn references_result_parses_same_line_groups_and_reason() {
        let value = json!({
            "symbol": "EmailRequest",
            "kind": "class",
            "total": 4,
            "declaration": { "path": "C:/src/EmailRequest.cs", "line": 12, "col": 18, "endLine": 12, "endCol": 30 },
            "groups": [
                {
                    "path": "C:/src/Services/NotificationApplication.cs",
                    "relativePath": "Services\\NotificationApplication.cs",
                    "references": [
                        { "line": 33, "col": 8, "endLine": 33, "endCol": 20, "lineText": "        EmailRequest emailRequest = new EmailRequest();" },
                        { "line": 33, "col": 39, "endLine": 33, "endCol": 51, "lineText": "        EmailRequest emailRequest = new EmailRequest();" }
                    ]
                }
            ],
            "truncated": true,
            "reason": null
        });
        let parsed = references_result(&value);
        assert_eq!(parsed.symbol.as_deref(), Some("EmailRequest"));
        assert_eq!(parsed.total, 4);
        assert!(parsed.truncated);
        assert!(parsed.reason.is_none());
        let declaration = parsed.declaration.as_ref().unwrap();
        assert_eq!((declaration.line, declaration.col), (12, 18));
        assert_eq!(parsed.groups.len(), 1);
        let group = &parsed.groups[0];
        assert_eq!(group.relative_path, "Services\\NotificationApplication.cs");
        assert_eq!(group.references.len(), 2);
        assert_eq!(group.references[0].line, 33);
        assert_eq!(group.references[1].col, 39);
        assert_eq!(group.references[1].end_col, 51);
        assert_eq!(group.references[0].line_text, "        EmailRequest emailRequest = new EmailRequest();");

        let empty = references_result(&json!({ "groups": [], "reason": "metadata" }));
        assert!(empty.groups.is_empty());
        assert_eq!(empty.reason.as_deref(), Some("metadata"));
        assert!(!empty.truncated);
    }

    #[test]
    fn unused_imports_result_parses_ranges_and_code() {
        let value = json!({
            "ranges": [
                { "startLine": 2, "startCol": 0, "endLine": 2, "endCol": 16, "code": "IDE0005" },
                { "startLine": 3, "startCol": 0, "endLine": 3, "endCol": 15, "code": "CS8019" }
            ],
            "reason": null
        });
        let parsed = unused_imports_result(&value);
        assert_eq!(parsed.ranges.len(), 2);
        assert_eq!(parsed.ranges[0].start_line, 2);
        assert_eq!(parsed.ranges[0].end_col, 16);
        assert_eq!(parsed.ranges[0].code.as_deref(), Some("IDE0005"));
        assert_eq!(parsed.ranges[1].code.as_deref(), Some("CS8019"));
        assert!(parsed.reason.is_none());

        let empty = unused_imports_result(&json!({ "ranges": [], "reason": "notInWorkspace" }));
        assert!(empty.ranges.is_empty());
        assert_eq!(empty.reason.as_deref(), Some("notInWorkspace"));
    }

    #[test]
    fn format_result_parses_ok_and_error() {
        let value = json!({
            "ok": true,
            "changed": true,
            "text": "using System;\n\nnamespace App;\n",
            "reason": null
        });
        let parsed = format_result(&value);
        assert!(parsed.ok);
        assert!(parsed.changed);
        assert_eq!(parsed.text.as_deref(), Some("using System;\n\nnamespace App;\n"));
        assert!(parsed.reason.is_none());

        let value = json!({
            "ok": false,
            "changed": false,
            "text": null,
            "reason": "notInWorkspace"
        });
        let parsed = format_result(&value);
        assert!(!parsed.ok);
        assert!(!parsed.changed);
        assert!(parsed.text.is_none());
        assert_eq!(parsed.reason.as_deref(), Some("notInWorkspace"));
    }
}
