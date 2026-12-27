//! Background process runner for builds, runs, NuGet audit and Android tools.
//!
//! All processes are spawned without a console window on Windows, their output
//! is streamed line by line to the UI, and they can be killed as a process tree.


#![allow(dead_code)]

use std::collections::HashMap;

use std::io::{BufRead, BufReader, Write};

use std::path::{Path, PathBuf};

use std::process::{Command, Stdio};

use std::sync::atomic::{AtomicBool, Ordering};

use std::sync::mpsc::{channel, Receiver, Sender};

use std::sync::Arc;

use std::thread;


use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub enum JobKind {
    Build,
    Publish,
    Rebuild,
    Clean,
    Run,
    Test,
    Audit,
    Restore,
    Outdated,
    PackageUpdate,
    WorkloadInstall,
    AndroidDependencies,
    EmulatorCreate,
    EmulatorStart,
    AvdList,
    ProjectCreate,
    GitClone,
    GitInit,
    GitStatus,
    GitAdd,
    GitCommit,
    GitPull,
    GitPush,
    UpdateCheck,
    UpdateFetch,
    UpdateBuild,
    Other,
}

impl JobKind {
    pub fn label(self) -> &'static str {
        match self {
            JobKind::Build => "Compilación",
            JobKind::Publish => "Publicar",
            JobKind::Rebuild => "Recompilación",
            JobKind::Clean => "Limpieza",
            JobKind::Run => "Ejecución",
            JobKind::Test => "Pruebas",
            JobKind::Audit => "Auditoría NuGet",
            JobKind::Restore => "Restauración NuGet",
            JobKind::Outdated => "Paquetes desactualizados",
            JobKind::PackageUpdate => "Actualización de paquete",
            JobKind::WorkloadInstall => "Carga de trabajo MAUI",
            JobKind::AndroidDependencies => "Dependencias de Android",
            JobKind::EmulatorCreate => "Creación de emulador",
            JobKind::EmulatorStart => "Inicio del emulador",
            JobKind::AvdList => "Lista de emuladores",
            JobKind::ProjectCreate => "Creación de proyecto",
            JobKind::GitClone => "Clonación de repositorio",
            JobKind::GitInit => "Inicialización de Git",
            JobKind::GitStatus => "Estado de Git",
            JobKind::GitAdd => "Preparando cambios de Git",
            JobKind::GitCommit => "Confirmación de Git",
            JobKind::GitPull => "Actualización de Git",
            JobKind::GitPush => "Inserción de Git",
            JobKind::UpdateCheck => "Comprobación de actualizaciones",
            JobKind::UpdateFetch => "Descarga de la actualización",
            JobKind::UpdateBuild => "Instalación de la actualización",
            JobKind::Other => "Proceso",
        }
    }
}

#[derive(Clone, Debug)]

pub enum RunnerEvent {
    Started {
        job: u64,
        kind: JobKind,
        label: String,
    },
    Output {
        job: u64,
        kind: JobKind,
        line: String,
        stderr: bool,
    },
    Finished {
        job: u64,
        kind: JobKind,
        label: String,
        code: Option<i32>,
        success: bool,
        cancelled: bool,
    },
}

struct JobInfo {
    kind: JobKind,
    label: String,
    pid: u32,
    cancelled: Arc<AtomicBool>,
}


pub struct Runner {
    rx: Receiver<RunnerEvent>,
    tx: Sender<RunnerEvent>,
    next_id: u64,
    jobs: HashMap<u64, JobInfo>,
    repaint: eframe::egui::Context,
}

impl Runner {
    pub fn new(repaint: eframe::egui::Context) -> Self {
        let (tx, rx) = channel();
        Self {
            rx,
            tx,
            next_id: 1,
            jobs: HashMap::new(),
            repaint,
        }
    }

