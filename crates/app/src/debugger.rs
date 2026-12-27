//! Cliente DAP (Debug Adapter Protocol) ligero para `netcoredbg` (spec 077).
//!
//! Implementa el framing `Content-Length` + JSON sobre stdio sin añadir
//! dependencias externas: solo `serde_json` y hilos estándar. Toda la
//! comunicación de lectura ocurre en hilos de fondo para nunca bloquear la UI.

use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use eframe::egui::Context;
use serde_json::{json, Value};

use crate::runner;

/// URL oficial de descargas de `netcoredbg` para el mensaje informativo cuando
/// el adaptador no está instalado (spec 077, FR-001).
pub const NETCOREDBG_DOWNLOAD_URL: &str = "https://github.com/Samsung/netcoredbg/releases";

/// Estado visible de la sesión de depuración (spec 077).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DebugState {
    Launching,
    Running,
    Stopped {
        thread_id: i64,
        line: usize,
        file: Option<PathBuf>,
        reason: String,
    },
    Terminated,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackFrame {
    pub id: i64,
    pub name: String,
    pub source_path: Option<PathBuf>,
    /// Línea 0-based para el editor.
    pub line: usize,
    /// Columna 0-based.
    pub column: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub name: String,
    pub variables_reference: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Variable {
    pub name: String,
    pub value: String,
    pub type_name: String,
    pub variables_reference: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatchEntry {
    pub expression: String,
    pub value: String,
    pub type_name: String,
    pub error: bool,
}

/// Eventos recibidos del adaptador DAP ya correlacionados por el lector.
#[derive(Clone, Debug)]
pub enum DapEvent {
    Initialized,
    Stopped {
        thread_id: i64,
        reason: String,
    },
    Continued,
    Output {
        category: String,
        text: String,
    },
    Terminated,
    Exited {
        code: i64,
    },
    Response {
        command: String,
        request_seq: u64,
        success: bool,
        body: Value,
        message: Option<String>,
    },
    Closed {
        error: Option<String>,
    },
}

/// Avisos de alto nivel que `app.rs` aplica al estado de la UI tras procesar
/// un evento DAP.
#[derive(Clone, Debug)]
pub enum SessionNotice {
    Log { category: String, text: String },
    OpenFrame { path: PathBuf, line: usize },
    SendBreakpointsAndDone,
    Stopped,
    Continued,
    Terminated { message: Option<String> },
    HoverResolved,
    HotReloadResult { ok: bool, message: String },
}

/// Codifica un mensaje JSON con la cabecera DAP `Content-Length`.
pub fn encode_message(value: &Value) -> Vec<u8> {
    let body = serde_json::to_vec(value).unwrap_or_default();
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    let mut out = Vec::with_capacity(header.len() + body.len());
    out.extend_from_slice(header.as_bytes());
    out.extend_from_slice(&body);
    out
}

/// Lee un mensaje DAP desde `reader`. Devuelve `Ok(None)` al llegar a EOF.
pub fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<Value>> {
    let mut content_length: Option<usize> = None;
    let mut line = String::new();
    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, value)) = trimmed.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                let len = value.trim().parse::<usize>().map_err(|err| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("Content-Length inválido: {err}"),
                    )
                })?;
                content_length = Some(len);
            }
        }
    }
    let len = content_length.ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Falta la cabecera Content-Length")
    })?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf)?;
    let value: Value = serde_json::from_slice(&buf).map_err(|err| {
        io::Error::new(io::ErrorKind::InvalidData, format!("JSON DAP inválido: {err}"))
    })?;
    Ok(Some(value))
}

/// Localiza `netcoredbg` usando `VCS_NETCOREDBG` o el `PATH` del sistema.
pub fn netcoredbg_command() -> Option<(PathBuf, Vec<String>)> {
    let env_override = std::env::var_os("VCS_NETCOREDBG").map(PathBuf::from);
    let path_env = std::env::var_os("PATH");
    find_netcoredbg_in(env_override, path_env.as_deref())
}

