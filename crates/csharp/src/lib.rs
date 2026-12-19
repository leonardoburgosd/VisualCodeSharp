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
            for rel in ["sidecar/RoslynBridge.dll", "RoslynBridge.dll"] {
                let candidate = dir.join(rel);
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