    pub fn spawn(
        &mut self,
        kind: JobKind,
        label: impl Into<String>,
        program: &Path,
        args: &[String],
        cwd: Option<&Path>,
        stdin: Option<&str>,
        envs: &[(&str, &str)],
    ) -> std::io::Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        let label = label.into();

        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(if stdin.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .env("DOTNET_NOLOGO", "1")
            .env("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1");
        if let Some(cwd) = cwd {
            command.current_dir(cwd);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = command.spawn()?;
        let pid = child.id();

        if let Some(input) = stdin {
            if let Some(mut pipe) = child.stdin.take() {
                let _ = pipe.write_all(input.as_bytes());
                let _ = pipe.flush();
            }
        }

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let mut readers = Vec::new();

        if let Some(stdout) = stdout {
            readers.push(spawn_reader(
                stdout,
                id,
                kind,
                false,
                self.tx.clone(),
                self.repaint.clone(),
            ));
        }
        if let Some(stderr) = stderr {
            readers.push(spawn_reader(
                stderr,
                id,
                kind,
                true,
                self.tx.clone(),
                self.repaint.clone(),
            ));
        }

        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_waiter = cancelled.clone();
        let tx = self.tx.clone();
        let repaint = self.repaint.clone();
        let label_for_thread = label.clone();
        thread::Builder::new()
            .name(format!("vcs-job-{id}"))
            .spawn(move || {
                let status = child.wait();
                for reader in readers {
                    let _ = reader.join();
                }
                let success = status
                    .as_ref()
                    .map(|status| status.success())
                    .unwrap_or(false)
                    && !cancelled_waiter.load(Ordering::SeqCst);
                let code = status.ok().and_then(|status| status.code());
                let cancelled = cancelled_waiter.load(Ordering::SeqCst);
                let _ = tx.send(RunnerEvent::Finished {
                    job: id,
                    kind,
                    label: label_for_thread,
                    code,
                    success,
                    cancelled,
                });
                repaint.request_repaint();
            })
            .ok();

        self.jobs.insert(
            id,
            JobInfo {
                kind,
                label: label.clone(),
                pid,
                cancelled,
            },
        );
        let _ = self.tx.send(RunnerEvent::Started {
            job: id,
            kind,
            label,
        });
        self.repaint.request_repaint();
        Ok(id)
    }

    /// Ejecuta un proceso con una consola visible del sistema (spec 074): en
    /// Windows usa `CREATE_NEW_CONSOLE`; en otros sistemas hereda los flujos.
    /// No captura la salida y se sigue pudiendo detener por PID.
    pub fn spawn_visible(
        &mut self,
        kind: JobKind,
        label: impl Into<String>,
        program: &Path,
        args: &[String],
        cwd: Option<&Path>,
        envs: &[(&str, &str)],
    ) -> std::io::Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        let label = label.into();
        let mut command = Command::new(program);
        command
            .args(args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
            .env("DOTNET_NOLOGO", "1")
            .env("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1");
        if let Some(cwd) = cwd {
            command.current_dir(cwd);
        }
        for (key, value) in envs {
            command.env(key, value);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
            command.creation_flags(CREATE_NEW_CONSOLE);
        }
        let mut child = command.spawn()?;
        let pid = child.id();
        let cancelled = Arc::new(AtomicBool::new(false));
        let cancelled_waiter = cancelled.clone();
        let tx = self.tx.clone();
        let repaint = self.repaint.clone();
        let label_for_thread = label.clone();
        thread::Builder::new()
            .name(format!("vcs-job-{id}"))
            .spawn(move || {
                let status = child.wait();
                let success = status
                    .as_ref()
                    .map(|status| status.success())
                    .unwrap_or(false)
                    && !cancelled_waiter.load(Ordering::SeqCst);
                let code = status.ok().and_then(|status| status.code());
                let cancelled = cancelled_waiter.load(Ordering::SeqCst);
                let _ = tx.send(RunnerEvent::Finished {
                    job: id,
                    kind,
                    label: label_for_thread,
                    code,
                    success,
                    cancelled,
                });
                repaint.request_repaint();
            })
            .ok();
        self.jobs.insert(
            id,
            JobInfo {
                kind,
                label: label.clone(),
                pid,
                cancelled,
            },
        );
        let _ = self.tx.send(RunnerEvent::Started {
            job: id,
            kind,
            label,
        });
        self.repaint.request_repaint();
        Ok(id)
    }

    pub fn poll(&mut self) -> Vec<RunnerEvent> {
        let mut events = Vec::new();
        while let Ok(event) = self.rx.try_recv() {
            if let RunnerEvent::Finished { job, .. } = &event {
                self.jobs.remove(job);
            }
            events.push(event);
        }
        events
    }

    pub fn is_active(&self) -> bool {
        !self.jobs.is_empty()
    }

    pub fn is_kind_active(&self, kind: JobKind) -> bool {
        self.jobs.values().any(|job| job.kind == kind)
    }

    pub fn active_jobs(&self) -> Vec<(u64, JobKind, String)> {
        let mut jobs = self
            .jobs
            .iter()
            .map(|(id, job)| (*id, job.kind, job.label.clone()))
            .collect::<Vec<_>>();
        jobs.sort_by_key(|(id, _, _)| *id);
        jobs
    }

    pub fn stop(&mut self, job: u64) -> bool {
        let Some(job) = self.jobs.get(&job) else {
            return false;
        };
        job.cancelled.store(true, Ordering::SeqCst);
        kill_tree(job.pid);
        self.repaint.request_repaint();
        true
    }

    pub fn stop_all(&mut self) {
        let ids = self.jobs.keys().copied().collect::<Vec<_>>();
        for id in ids {
            self.stop(id);
        }
    }

    pub fn stop_kind(&mut self, kind: JobKind) {
        let ids = self
            .jobs
            .iter()
            .filter(|(_, job)| job.kind == kind)
            .map(|(id, _)| *id)
            .collect::<Vec<_>>();
        for id in ids {
            self.stop(id);
        }
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop_all();
    }
}

fn spawn_reader<R: std::io::Read + Send + 'static>(
    pipe: R,
    job: u64,
    kind: JobKind,
    stderr: bool,
    tx: Sender<RunnerEvent>,
    repaint: eframe::egui::Context,
) -> thread::JoinHandle<()> {
    thread::Builder::new()
        .name(format!("vcs-job-{job}-{}", if stderr { "err" } else { "out" }))
        .spawn(move || {
            let reader = BufReader::new(pipe);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                let line = strip_ansi(&line);
                let line = line.trim_end_matches('\r').to_string();
                let _ = tx.send(RunnerEvent::Output {
                    job,
                    kind,
                    line,
                    stderr,
                });
                repaint.request_repaint();
            }
        })
        .unwrap_or_else(|_| thread::spawn(|| {}))
}