/// Variante pura para pruebas unitarias de la detección de `netcoredbg`.
pub fn find_netcoredbg_in(
    env_override: Option<PathBuf>,
    path_env: Option<&std::ffi::OsStr>,
) -> Option<(PathBuf, Vec<String>)> {
    if let Some(candidate) = env_override {
        if !candidate.as_os_str().is_empty() && candidate.is_file() {
            return Some((candidate, vec!["--interpreter=vscode".to_string()]));
        }
    }
    let path_env = path_env?;
    let names: &[&str] = if cfg!(windows) {
        &["netcoredbg.exe", "netcoredbg.cmd", "netcoredbg"]
    } else {
        &["netcoredbg"]
    };
    for dir in std::env::split_paths(path_env) {
        for name in names {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some((candidate, vec!["--interpreter=vscode".to_string()]));
            }
        }
    }
    None
}

/// Cliente DAP de bajo nivel sobre las tuberías stdio de `netcoredbg`.
pub struct DapClient {
    child: Child,
    stdin: Option<ChildStdin>,
    rx: Receiver<DapEvent>,
    seq: u64,
    pending: HashMap<u64, String>,
}

impl DapClient {
    pub fn start(
        cmd: &(PathBuf, Vec<String>),
        cwd: &Path,
        repaint: Context,
    ) -> io::Result<Self> {
        let mut child = runner::spawn_debug_adapter(&cmd.0, &cmd.1, Some(cwd))?;
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let (tx, rx) = mpsc::channel();

        if let Some(stdout) = stdout {
            let tx_out = tx.clone();
            let repaint_out = repaint.clone();
            thread::Builder::new()
                .name("vcs-dap-stdout".into())
                .spawn(move || read_stdout_loop(stdout, tx_out, repaint_out))
                .ok();
        }
        if let Some(stderr) = stderr {
            let tx_err = tx;
            let repaint_err = repaint;
            thread::Builder::new()
                .name("vcs-dap-stderr".into())
                .spawn(move || read_stderr_loop(stderr, tx_err, repaint_err))
                .ok();
        }

        Ok(Self {
            child,
            stdin,
            rx,
            seq: 1,
            pending: HashMap::new(),
        })
    }

    pub fn request(&mut self, command: &str, arguments: Value) -> u64 {
        let id = self.seq;
        self.seq = self.seq.saturating_add(1);
        let msg = json!({
            "seq": id,
            "type": "request",
            "command": command,
            "arguments": arguments,
        });
        if let Some(stdin) = self.stdin.as_mut() {
            let encoded = encode_message(&msg);
            if stdin.write_all(&encoded).is_ok() {
                let _ = stdin.flush();
            }
        }
        self.pending.insert(id, command.to_string());
        id
    }

    pub fn poll(&mut self) -> Vec<DapEvent> {
        let mut events = Vec::new();
        while let Ok(mut event) = self.rx.try_recv() {
            if let DapEvent::Response {
                command,
                request_seq,
                ..
            } = &mut event
            {
                if command.is_empty() {
                    if let Some(known) = self.pending.remove(request_seq) {
                        *command = known;
                    }
                } else {
                    self.pending.remove(request_seq);
                }
            }
            events.push(event);
        }
        events
    }