fn kill_tree(pid: u32) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}


pub fn strip_ansi(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' {
            match chars.peek() {
                Some('[') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if ('@'..='~').contains(&next) {
                            break;
                        }
                    }
                }
                Some(']') => {
                    chars.next();
                    for next in chars.by_ref() {
                        if next == '\u{7}' {
                            break;
                        }
                    }
                }
                _ => {}
            }
        } else {
            result.push(ch);
        }
    }
    result
}

// ------------------------------------------------------------------ build diagnostics

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

impl DiagnosticSeverity {
    pub fn label(self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Warning => "advertencia",
            DiagnosticSeverity::Info => "información",
        }
    }
}

#[derive(Clone, Debug)]

pub struct BuildDiagnostic {
    pub path: Option<PathBuf>,
    pub line: usize,
    pub col: usize,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,
    pub message: String,
    pub project: Option<String>,
}


pub fn parse_build_line(line: &str) -> Option<BuildDiagnostic> {
    let line = line.trim();
    if line.is_empty() {
        return None;
    }

    let markers = [
        (": error ", DiagnosticSeverity::Error),
        (": warning ", DiagnosticSeverity::Warning),
        (": info ", DiagnosticSeverity::Info),
    ];
    for (marker, severity) in markers {
        if let Some(index) = line.find(marker) {
            let location = &line[..index];
            let rest = &line[index + marker.len()..];
            return parse_diagnostic_parts(Some(location), rest, severity);
        }
    }

    // Messages without a source location, e.g. "error NETSDK1045: ...".
    for (prefix, severity) in [
        ("error ", DiagnosticSeverity::Error),
        ("warning ", DiagnosticSeverity::Warning),
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            if rest.contains(':') {
                return parse_diagnostic_parts(None, rest, severity);
            }
        }
    }
    None
}