    pub fn disconnect(&mut self) {
        let _ = self.request("disconnect", json!({ "terminateDebuggee": true }));
        self.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for DapClient {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn read_stdout_loop<R: Read>(stdout: R, tx: Sender<DapEvent>, repaint: Context) {
    let mut reader = BufReader::new(stdout);
    loop {
        match read_message(&mut reader) {
            Ok(Some(msg)) => {
                if let Some(event) = parse_dap_message(&msg) {
                    if tx.send(event).is_err() {
                        break;
                    }
                    repaint.request_repaint();
                }
            }
            Ok(None) => {
                let _ = tx.send(DapEvent::Closed { error: None });
                repaint.request_repaint();
                break;
            }
            Err(err) => {
                let _ = tx.send(DapEvent::Closed {
                    error: Some(err.to_string()),
                });
                repaint.request_repaint();
                break;
            }
        }
    }
}

fn read_stderr_loop<R: Read>(stderr: R, tx: Sender<DapEvent>, repaint: Context) {
    let reader = BufReader::new(stderr);
    for line in reader.lines().map_while(Result::ok) {
        if !line.trim().is_empty() {
            let _ = tx.send(DapEvent::Output {
                category: "stderr".to_string(),
                text: line,
            });
            repaint.request_repaint();
        }
    }
}

/// Convierte un mensaje JSON DAP (event o response) en `DapEvent`.
pub fn parse_dap_message(msg: &Value) -> Option<DapEvent> {
    match msg.get("type").and_then(Value::as_str)? {
        "event" => {
            let event = msg.get("event").and_then(Value::as_str)?;
            let body = msg.get("body").cloned().unwrap_or(Value::Null);
            match event {
                "initialized" => Some(DapEvent::Initialized),
                "stopped" => Some(DapEvent::Stopped {
                    thread_id: body.get("threadId").and_then(Value::as_i64).unwrap_or(1),
                    reason: body
                        .get("reason")
                        .and_then(Value::as_str)
                        .unwrap_or("breakpoint")
                        .to_string(),
                }),
                "continued" => Some(DapEvent::Continued),
                "output" => Some(DapEvent::Output {
                    category: body
                        .get("category")
                        .and_then(Value::as_str)
                        .unwrap_or("console")
                        .to_string(),
                    text: body
                        .get("output")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .trim_end_matches(['\r', '\n'])
                        .to_string(),
                }),
                "terminated" => Some(DapEvent::Terminated),
                "exited" => Some(DapEvent::Exited {
                    code: body.get("exitCode").and_then(Value::as_i64).unwrap_or(0),
                }),
                _ => None,
            }
        }
        "response" => {
            let request_seq = msg.get("request_seq").and_then(Value::as_u64).unwrap_or(0);
            let command = msg
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let success = msg.get("success").and_then(Value::as_bool).unwrap_or(false);
            let body = msg.get("body").cloned().unwrap_or(Value::Null);
            let message = msg
                .get("message")
                .and_then(Value::as_str)
                .map(str::to_string);
            Some(DapEvent::Response {
                command,
                request_seq,
                success,
                body,
                message,
            })
        }
        _ => None,
    }
}

/// Sesión de depuración activa con su máquina de estados, marcos, variables e
/// inspecciones (spec 077).
pub struct DebuggerSession {
    client: Option<DapClient>,
    pub state: DebugState,
    pub project_name: String,
    pub program_path: PathBuf,
    pub cwd: PathBuf,
    pub frames: Vec<StackFrame>,
    pub active_frame: Option<usize>,
    pub scopes: Vec<Scope>,
    pub locals: Vec<Variable>,
    pub expanded_vars: HashMap<i64, Vec<Variable>>,
    pub watches: Vec<WatchEntry>,
    pub hover_cache: HashMap<String, String>,
    pub supports_hot_reload: bool,
    pending_hot_reload: Option<u64>,
    pending_hover: HashMap<u64, String>,
    pending_watch: HashMap<u64, usize>,
    pending_expand: HashMap<u64, i64>,
    launch_sent: bool,
    configured: bool,
}

impl DebuggerSession {
    pub fn start(
        cmd: &(PathBuf, Vec<String>),
        project_name: String,
        program_path: PathBuf,
        cwd: PathBuf,
        watch_expressions: &[String],
        repaint: Context,
    ) -> io::Result<Self> {
        let client = DapClient::start(cmd, &cwd, repaint)?;
        let mut session = Self::new_without_client(project_name, program_path, cwd, watch_expressions);
        session.client = Some(client);
        session.send_initialize();
        Ok(session)
    }

    fn new_without_client(
        project_name: String,
        program_path: PathBuf,
        cwd: PathBuf,
        watch_expressions: &[String],
    ) -> Self {
        let watches = watch_expressions
            .iter()
            .map(|expr| WatchEntry {
                expression: expr.clone(),
                value: "—".to_string(),
                type_name: String::new(),
                error: false,
            })
            .collect();
        Self {
            client: None,
            state: DebugState::Launching,
            project_name,
            program_path,
            cwd,
            frames: Vec::new(),
            active_frame: None,
            scopes: Vec::new(),
            locals: Vec::new(),
            expanded_vars: HashMap::new(),
            watches,
            hover_cache: HashMap::new(),
            supports_hot_reload: false,
            pending_hot_reload: None,
            pending_hover: HashMap::new(),
            pending_watch: HashMap::new(),
            pending_expand: HashMap::new(),
            launch_sent: false,
            configured: false,
        }
    }

    pub fn is_stopped(&self) -> bool {
        matches!(self.state, DebugState::Stopped { .. })
    }

    pub fn stopped_location(&self) -> Option<(&Path, usize)> {
        match &self.state {
            DebugState::Stopped {
                file: Some(file),
                line,
                ..
            } => Some((file.as_path(), *line)),
            _ => None,
        }
    }

    pub fn current_thread_id(&self) -> Option<i64> {
        match &self.state {
            DebugState::Stopped { thread_id, .. } => Some(*thread_id),
            _ => None,
        }
    }

    pub fn current_frame_id(&self) -> Option<i64> {
        let idx = self.active_frame.unwrap_or(0);
        self.frames.get(idx).map(|f| f.id)
    }

    pub fn send_initialize(&mut self) {
        if let Some(client) = self.client.as_mut() {
            client.request(
                "initialize",
                json!({
                    "clientID": "visualcodesharp",
                    "clientName": "Visual Code Sharp",
                    "adapterID": "coreclr",
                    "pathFormat": "path",
                    "linesStartAt1": true,
                    "columnsStartAt1": true,
                    "supportsVariableType": true,
                }),
            );
        }
    }

    pub fn send_launch(&mut self) {
        if self.launch_sent {
            return;
        }
        self.launch_sent = true;
        if let Some(client) = self.client.as_mut() {
            client.request(
                "launch",
                json!({
                    "name": self.project_name,
                    "type": "coreclr",
                    "request": "launch",
                    "program": self.program_path.to_string_lossy(),
                    "cwd": self.cwd.to_string_lossy(),
                    "console": "internalConsole",
                    "stopAtEntry": false,
                }),
            );
        }
    }

    pub fn send_breakpoints(&mut self, file: &Path, lines_0based: &[usize]) {
        if let Some(client) = self.client.as_mut() {
            let bps: Vec<Value> = lines_0based
                .iter()
                .map(|line| json!({ "line": line + 1 }))
                .collect();
            client.request(
                "setBreakpoints",
                json!({
                    "source": { "path": file.to_string_lossy() },
                    "breakpoints": bps,
                }),
            );
        }
    }

    pub fn send_configuration_done(&mut self) {
        if self.configured {
            return;
        }
        self.configured = true;
        if let Some(client) = self.client.as_mut() {
            client.request("configurationDone", json!({}));
        }
    }

    pub fn send_continue(&mut self) {
        if let Some(thread_id) = self.current_thread_id() {
            if let Some(client) = self.client.as_mut() {
                client.request("continue", json!({ "threadId": thread_id }));
            }
            self.state = DebugState::Running;
            self.hover_cache.clear();
        }
    }

    pub fn send_next(&mut self) {
        if let Some(thread_id) = self.current_thread_id() {
            if let Some(client) = self.client.as_mut() {
                client.request("next", json!({ "threadId": thread_id }));
            }
            self.state = DebugState::Running;
            self.hover_cache.clear();
        }
    }

    pub fn send_step_in(&mut self) {
        if let Some(thread_id) = self.current_thread_id() {
            if let Some(client) = self.client.as_mut() {
                client.request("stepIn", json!({ "threadId": thread_id }));
            }
            self.state = DebugState::Running;
            self.hover_cache.clear();
        }
    }

    pub fn send_step_out(&mut self) {
        if let Some(thread_id) = self.current_thread_id() {
            if let Some(client) = self.client.as_mut() {
                client.request("stepOut", json!({ "threadId": thread_id }));
            }
            self.state = DebugState::Running;
            self.hover_cache.clear();
        }
    }

    pub fn select_frame(&mut self, index: usize) {
        if let Some(frame) = self.frames.get(index) {
            self.active_frame = Some(index);
            let frame_id = frame.id;
            self.scopes.clear();
            self.locals.clear();
            self.expanded_vars.clear();
            self.hover_cache.clear();
            if let Some(client) = self.client.as_mut() {
                client.request("scopes", json!({ "frameId": frame_id }));
            }
            self.refresh_watches();
        }
    }

    pub fn expand_variable(&mut self, variables_reference: i64) {
        if variables_reference <= 0 || self.expanded_vars.contains_key(&variables_reference) {
            return;
        }
        if let Some(client) = self.client.as_mut() {
            let id = client.request(
                "variables",
                json!({ "variablesReference": variables_reference }),
            );
            self.pending_expand.insert(id, variables_reference);
        }
    }

    pub fn request_hover(&mut self, expression: &str) {
        if !self.is_stopped() || expression.is_empty() {
            return;
        }
        if self.hover_cache.contains_key(expression) {
            return;
        }
        let Some(frame_id) = self.current_frame_id() else {
            return;
        };
        if let Some(client) = self.client.as_mut() {
            if self.pending_hover.values().any(|e| e == expression) {
                return;
            }
            let id = client.request(
                "evaluate",
                json!({
                    "expression": expression,
                    "frameId": frame_id,
                    "context": "hover",
                }),
            );
            self.pending_hover.insert(id, expression.to_string());
        }
    }

    pub fn sync_watches(&mut self, expressions: &[String]) {
        self.watches = expressions
            .iter()
            .map(|expr| WatchEntry {
                expression: expr.clone(),
                value: "—".to_string(),
                type_name: String::new(),
                error: false,
            })
            .collect();
        if self.is_stopped() {
            self.refresh_watches();
        }
    }

    pub fn refresh_watches(&mut self) {
        let Some(frame_id) = self.current_frame_id() else {
            return;
        };
        self.pending_watch.clear();
        if let Some(client) = self.client.as_mut() {
            for (idx, watch) in self.watches.iter().enumerate() {
                let id = client.request(
                    "evaluate",
                    json!({
                        "expression": watch.expression,
                        "frameId": frame_id,
                        "context": "watch",
                    }),
                );
                self.pending_watch.insert(id, idx);
            }
        }
    }

    /// Solicita Hot Reload al adaptador si lo soporta; en caso contrario
    /// devuelve `false` para que la UI avise sin romper la sesión (FR-006).
    pub fn request_hot_reload(&mut self) -> bool {
        if !self.supports_hot_reload {
            return false;
        }
        if let Some(client) = self.client.as_mut() {
            let id = client.request("hotReload", json!({}));
            self.pending_hot_reload = Some(id);
            return true;
        }
        false
    }

    pub fn disconnect(&mut self) {
        if let Some(mut client) = self.client.take() {
            client.disconnect();
        }
        self.state = DebugState::Terminated;
    }

    pub fn poll(&mut self) -> Vec<SessionNotice> {
        let events = match self.client.as_mut() {
            Some(client) => client.poll(),
            None => Vec::new(),
        };
        let mut notices = Vec::new();
        for event in &events {
            notices.extend(self.apply_event(event));
        }
        notices
    }

    /// Procesa un evento DAP y actualiza la máquina de estados. Separado del
    /// I/O para poder probarse en pruebas unitarias.
    pub fn apply_event(&mut self, event: &DapEvent) -> Vec<SessionNotice> {
        let mut notices = Vec::new();
        match event {
            DapEvent::Initialized => {
                notices.push(SessionNotice::SendBreakpointsAndDone);
            }
            DapEvent::Stopped { thread_id, reason } => {
                self.state = DebugState::Stopped {
                    thread_id: *thread_id,
                    line: 0,
                    file: None,
                    reason: reason.clone(),
                };
                self.frames.clear();
                self.active_frame = None;
                self.scopes.clear();
                self.locals.clear();
                self.expanded_vars.clear();
                self.hover_cache.clear();
                if let Some(client) = self.client.as_mut() {
                    client.request(
                        "stackTrace",
                        json!({ "threadId": thread_id, "startFrame": 0, "levels": 50 }),
                    );
                }
                notices.push(SessionNotice::Stopped);
            }
            DapEvent::Continued => {
                self.state = DebugState::Running;
                self.hover_cache.clear();
                notices.push(SessionNotice::Continued);
            }
            DapEvent::Output { category, text } => {
                if !text.is_empty() {
                    notices.push(SessionNotice::Log {
                        category: category.clone(),
                        text: text.clone(),
                    });
                }
            }
            DapEvent::Terminated => {
                self.state = DebugState::Terminated;
                notices.push(SessionNotice::Terminated { message: None });
            }
            DapEvent::Exited { code } => {
                notices.push(SessionNotice::Log {
                    category: "console".to_string(),
                    text: format!("El proceso depurado finalizó con código {code}"),
                });
            }
            DapEvent::Closed { error } => {
                if !matches!(self.state, DebugState::Terminated) {
                    self.state = DebugState::Terminated;
                    notices.push(SessionNotice::Terminated {
                        message: error.clone(),
                    });
                }
            }
            DapEvent::Response {
                command,
                request_seq,
                success,
                body,
                message,
            } => {
                match command.as_str() {
                    "initialize" => {
                        if *success {
                            self.supports_hot_reload = body
                                .get("supportsHotReload")
                                .or_else(|| body.get("supportsApplyCodeChanges"))
                                .and_then(Value::as_bool)
                                .unwrap_or(false);
                            self.send_launch();
                        } else {
                            self.state = DebugState::Terminated;
                            notices.push(SessionNotice::Terminated {
                                message: message.clone().or_else(|| {
                                    Some("Falló la inicialización de netcoredbg".into())
                                }),
                            });
                        }
                    }
                    "launch" => {
                        if *success {
                            self.state = DebugState::Running;
                        } else {
                            self.state = DebugState::Terminated;
                            notices.push(SessionNotice::Terminated {
                                message: message.clone().or_else(|| {
                                    Some("No se pudo iniciar el depurador".into())
                                }),
                            });
                        }
                    }
                    "stackTrace" if *success => {
                        self.frames = body
                            .get("stackFrames")
                            .and_then(Value::as_array)
                            .map(|arr| arr.iter().filter_map(parse_stack_frame).collect())
                            .unwrap_or_default();
                        if let Some(top) = self.frames.first() {
                            self.active_frame = Some(0);
                            if let DebugState::Stopped { file, line, .. } = &mut self.state {
                                *file = top.source_path.clone();
                                *line = top.line;
                            }
                            if let Some(path) = &top.source_path {
                                notices.push(SessionNotice::OpenFrame {
                                    path: path.clone(),
                                    line: top.line,
                                });
                            }
                            let frame_id = top.id;
                            if let Some(client) = self.client.as_mut() {
                                client.request("scopes", json!({ "frameId": frame_id }));
                            }
                            self.refresh_watches();
                        }
                    }
                    "scopes" if *success => {
                        self.scopes = body
                            .get("scopes")
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|s| {
                                        Some(Scope {
                                            name: s.get("name")?.as_str()?.to_string(),
                                            variables_reference: s
                                                .get("variablesReference")
                                                .and_then(Value::as_i64)
                                                .unwrap_or(0),
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        self.locals.clear();
                        if let Some(scope) = self
                            .scopes
                            .iter()
                            .find(|s| {
                                s.name.eq_ignore_ascii_case("Locals")
                                    || s.name.eq_ignore_ascii_case("Locales")
                            })
                            .or_else(|| self.scopes.first())
                        {
                            let reference = scope.variables_reference;
                            if reference > 0 {
                                if let Some(client) = self.client.as_mut() {
                                    client.request(
                                        "variables",
                                        json!({ "variablesReference": reference }),
                                    );
                                }
                            }
                        }
                    }
                    "variables" if *success => {
                        let vars: Vec<Variable> = body
                            .get("variables")
                            .and_then(Value::as_array)
                            .map(|arr| arr.iter().filter_map(parse_variable).collect())
                            .unwrap_or_default();
                        if let Some(parent_ref) = self.pending_expand.remove(request_seq) {
                            self.expanded_vars.insert(parent_ref, vars);
                        } else {
                            self.locals = vars;
                        }
                    }
                    "evaluate" => {
                        let result = body
                            .get("result")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        let type_name = body
                            .get("type")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                        if let Some(expr) = self.pending_hover.remove(request_seq) {
                            if *success {
                                self.hover_cache.insert(expr, result);
                                notices.push(SessionNotice::HoverResolved);
                            }
                        } else if let Some(idx) = self.pending_watch.remove(request_seq) {
                            if let Some(entry) = self.watches.get_mut(idx) {
                                if *success {
                                    entry.value = result;
                                    entry.type_name = type_name;
                                    entry.error = false;
                                } else {
                                    entry.value = message
                                        .clone()
                                        .unwrap_or_else(|| "No evaluable".into());
                                    entry.error = true;
                                }
                            }
                        }
                    }
                    "hotReload" | "applyCodeChanges"
                        if self.pending_hot_reload == Some(*request_seq) =>
                    {
                        self.pending_hot_reload = None;
                        if *success {
                            notices.push(SessionNotice::HotReloadResult {
                                ok: true,
                                message: "Cambios aplicados (Hot Reload)".to_string(),
                            });
                        } else {
                            notices.push(SessionNotice::HotReloadResult {
                                ok: false,
                                message: message.clone().unwrap_or_else(|| {
                                    "Hot Reload no está disponible en esta versión de netcoredbg"
                                        .to_string()
                                }),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
        notices
    }
}

fn parse_stack_frame(value: &Value) -> Option<StackFrame> {
    let id = value.get("id")?.as_i64()?;
    let name = value
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("<marco>")
        .to_string();
    let source_path = value
        .get("source")
        .and_then(|s| s.get("path"))
        .and_then(Value::as_str)
        .map(PathBuf::from);
    let line = value
        .get("line")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .saturating_sub(1) as usize;
    let column = value
        .get("column")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .saturating_sub(1) as usize;
    Some(StackFrame {
        id,
        name,
        source_path,
        line,
        column,
    })
}

fn parse_variable(value: &Value) -> Option<Variable> {
    let name = value.get("name")?.as_str()?.to_string();
    let val = value
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let type_name = value
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let variables_reference = value
        .get("variablesReference")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    Some(Variable {
        name,
        value: val,
        type_name,
        variables_reference,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn encode_and_read_message_roundtrip() {
        let msg = json!({ "seq": 1, "type": "request", "command": "initialize" });
        let bytes = encode_message(&msg);
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("Content-Length: "));
        let mut cursor = Cursor::new(bytes);
        let decoded = read_message(&mut cursor).unwrap().unwrap();
        assert_eq!(decoded, msg);
    }

    #[test]
    fn read_message_eof_returns_none() {
        let mut cursor = Cursor::new(Vec::<u8>::new());
        assert!(read_message(&mut cursor).unwrap().is_none());
    }

    #[test]
    fn read_message_rejects_missing_content_length() {
        let mut cursor = Cursor::new(b"\r\n{}".to_vec());
        assert!(read_message(&mut cursor).is_err());
    }

    #[test]
    fn find_netcoredbg_prefers_env_override() {
        let dir = std::env::temp_dir().join(format!("vcs_dap_find_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe_name = if cfg!(windows) {
            "netcoredbg.exe"
        } else {
            "netcoredbg"
        };
        let exe = dir.join(exe_name);
        std::fs::write(&exe, b"").unwrap();
        let found = find_netcoredbg_in(Some(exe.clone()), None).unwrap();
        assert_eq!(found.0, exe);
        assert_eq!(found.1, vec!["--interpreter=vscode".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn session_state_machine_transitions() {
        let mut session = DebuggerSession::new_without_client(
            "HelloWorld".into(),
            PathBuf::from("HelloWorld.dll"),
            PathBuf::from("."),
            &["x".into()],
        );
        assert_eq!(session.state, DebugState::Launching);

        let notices = session.apply_event(&DapEvent::Response {
            command: "initialize".into(),
            request_seq: 1,
            success: true,
            body: json!({ "supportsHotReload": true }),
            message: None,
        });
        assert!(notices.is_empty());
        assert!(session.supports_hot_reload);

        session.apply_event(&DapEvent::Response {
            command: "launch".into(),
            request_seq: 2,
            success: true,
            body: json!({}),
            message: None,
        });
        assert_eq!(session.state, DebugState::Running);

        let notices = session.apply_event(&DapEvent::Stopped {
            thread_id: 7,
            reason: "breakpoint".into(),
        });
        assert!(session.is_stopped());
        assert!(notices.iter().any(|n| matches!(n, SessionNotice::Stopped)));

        session.apply_event(&DapEvent::Response {
            command: "stackTrace".into(),
            request_seq: 3,
            success: true,
            body: json!({
                "stackFrames": [{
                    "id": 100,
                    "name": "Main",
                    "source": { "path": "C:/src/Program.cs" },
                    "line": 12,
                    "column": 5
                }]
            }),
            message: None,
        });
        assert_eq!(session.frames.len(), 1);
        assert_eq!(session.frames[0].line, 11);
        assert_eq!(
            session.stopped_location(),
            Some((Path::new("C:/src/Program.cs"), 11))
        );

        session.apply_event(&DapEvent::Continued);
        assert_eq!(session.state, DebugState::Running);

        let notices = session.apply_event(&DapEvent::Terminated);
        assert_eq!(session.state, DebugState::Terminated);
        assert!(notices
            .iter()
            .any(|n| matches!(n, SessionNotice::Terminated { .. })));
    }

    #[test]
    fn parse_dap_message_handles_event_and_response() {
        let ev = json!({
            "type": "event",
            "event": "stopped",
            "body": { "threadId": 3, "reason": "step" }
        });
        match parse_dap_message(&ev).unwrap() {
            DapEvent::Stopped { thread_id, reason } => {
                assert_eq!(thread_id, 3);
                assert_eq!(reason, "step");
            }
            _ => panic!("se esperaba evento stopped"),
        }

        let resp = json!({
            "type": "response",
            "request_seq": 9,
            "command": "evaluate",
            "success": true,
            "body": { "result": "42", "type": "int" }
        });
        match parse_dap_message(&resp).unwrap() {
            DapEvent::Response {
                command,
                request_seq,
                success,
                body,
                ..
            } => {
                assert_eq!(command, "evaluate");
                assert_eq!(request_seq, 9);
                assert!(success);
                assert_eq!(body.get("result").and_then(Value::as_str), Some("42"));
            }
            _ => panic!("se esperaba response"),
        }
    }
}