fn parse_diagnostic_parts(
    location: Option<&str>,
    rest: &str,
    severity: DiagnosticSeverity,
) -> Option<BuildDiagnostic> {
    let mut message = rest.trim().to_string();
    let mut project = None;
    if message.ends_with(']') {
        if let Some(start) = message.rfind(" [") {
            project = Some(message[start + 2..message.len() - 1].to_string());
            message.truncate(start);
        }
    }

    let (code, message) = split_code(&message);

    let mut path = None;
    let mut line_no = 0;
    let mut column = 0;
    if let Some(location) = location {
        let location = location.trim();
        if let Some(open) = location.rfind('(') {
            if let Some(close) = location[open..].find(')') {
                let inside = &location[open + 1..open + close];
                let mut parts = inside.split(',');
                line_no = parts.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                column = parts.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
                let file = location[..open].trim();
                if !file.is_empty() {
                    path = Some(PathBuf::from(file));
                }
            }
        } else if !location.is_empty() {
            path = Some(PathBuf::from(location));
        }
    }

    Some(BuildDiagnostic {
        path,
        line: line_no,
        col: column,
        severity,
        code,
        message,
        project,
    })
}

fn split_code(message: &str) -> (Option<String>, String) {
    let Some(colon) = message.find(':') else {
        return (None, message.to_string());
    };
    let candidate = message[..colon].trim();
    let valid = !candidate.is_empty()
        && candidate.len() <= 16
        && candidate.chars().any(|c| c.is_ascii_digit())
        && candidate
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if valid {
        (
            Some(candidate.to_string()),
            message[colon + 1..].trim().to_string(),
        )
    } else {
        (None, message.to_string())
    }
}

// ------------------------------------------------------------------ NuGet vulnerabilities

#[derive(Clone, Debug)]

pub struct VulnerablePackage {
    pub project: String,
    pub framework: String,
    pub id: String,
    pub version: String,
    pub severity: String,
    pub advisory_url: Option<String>,
}


pub fn parse_vulnerabilities(output: &str) -> Vec<VulnerablePackage> {
    let Some(start) = output.find('{') else {
        return Vec::new();
    };
    let Some(end) = output.rfind('}') else {
        return Vec::new();
    };
    if end <= start {
        return Vec::new();
    }
    let Ok(value) = serde_json::from_str::<Value>(&output[start..=end]) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    let Some(projects) = value.get("projects").and_then(Value::as_array) else {
        return result;
    };
    for project in projects {
        let project_name = project
            .get("path")
            .and_then(Value::as_str)
            .and_then(|path| Path::new(path).file_stem())
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "Proyecto".into());
        let Some(frameworks) = project.get("frameworks").and_then(Value::as_array) else {
            continue;
        };
        for framework in frameworks {
            let framework_name = framework
                .get("framework")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            for key in ["topLevelPackages", "transitivePackages"] {
                let Some(packages) = framework.get(key).and_then(Value::as_array) else {
                    continue;
                };
                for package in packages {
                    let id = package
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let version = package
                        .get("resolvedVersion")
                        .or_else(|| package.get("requestedVersion"))
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    let Some(vulnerabilities) = package
                        .get("vulnerabilities")
                        .and_then(Value::as_array)
                    else {
                        continue;
                    };
                    for vulnerability in vulnerabilities {
                        let severity = vulnerability
                            .get("severity")
                            .and_then(Value::as_str)
                            .unwrap_or("Unknown")
                            .to_string();
                        let advisory_url = vulnerability
                            .get("advisoryurl")
                            .or_else(|| vulnerability.get("advisoryUrl"))
                            .and_then(Value::as_str)
                            .map(str::to_string);
                        result.push(VulnerablePackage {
                            project: project_name.clone(),
                            framework: framework_name.clone(),
                            id: id.clone(),
                            version: version.clone(),
                            severity,
                            advisory_url,
                        });
                    }
                }
            }
        }
    }
    result
}


pub fn severity_color(severity: &str) -> eframe::egui::Color32 {
    match severity.to_lowercase().as_str() {
        "critical" => crate::theme::current().error,
        "high" => eframe::egui::Color32::from_rgb(0xF1, 0x7A, 0x4E),
        "moderate" | "medium" => crate::theme::current().warning,
        _ => crate::theme::current().info,
    }
}

/// Lanza un adaptador DAP (`netcoredbg`) en segundo plano con stdin/stdout/
/// stderr por tuberías y sin ventana de consola en Windows (spec 077, FR-001).
pub fn spawn_debug_adapter(
    program: &Path,
    args: &[String],
    cwd: Option<&Path>,
) -> std::io::Result<std::process::Child> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command.spawn()
}
