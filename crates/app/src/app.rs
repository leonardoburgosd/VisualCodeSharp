//! Main application: chrome, explorer, tabs, completion popup and sidecar lifecycle.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, RichText, Stroke, Vec2};
use serde_json::{json, Value};

use vcs_core::Document;
use vcs_csharp::{
    completion_items, workspace_info, CompletionItem, Diagnostic, Event as SidecarEvent, Sidecar,
};

use crate::editor::{self, CompletionAction};
use crate::highlight::{HighlightState, Highlighter, COL_TEXT};

const CHROME_BG: Color32 = Color32::from_rgb(0x25, 0x25, 0x26);
const MENU_BG: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x30);
const TEXT: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
const TEXT_DIM: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x9A);
const ACCENT: Color32 = Color32::from_rgb(0x00, 0x78, 0xD7);
const BORDER: Color32 = Color32::from_rgb(0x3F, 0x3F, 0x46);
const WARN: Color32 = Color32::from_rgb(0xE5, 0xB7, 0x3B);
const ERROR: Color32 = Color32::from_rgb(0xF1, 0x4E, 0x4E);
const POPUP_BG: Color32 = Color32::from_rgb(0x25, 0x25, 0x26);
const POPUP_HOVER: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x30);
const POPUP_SELECTED: Color32 = Color32::from_rgb(0x04, 0x3E, 0x6B);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiAction {
    OpenFolder,
    OpenSolution,
    Save,
    SaveAll,
    CloseTab,
    Quit,
    Undo,
    Redo,
    ToggleProblems,
    ToggleOutput,
    ClearLogs,
    RequestCompletion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BottomTab {
    Problems,
    Output,
}

struct FileNode {
    name: String,
    path: PathBuf,
    is_dir: bool,
    children: Vec<FileNode>,
}

struct WorkspaceState {
    root: PathBuf,
    solution_path: Option<String>,
    projects: Vec<String>,
    tree: Vec<FileNode>,
}

enum Pending {
    Initialize,
    OpenWorkspace { root: PathBuf },
    DidOpen { path: PathBuf },
    Completion { seq: u64, explicit: bool },
}

struct CompletionState {
    items: Vec<CompletionItem>,
    /// Index into the *filtered* list.
    selected: usize,
    #[allow(dead_code)]
    explicit: bool,
    #[allow(dead_code)]
    seq: u64,
}

pub struct App {
    sidecar: Option<Sidecar>,
    sidecar_status: String,
    pending: HashMap<u64, Pending>,
    workspace: Option<WorkspaceState>,
    workspace_loaded: bool,
    workspace_loading: bool,
    docs: Vec<Document>,
    active: Option<usize>,
    synced: HashSet<String>,
    diagnostics: HashMap<String, Vec<Diagnostic>>,
    completion: Option<CompletionState>,
    completion_seq: u64,
    highlighter: Highlighter,
    highlight: HighlightState,
    highlight_key: Option<(String, u64)>,
    logs: Vec<String>,
    status: String,
    bottom_tab: BottomTab,
    bottom_visible: bool,
    started: Instant,
    initial_path: Option<PathBuf>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        configure_style(&cc.egui_ctx);
        Self {
            initial_path,
            sidecar: None,
            sidecar_status: "Roslyn: sin iniciar".into(),
            pending: HashMap::new(),
            workspace: None,
            workspace_loaded: false,
            workspace_loading: false,
            docs: Vec::new(),
            active: None,
            synced: HashSet::new(),
            diagnostics: HashMap::new(),
            completion: None,
            completion_seq: 0,
            highlighter: Highlighter::new(),
            highlight: HighlightState::default(),
            highlight_key: None,
            logs: vec!["VisualCodeSharp 0.1.0 — Fase 1 (PoC)".into()],
            status: "Listo. Abre una carpeta o una solución para empezar.".into(),
            bottom_tab: BottomTab::Problems,
            bottom_visible: false,
            started: Instant::now(),
        }
    }

    fn log(&mut self, message: impl Into<String>) {
        let line = format!("[{:7.2}s] {}", self.started.elapsed().as_secs_f32(), message.into());
        eprintln!("{line}");
        self.logs.push(line);
        if self.logs.len() > 1000 {
            self.logs.remove(0);
        }
    }

    // ------------------------------------------------------------------ actions

    fn process_actions(&mut self, ctx: &egui::Context, actions: Vec<UiAction>) {
        let mut repaint = false;
        for action in actions {
            repaint = true;
            match action {
                UiAction::OpenFolder => {
                    if let Some(folder) = rfd::FileDialog::new()
                        .set_title("Abrir carpeta")
                        .pick_folder()
                    {
                        self.open_workspace_path(folder, ctx);
                    }
                }
                UiAction::OpenSolution => {
                    if let Some(file) = rfd::FileDialog::new()
                        .set_title("Abrir solución o proyecto")
                        .add_filter("Solución o proyecto C#", &["sln", "slnx", "csproj"])
                        .pick_file()
                    {
                        self.open_workspace_path(file, ctx);
                    }
                }
                UiAction::Save => self.save_active(),
                UiAction::SaveAll => self.save_all(),
                UiAction::CloseTab => {
                    if let Some(idx) = self.active {
                        self.close_tab(idx);
                    }
                }
                UiAction::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                UiAction::Undo => self.history(true),
                UiAction::Redo => self.history(false),
                UiAction::ToggleProblems => {
                    if self.bottom_visible && self.bottom_tab == BottomTab::Problems {
                        self.bottom_visible = false;
                    } else {
                        self.bottom_tab = BottomTab::Problems;
                        self.bottom_visible = true;
                    }
                }
                UiAction::ToggleOutput => {
                    if self.bottom_visible && self.bottom_tab == BottomTab::Output {
                        self.bottom_visible = false;
                    } else {
                        self.bottom_tab = BottomTab::Output;
                        self.bottom_visible = true;
                    }
                }
                UiAction::ClearLogs => self.logs.clear(),
                UiAction::RequestCompletion => {
                    self.request_completion(true);
                }
            }
        }
        if repaint {
            ctx.request_repaint();
        }
    }

    fn save_active(&mut self) {
        let Some(idx) = self.active else { return };
        let path = self.docs[idx].path.clone();
        match self.docs[idx].save() {
            Ok(()) => {
                self.log(format!("Guardado: {}", path.display()));
                self.status = format!("Guardado {}", path.display());
            }
            Err(err) => {
                self.log(format!("Error al guardar {}: {err}", path.display()));
                self.status = format!("Error al guardar {}", path.display());
            }
        }
    }

    fn save_all(&mut self) {
        for idx in 0..self.docs.len() {
            if self.docs[idx].dirty {
                let path = self.docs[idx].path.clone();
                match self.docs[idx].save() {
                    Ok(()) => self.log(format!("Guardado: {}", path.display())),
                    Err(err) => self.log(format!("Error al guardar {}: {err}", path.display())),
                }
            }
        }
        self.status = "Todos los archivos guardados".into();
    }

    fn history(&mut self, undo: bool) {
        let Some(idx) = self.active else { return };
        let changed = if undo {
            self.docs[idx].undo()
        } else {
            self.docs[idx].redo()
        };
        if changed {
            self.highlight_key = None;
            self.completion = None;
            self.completion_seq += 1;
            self.send_document_for_active();
            self.status = if undo {
                "Deshacer".into()
            } else {
                "Rehacer".into()
            };
        }
    }

    // ------------------------------------------------------------------ workspace / sidecar

    fn ensure_sidecar(&mut self, ctx: &egui::Context) {
        if self.sidecar.is_some() {
            return;
        }
        let Some(dll) = vcs_csharp::locate_sidecar() else {
            self.sidecar_status = "Roslyn: sidecar no encontrado".into();
            self.log("No se encontró RoslynBridge.dll. Compila src-dotnet/RoslynBridge o define VCS_SIDECAR.");
            return;
        };
        let (dotnet, root) = vcs_csharp::find_dotnet();
        let repaint_ctx = ctx.clone();
        match Sidecar::spawn(&dotnet, &dll, root.as_deref(), move || {
            repaint_ctx.request_repaint();
        }) {
            Ok(mut sidecar) => {
                let id = sidecar.request("initialize", json!({}));
                self.pending.insert(id, Pending::Initialize);
                self.sidecar_status = "Roslyn: iniciando...".into();
                self.log(format!(
                    "Sidecar iniciado: {} (dotnet: {})",
                    dll.display(),
                    dotnet.display()
                ));
                self.sidecar = Some(sidecar);
            }
            Err(err) => {
                self.sidecar_status = "Roslyn: error de arranque".into();
                self.log(format!("No se pudo iniciar el sidecar: {err}"));
            }
        }
    }

    fn open_workspace_path(&mut self, path: PathBuf, ctx: &egui::Context) {
        let path = normalize_path(&path);
        let root = if path.is_dir() {
            path.clone()
        } else {
            path.parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| path.clone())
        };
        let tree = build_tree(&root, 0);
        self.workspace = Some(WorkspaceState {
            root: root.clone(),
            solution_path: None,
            projects: Vec::new(),
            tree,
        });
        self.workspace_loaded = false;
        self.workspace_loading = true;
        self.synced.clear();
        self.diagnostics.clear();
        self.completion = None;
        self.completion_seq += 1;
        self.status = format!("Cargando {}...", path.display());
        self.log(format!("Abriendo workspace: {}", path.display()));

        self.ensure_sidecar(ctx);
        let params = json!({ "path": path.to_string_lossy() });
        let request = self
            .sidecar
            .as_mut()
            .map(|sc| sc.request("workspace/open", params));
        if let Some(id) = request {
            self.pending.insert(id, Pending::OpenWorkspace { root });
            self.sidecar_status = "Roslyn: cargando solución...".into();
        } else {
            self.workspace_loading = false;
            self.status = "Roslyn no está disponible".into();
        }
    }

    fn sync_open_documents(&mut self) {
        let paths: Vec<PathBuf> = self.docs.iter().map(|d| d.path.clone()).collect();
        for path in paths {
            self.send_document(path);
        }
    }

    fn send_document_for_active(&mut self) {
        if let Some(idx) = self.active {
            if let Some(doc) = self.docs.get(idx) {
                let path = doc.path.clone();
                self.send_document(path);
            }
        }
    }

    fn send_document(&mut self, path: PathBuf) {
        if !self.workspace_loaded {
            return;
        }
        let key = path_key(&path);
        let Some(idx) = self.docs.iter().position(|d| path_key(&d.path) == key) else {
            return;
        };
        let was_synced = self.synced.contains(&key);
        let norm = normalize_path(&self.docs[idx].path);
        let method = if was_synced {
            "textDocument/didChange"
        } else {
            "textDocument/didOpen"
        };
        let params = json!({
            "path": norm.to_string_lossy(),
            "text": self.docs[idx].text(),
        });
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(method, params);
        self.pending.insert(id, Pending::DidOpen { path });
        self.synced.insert(key);
    }

    fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        let norm = normalize_path(&path);
        let key = path_key(&norm);
        if let Some(idx) = self.docs.iter().position(|d| path_key(&d.path) == key) {
            self.switch_to(idx);
            ctx.request_repaint();
            return;
        }
        match Document::open(&norm) {
            Ok(doc) => {
                self.log(format!("Abierto: {}", norm.display()));
                self.docs.push(doc);
                let idx = self.docs.len() - 1;
                self.active = Some(idx);
                self.highlight_key = None;
                self.completion = None;
                self.completion_seq += 1;
                self.send_document(norm);
                ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
            }
            Err(err) => {
                self.log(format!("No se pudo abrir {}: {err}", norm.display()));
                self.status = format!("Error al abrir {}", norm.display());
            }
        }
        ctx.request_repaint();
    }

    fn switch_to(&mut self, idx: usize) {
        if Some(idx) != self.active {
            self.active = Some(idx);
            self.completion = None;
            self.completion_seq += 1;
            self.highlight_key = None;
        }
    }

    fn close_tab(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        let removed = self.docs.remove(idx);
        self.synced.remove(&path_key(&removed.path));
        self.completion = None;
        self.completion_seq += 1;
        self.highlight_key = None;
        self.active = match self.active {
            Some(a) if a == idx => {
                if self.docs.is_empty() {
                    None
                } else {
                    Some(a.min(self.docs.len() - 1))
                }
            }
            Some(a) if a > idx => Some(a - 1),
            other => other,
        };
    }

    // ------------------------------------------------------------------ completion

    fn request_completion(&mut self, explicit: bool) {
        let Some(idx) = self.active else { return };
        if !self.workspace_loaded {
            return;
        }
        let key = path_key(&self.docs[idx].path);
        if !self.synced.contains(&key) {
            return;
        }
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        self.completion_seq += 1;
        let seq = self.completion_seq;
        let doc = &self.docs[idx];
        let (line, character) = doc.char_to_roslyn_pos(doc.cursor);
        let norm = normalize_path(&doc.path);
        let id = sidecar.request(
            "textDocument/completion",
            json!({
                "path": norm.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(
            id,
            Pending::Completion {
                seq,
                explicit,
            },
        );
        if let Some(comp) = self.completion.as_mut() {
            comp.selected = 0;
            comp.explicit = explicit;
            comp.seq = seq;
        }
    }

    fn accept_completion(&mut self) {
        let Some(idx) = self.active else {
            self.completion = None;
            return;
        };
        let Some(comp) = self.completion.take() else {
            return;
        };
        self.completion_seq += 1;
        let filtered = {
            let doc = &self.docs[idx];
            filtered_completion_indices(doc, &comp)
        };
        if filtered.is_empty() {
            return;
        }
        let chosen = comp.selected.min(filtered.len() - 1);
        let insert_text = comp.items[filtered[chosen]].insert_text.clone();
        if insert_text.is_empty() {
            return;
        }
        let doc = &mut self.docs[idx];
        let cursor = doc.cursor;
        let (start, _) = doc.word_before(cursor);
        doc.replace_range(start, cursor, &insert_text);
        self.send_document_for_active();
    }

    fn invalidate_completion(&mut self) {
        self.completion = None;
        self.completion_seq += 1;
    }

    // ------------------------------------------------------------------ events

    fn handle_event(&mut self, event: SidecarEvent) {
        match event {
            SidecarEvent::Response { id, result } => {
                let Some(pending) = self.pending.remove(&id) else {
                    return;
                };
                match pending {
                    Pending::Initialize => match result {
                        Ok(_) => {
                            self.sidecar_status = "Roslyn: listo".into();
                            self.log("Sidecar inicializado");
                        }
                        Err(err) => self.log(format!("initialize: {err}")),
                    },
                    Pending::OpenWorkspace { root } => {
                        self.workspace_loading = false;
                        match result {
                            Ok(value) => {
                                let info = workspace_info(&value);
                                self.workspace_loaded = true;
                                self.sidecar_status = "Roslyn: listo".into();
                                if let Some(ws) = self.workspace.as_mut() {
                                    if ws.root == root {
                                        ws.solution_path = info.solution_path.clone();
                                        ws.projects = info.projects.clone();
                                    }
                                }
                                if let Some(message) = &info.message {
                                    self.log(format!("Workspace: {message}"));
                                }
                                self.log(format!(
                                    "Workspace cargado: {} proyecto(s) [{}], {} documento(s)",
                                    info.projects.len(),
                                    info.projects.join(", "),
                                    info.document_count.unwrap_or(0)
                                ));
                                self.status = if info.projects.is_empty() {
                                    "Sin proyectos C# cargados (puedes editar archivos, pero sin IntelliSense)".into()
                                } else {
                                    format!(
                                        "Proyectos: {} · {} archivo(s) abierto(s)",
                                        info.projects.join(", "),
                                        self.docs.len()
                                    )
                                };
                                self.sync_open_documents();
                            }
                            Err(err) => {
                                self.workspace_loaded = false;
                                self.sidecar_status = "Roslyn: error".into();
                                self.status = "Error al cargar la solución".into();
                                self.log(format!("workspace/open: {err}"));
                            }
                        }
                    }
                    Pending::DidOpen { path } => {
                        if let Err(err) = result {
                            self.log(format!("didOpen {}: {err}", path.display()));
                        }
                    }
                    Pending::Completion { seq, explicit } => {
                        if seq != self.completion_seq {
                            return; // stale response
                        }
                        match result {
                            Ok(value) => {
                                let parsed = completion_items(&value);
                                if parsed.items.is_empty() {
                                    if explicit {
                                        self.status = "Sin sugerencias en esta posición".into();
                                    }
                                    self.completion = None;
                                } else {
                                    self.completion = Some(CompletionState {
                                        items: parsed.items,
                                        selected: 0,
                                        explicit,
                                        seq,
                                    });
                                }
                            }
                            Err(err) => {
                                self.log(format!("completion: {err}"));
                                self.completion = None;
                            }
                        }
                    }
                }
            }
            SidecarEvent::Notification { method, params } => match method.as_str() {
                "textDocument/publishDiagnostics" => {
                    let path = params
                        .get("path")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let diags: Vec<Diagnostic> = params
                        .get("diagnostics")
                        .and_then(|value| serde_json::from_value(value.clone()).ok())
                        .unwrap_or_default();
                    self.diagnostics.insert(path_key(Path::new(path)), diags);
                }
                "window/logMessage" => {
                    let level = params
                        .get("level")
                        .and_then(Value::as_str)
                        .unwrap_or("info");
                    let message = params
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    self.log(format!("[roslyn/{level}] {message}"));
                }
                _ => {}
            },
            SidecarEvent::Exited => {
                self.sidecar_status = "Roslyn: finalizado".into();
                self.workspace_loaded = false;
                self.sidecar = None;
                self.log("El sidecar Roslyn terminó inesperadamente");
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Drain sidecar events.
        let mut events = Vec::new();
        if let Some(sidecar) = &self.sidecar {
            while let Some(event) = sidecar.try_recv() {
                events.push(event);
            }
        }
        for event in events {
            self.handle_event(event);
        }

        let mut actions: Vec<UiAction> = Vec::new();
        let mut needs_repaint = false;

        // 1b. Open the path passed on the command line (folder, solution, project or .cs file).
        if let Some(path) = self.initial_path.take() {
            let is_cs = path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| ext.eq_ignore_ascii_case("cs"))
                .unwrap_or(false);
            if is_cs {
                if let Some(parent) = path.parent() {
                    self.open_workspace_path(parent.to_path_buf(), ctx);
                }
                self.open_file(path, ctx);
            } else {
                self.open_workspace_path(path, ctx);
            }
            needs_repaint = true;
        }

        // 2. Global shortcuts (VS-like defaults).
        let cmd = egui::Modifiers {
            command: true,
            ..Default::default()
        };
        let cmd_shift = egui::Modifiers {
            command: true,
            shift: true,
            ..Default::default()
        };
        ctx.input_mut(|input| {
            let mut check = |modifiers: egui::Modifiers, key: egui::Key, action: UiAction| {
                if input.consume_shortcut(&egui::KeyboardShortcut::new(modifiers, key)) {
                    actions.push(action);
                }
            };
            check(cmd, egui::Key::O, UiAction::OpenFolder);
            check(cmd_shift, egui::Key::O, UiAction::OpenSolution);
            check(cmd, egui::Key::S, UiAction::Save);
            check(cmd_shift, egui::Key::S, UiAction::SaveAll);
            check(cmd, egui::Key::W, UiAction::CloseTab);
            check(cmd, egui::Key::Z, UiAction::Undo);
            check(cmd, egui::Key::Y, UiAction::Redo);
            check(cmd, egui::Key::Space, UiAction::RequestCompletion);
        });

        // 3. Menu bar.
        egui::TopBottomPanel::top("vcs_menu")
            .frame(
                egui::Frame::NONE
                    .fill(MENU_BG)
                    .inner_margin(egui::Margin::symmetric(6, 3)),
            )
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.menu_button("Archivo", |ui| {
                        if ui.button("Abrir carpeta...            Ctrl+O").clicked() {
                            actions.push(UiAction::OpenFolder);
                            ui.close_menu();
                        }
                        if ui
                            .button("Abrir solución o proyecto...  Ctrl+Shift+O")
                            .clicked()
                        {
                            actions.push(UiAction::OpenSolution);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Guardar                     Ctrl+S").clicked() {
                            actions.push(UiAction::Save);
                            ui.close_menu();
                        }
                        if ui.button("Guardar todo                Ctrl+Shift+S").clicked() {
                            actions.push(UiAction::SaveAll);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Cerrar pestaña              Ctrl+W").clicked() {
                            actions.push(UiAction::CloseTab);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Salir").clicked() {
                            actions.push(UiAction::Quit);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Edición", |ui| {
                        if ui.button("Deshacer   Ctrl+Z").clicked() {
                            actions.push(UiAction::Undo);
                            ui.close_menu();
                        }
                        if ui.button("Rehacer    Ctrl+Y").clicked() {
                            actions.push(UiAction::Redo);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Autocompletar   Ctrl+Space").clicked() {
                            actions.push(UiAction::RequestCompletion);
                            ui.close_menu();
                        }
                    });
                    ui.menu_button("Ver", |ui| {
                        if ui.button("Panel de problemas").clicked() {
                            actions.push(UiAction::ToggleProblems);
                            ui.close_menu();
                        }
                        if ui.button("Panel de salida").clicked() {
                            actions.push(UiAction::ToggleOutput);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Limpiar salida").clicked() {
                            actions.push(UiAction::ClearLogs);
                            ui.close_menu();
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some(ws) = &self.workspace {
                            let name = ws
                                .solution_path
                                .as_deref()
                                .and_then(|p| Path::new(p).file_name())
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "sin solución".into());
                            ui.label(
                                RichText::new(format!("{}  ·  {}", name, ws.root.display()))
                                    .color(TEXT_DIM)
                                    .size(12.0),
                            );
                        }
                    });
                });
            });

        // 4. Status bar (outermost bottom).
        egui::TopBottomPanel::bottom("vcs_status")
            .exact_height(26.0)
            .frame(
                egui::Frame::NONE
                    .fill(ACCENT)
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&self.status)
                            .color(Color32::WHITE)
                            .size(12.0),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(&self.sidecar_status)
                                .color(Color32::WHITE)
                                .size(12.0),
                        );
                        ui.label(RichText::new("|").color(Color32::WHITE).size(12.0));
                        if let Some(doc) = self.active.and_then(|idx| self.docs.get(idx)) {
                            let (line, col) = doc.char_to_line_col(doc.cursor);
                            ui.label(
                                RichText::new(format!("Ln {}, Col {}", line + 1, col + 1))
                                    .color(Color32::WHITE)
                                    .size(12.0),
                            );
                            ui.label(RichText::new("|").color(Color32::WHITE).size(12.0));
                        }
                        ui.label(RichText::new("C#").color(Color32::WHITE).size(12.0));
                    });
                });
            });

        let mut open_at: Option<(PathBuf, usize, usize)> = None;

        // 5. Bottom panel (Problems / Output).
        if self.bottom_visible {
            egui::TopBottomPanel::bottom("vcs_bottom")
                .resizable(true)
                .default_height(180.0)
                .height_range(80.0..=520.0)
                .frame(
                    egui::Frame::NONE
                        .fill(CHROME_BG)
                        .inner_margin(egui::Margin::symmetric(8, 6)),
                )
                .show(ctx, |ui| {
                    let problem_count: usize = self
                        .diagnostics
                        .values()
                        .flat_map(|diags| diags.iter())
                        .filter(|d| d.severity != "hidden")
                        .count();
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(
                                self.bottom_tab == BottomTab::Problems,
                                format!("Problemas ({problem_count})"),
                            )
                            .clicked()
                        {
                            self.bottom_tab = BottomTab::Problems;
                        }
                        if ui
                            .selectable_label(self.bottom_tab == BottomTab::Output, "Salida")
                            .clicked()
                        {
                            self.bottom_tab = BottomTab::Output;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                self.bottom_visible = false;
                            }
                            if self.bottom_tab == BottomTab::Output && ui.small_button("Limpiar").clicked() {
                                self.logs.clear();
                            }
                        });
                    });
                    ui.separator();
                    match self.bottom_tab {
                        BottomTab::Problems => {
                            let mut entries: Vec<(String, &Diagnostic)> = Vec::new();
                            for (key, diags) in &self.diagnostics {
                                for diag in diags {
                                    if diag.severity != "hidden" {
                                        entries.push((key.clone(), diag));
                                    }
                                }
                            }
                            entries.sort_by(|a, b| {
                                a.0.cmp(&b.0)
                                    .then(a.1.line.cmp(&b.1.line))
                                    .then(a.1.col.cmp(&b.1.col))
                            });
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if entries.is_empty() {
                                        ui.label(
                                            RichText::new("Sin problemas detectados.")
                                                .color(TEXT_DIM)
                                                .size(12.5),
                                        );
                                    }
                                    for (key, diag) in &entries {
                                        let (icon, color) = match diag.severity.as_str() {
                                            "error" => ("✖", ERROR),
                                            "warning" => ("⚠", WARN),
                                            _ => ("ℹ", Color32::from_rgb(0x4F, 0xC1, 0xFF)),
                                        };
                                        let file = Path::new(key)
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| key.clone());
                                        let text = format!(
                                            "{icon}  {file}  {}  [{}]  (L{}, C{})",
                                            diag.message,
                                            diag.code.as_deref().unwrap_or(""),
                                            diag.line + 1,
                                            diag.col + 1
                                        );
                                        let resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(text).color(color).size(12.5),
                                            )
                                            .sense(egui::Sense::click()),
                                        );
                                        if resp.clicked() {
                                            open_at = Some((
                                                PathBuf::from(key),
                                                diag.line,
                                                diag.col,
                                            ));
                                        }
                                    }
                                });
                        }
                        BottomTab::Output => {
                            egui::ScrollArea::vertical()
                                .auto_shrink([false, false])
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    for line in &self.logs {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(line)
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(TEXT_DIM),
                                            )
                                            .selectable(true),
                                        );
                                    }
                                });
                        }
                    }
                });
        }

        let mut open_file_req: Option<PathBuf> = None;

        // 6. Solution explorer.
        if let Some(ws) = &self.workspace {
            let active_key = self
                .active
                .and_then(|idx| self.docs.get(idx))
                .map(|doc| path_key(&doc.path));
            egui::SidePanel::left("vcs_explorer")
                .resizable(true)
                .default_width(260.0)
                .width_range(160.0..=480.0)
                .frame(
                    egui::Frame::NONE
                        .fill(CHROME_BG)
                        .inner_margin(egui::Margin::symmetric(6, 6)),
                )
                .show(ctx, |ui| {
                    let root_name = ws
                        .root
                        .file_name()
                        .map(|n| n.to_string_lossy().to_uppercase())
                        .unwrap_or_else(|| "EXPLORADOR".into());
                    ui.label(
                        RichText::new(format!("EXPLORADOR · {root_name}"))
                            .color(TEXT_DIM)
                            .size(11.0)
                            .strong(),
                    );
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if ws.tree.is_empty() {
                                ui.label(
                                    RichText::new("Carpeta vacía o sin archivos legibles.")
                                        .color(TEXT_DIM)
                                        .size(12.0),
                                );
                            }
                            render_tree(ui, &ws.tree, active_key.as_deref(), &mut open_file_req, 0);
                        });
                });
        }

        // 7. Central area: tabs + editor / welcome.
        let mut editor_out: Option<editor::EditorOutput> = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(editor::EDITOR_BG))
            .show(ctx, |ui| {
                if self.docs.is_empty() {
                    welcome_screen(ui, &mut actions);
                    return;
                }

                let mut switch_to: Option<usize> = None;
                let mut close_idx: Option<usize> = None;
                egui::ScrollArea::horizontal()
                    .id_salt("vcs_tabbar")
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, doc) in self.docs.iter().enumerate() {
                                let active = Some(i) == self.active;
                                let file_name = doc
                                    .path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| doc.path.display().to_string());
                                let title = if doc.dirty {
                                    format!("• {file_name}")
                                } else {
                                    file_name
                                };
                                if active {
                                    ui.label(
                                        RichText::new(title)
                                            .color(Color32::WHITE)
                                            .size(13.0)
                                            .strong(),
                                    );
                                } else if ui
                                    .selectable_label(false, RichText::new(title).size(13.0))
                                    .clicked()
                                {
                                    switch_to = Some(i);
                                }
                                if ui.small_button("×").clicked() {
                                    close_idx = Some(i);
                                }
                                ui.label(RichText::new("|").color(BORDER).size(13.0));
                            }
                        });
                    });
                if let Some(i) = switch_to {
                    self.switch_to(i);
                    needs_repaint = true;
                }
                if let Some(i) = close_idx {
                    self.close_tab(i);
                    needs_repaint = true;
                }
                ui.separator();

                if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
                    let key = path_key(&self.docs[idx].path);
                    let rev = self.docs[idx].revision;
                    let needs_highlight = match &self.highlight_key {
                        Some((k, r)) => *k != key || *r != rev,
                        None => true,
                    };
                    if needs_highlight {
                        let highlight = self.highlighter.highlight(&self.docs[idx]);
                        self.highlight = highlight;
                        self.highlight_key = Some((key.clone(), rev));
                    }
                    let diags = self.diagnostics.get(&key).cloned().unwrap_or_default();
                    let popup_active = match &self.completion {
                        Some(comp) => {
                            !filtered_completion_indices(&self.docs[idx], comp).is_empty()
                        }
                        None => false,
                    };
                    let out = editor::show(
                        ui,
                        &mut self.docs[idx],
                        &self.highlight,
                        &diags,
                        popup_active,
                    );
                    editor_out = Some(out);
                }
            });

        // 8. Apply editor output (text sync, completion requests/actions).
        let mut editor_row_height = 18.0f32;
        let mut popup_anchor: Option<Pos2> = None;
        if let Some(out) = editor_out {
            editor_row_height = out.row_height;
            popup_anchor = out.cursor_screen_pos;
            if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
                if let Some(action) = out.completion_action {
                    match action {
                        CompletionAction::Move(delta) => {
                            let len = {
                                let doc = &self.docs[idx];
                                self.completion
                                    .as_ref()
                                    .map(|comp| filtered_completion_indices(doc, comp).len())
                                    .unwrap_or(0)
                            };
                            if let Some(comp) = self.completion.as_mut() {
                                if len > 0 {
                                    let current = comp.selected.min(len - 1) as i32;
                                    comp.selected = (current + delta).rem_euclid(len as i32) as usize;
                                }
                            }
                        }
                        CompletionAction::Accept => self.accept_completion(),
                        CompletionAction::Dismiss => self.invalidate_completion(),
                    }
                    needs_repaint = true;
                }

                if out.text_changed {
                    self.send_document_for_active();
                    if self.completion.is_some() && out.request_completion.is_none() {
                        self.invalidate_completion();
                    }
                    needs_repaint = true;
                }

                if let Some(request) = out.request_completion {
                    if let Some(comp) = self.completion.as_mut() {
                        comp.selected = 0;
                    }
                    self.request_completion(request.explicit);
                    needs_repaint = true;
                }
            }
        }

        // 9. Completion popup (drawn on top of everything).
        if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
            let filtered = {
                let doc = &self.docs[idx];
                self.completion
                    .as_ref()
                    .map(|comp| filtered_completion_indices(doc, comp))
                    .unwrap_or_default()
            };
            if self.completion.is_some() && filtered.is_empty() {
                self.invalidate_completion();
            } else if let Some(comp) = self.completion.as_mut() {
                if comp.selected >= filtered.len() {
                    comp.selected = 0;
                }
            }
            let clicked = if let (Some(comp), Some(anchor)) = (self.completion.as_ref(), popup_anchor) {
                let items: Vec<&CompletionItem> =
                    filtered.iter().map(|&i| &comp.items[i]).collect();
                show_completion_popup(ctx, &items, comp.selected, anchor, editor_row_height)
            } else {
                None
            };
            if let Some(clicked) = clicked {
                if let Some(comp) = self.completion.as_mut() {
                    comp.selected = clicked;
                }
                self.accept_completion();
                needs_repaint = true;
            }
        } else {
            self.completion = None;
        }

        // 10. Explorer / problems navigation requests.
        if let Some(path) = open_file_req {
            self.open_file(path, ctx);
            needs_repaint = true;
        }
        if let Some((path, line, column)) = open_at {
            self.open_file(path, ctx);
            if let Some(idx) = self.active {
                let offset = self.docs[idx].roslyn_pos_to_char(line, column);
                self.docs[idx].set_cursor(offset, false);
                self.highlight_key = None;
                self.invalidate_completion();
                self.status = format!("L{}, C{}", line + 1, column + 1);
                ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
            }
            needs_repaint = true;
        }

        // 11. Menu/shortcut actions.
        if !actions.is_empty() {
            self.process_actions(ctx, actions);
        }

        if needs_repaint {
            ctx.request_repaint();
        }
        if !self.pending.is_empty() || self.workspace_loading {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
    }
}

// ---------------------------------------------------------------------- UI helpers

fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = CHROME_BG;
    visuals.window_fill = POPUP_BG;
    visuals.extreme_bg_color = editor::EDITOR_BG;
    visuals.faint_bg_color = Color32::from_rgb(0x2A, 0x2A, 0x2D);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x33, 0x33, 0x37);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x3F, 0x3F, 0x46);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x00, 0x5A, 0xA0);
    visuals.selection.bg_fill = POPUP_SELECTED;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style
        .text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(13.5));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(13.5));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, FontId::monospace(12.5));
    ctx.set_style(style);
}

fn welcome_screen(ui: &mut egui::Ui, actions: &mut Vec<UiAction>) {
    ui.vertical_centered(|ui| {
        ui.add_space(140.0);
        ui.label(
            RichText::new("VisualCodeSharp")
                .size(36.0)
                .strong()
                .color(Color32::WHITE),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("IDE ligero para C# · Rust + egui + Roslyn")
                .size(15.0)
                .color(TEXT_DIM),
        );
        ui.add_space(30.0);
        let open_folder = ui.add(
            egui::Button::new(RichText::new("Abrir carpeta...").size(14.0))
                .min_size(Vec2::new(240.0, 36.0)),
        );
        if open_folder.clicked() {
            actions.push(UiAction::OpenFolder);
        }
        ui.add_space(10.0);
        let open_solution = ui.add(
            egui::Button::new(RichText::new("Abrir solución o proyecto...").size(14.0))
                .min_size(Vec2::new(240.0, 36.0)),
        );
        if open_solution.clicked() {
            actions.push(UiAction::OpenSolution);
        }
        ui.add_space(26.0);
        ui.label(
            RichText::new(
                "Ctrl+O abrir carpeta  ·  Ctrl+Shift+O abrir solución  ·  Ctrl+Space autocompletar  ·  Ctrl+S guardar",
            )
            .size(12.0)
            .color(TEXT_DIM),
        );
    });
}

fn render_tree(
    ui: &mut egui::Ui,
    nodes: &[FileNode],
    active_key: Option<&str>,
    to_open: &mut Option<PathBuf>,
    depth: usize,
) {
    for node in nodes {
        if node.is_dir {
            egui::collapsing_header::CollapsingState::load_with_default_open(
                ui.ctx(),
                ui.make_persistent_id(&node.path),
                depth < 2,
            )
            .show_header(ui, |ui| {
                ui.label(RichText::new(&node.name).color(TEXT).size(13.0));
            })
            .body(|ui| {
                render_tree(ui, &node.children, active_key, to_open, depth + 1);
            });
        } else {
            let selected = active_key
                .map(|key| path_key(&node.path) == key)
                .unwrap_or(false);
            let color = if selected {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xCC, 0xCC, 0xCC)
            };
            let response = ui.selectable_label(
                selected,
                RichText::new(&node.name).color(color).size(13.0),
            );
            if response.clicked() {
                *to_open = Some(node.path.clone());
            }
        }
    }
}

fn show_completion_popup(
    ctx: &egui::Context,
    items: &[&CompletionItem],
    selected: usize,
    anchor: Pos2,
    row_height: f32,
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let screen = ctx.screen_rect();
    let width = 420.0f32;
    let item_h = 22.0f32;
    let max_height = 246.0f32;
    let height = (items.len() as f32 * item_h + 10.0).min(max_height);

    let mut pos = Pos2::new(anchor.x + 8.0, anchor.y + row_height + 2.0);
    if pos.y + height > screen.max.y - 30.0 {
        pos.y = (anchor.y - height - 2.0).max(screen.min.y + 8.0);
    }
    if pos.x + width > screen.max.x - 8.0 {
        pos.x = (screen.max.x - width - 8.0).max(screen.min.x + 8.0);
    }

    let mut clicked: Option<usize> = None;
    egui::Area::new(egui::Id::new("vcs_completion_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(POPUP_BG)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .inner_margin(egui::Margin::same(4))
                .show(ui, |ui| {
                    ui.set_width(width);
                    egui::ScrollArea::vertical()
                        .id_salt("vcs_completion_scroll")
                        .max_height(max_height)
                        .show_rows(ui, item_h, items.len(), |ui, row_range| {
                            // Make sure the keyboard-selected row is visible.
                            if selected >= row_range.start && selected < row_range.end {
                                // no-op: selected row is already rendered
                            }
                            for row in row_range {
                                let item = items[row];
                                let (rect, response) =
                                    ui.allocate_exact_size(Vec2::new(width, item_h), egui::Sense::click());
                                let is_selected = row == selected;
                                let hovered = response.hovered();
                                if is_selected {
                                    ui.painter().rect_filled(rect, 0.0, POPUP_SELECTED);
                                } else if hovered {
                                    ui.painter().rect_filled(rect, 0.0, POPUP_HOVER);
                                }
                                let kind = item.kind.as_deref().unwrap_or("");
                                let (letter, kind_color) = kind_glyph(kind);
                                ui.painter().text(
                                    Pos2::new(rect.min.x + 8.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    letter,
                                    FontId::monospace(12.5),
                                    kind_color,
                                );
                                ui.painter().text(
                                    Pos2::new(rect.min.x + 28.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    &item.label,
                                    FontId::monospace(13.0),
                                    COL_TEXT,
                                );
                                if let Some(detail) = &item.detail {
                                    if !detail.is_empty() && hovered {
                                        let short: String = detail.chars().take(46).collect();
                                        ui.painter().text(
                                            Pos2::new(rect.max.x - 8.0, rect.center().y),
                                            Align2::RIGHT_CENTER,
                                            short,
                                            FontId::proportional(11.0),
                                            TEXT_DIM,
                                        );
                                    }
                                }
                                if response.clicked() {
                                    clicked = Some(row);
                                }
                            }
                        });
                });
        });
    clicked
}

fn kind_glyph(kind: &str) -> (&'static str, Color32) {
    match kind {
        "Method" | "ExtensionMethod" | "Constructor" => ("M", Color32::from_rgb(0xB1, 0x80, 0xE0)),
        "Property" => ("P", Color32::from_rgb(0xDC, 0xDC, 0xAA)),
        "Field" => ("F", Color32::from_rgb(0x9C, 0xDC, 0xFE)),
        "Event" => ("E", Color32::from_rgb(0xE5, 0xB7, 0x3B)),
        "Class" | "Record" => ("C", Color32::from_rgb(0xE8, 0xA5, 0x4A)),
        "Struct" => ("S", Color32::from_rgb(0x4E, 0xC9, 0xB0)),
        "Interface" => ("I", Color32::from_rgb(0x4E, 0xC9, 0xB0)),
        "Enum" => ("E", Color32::from_rgb(0x4E, 0xC9, 0xB0)),
        "Namespace" | "Module" => ("N", Color32::from_rgb(0xB8, 0xD7, 0xE8)),
        "Keyword" => ("K", Color32::from_rgb(0x56, 0x9C, 0xD6)),
        "Constant" => ("C", Color32::from_rgb(0x4F, 0xC1, 0xFF)),
        "Local" | "Parameter" | "Variable" => ("V", Color32::from_rgb(0x9C, 0xDC, 0xFE)),
        _ => ("·", TEXT_DIM),
    }
}

// ---------------------------------------------------------------------- filtering & paths

fn filtered_completion_indices(doc: &Document, comp: &CompletionState) -> Vec<usize> {
    let prefix = doc.word_before(doc.cursor).1.to_lowercase();
    if prefix.is_empty() {
        return (0..comp.items.len()).take(200).collect();
    }
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for (i, item) in comp.items.iter().enumerate() {
        let filter = item.filter_text.as_deref().unwrap_or(&item.label).to_lowercase();
        let label = item.label.to_lowercase();
        if filter.starts_with(&prefix) || label.starts_with(&prefix) {
            starts.push(i);
            if starts.len() >= 200 {
                break;
            }
        } else if (filter.contains(&prefix) || label.contains(&prefix)) && contains.len() < 80 {
            contains.push(i);
        }
    }
    if starts.is_empty() {
        contains
    } else {
        starts.extend(contains);
        starts
    }
}

fn normalize_path(path: &Path) -> PathBuf {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let text = canonical.to_string_lossy();
    if let Some(stripped) = text.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        canonical
    }
}

fn path_key(path: &Path) -> String {
    let normalized = normalize_path(path);
    let text = normalized.to_string_lossy().to_string();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}

// ---------------------------------------------------------------------- explorer tree

fn is_ignored_name(name: &str) -> bool {
    matches!(
        name,
        ".git" | ".vs" | ".idea" | "bin" | "obj" | "node_modules" | "target" | "dist" | ".venv"
    ) || name.ends_with(".user")
}

fn build_tree(dir: &Path, depth: usize) -> Vec<FileNode> {
    if depth > 8 {
        return Vec::new();
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<FileNode> = Vec::new();
    let mut files: Vec<FileNode> = Vec::new();
    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if is_ignored_name(&name) {
            continue;
        }
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() && !file_type.is_symlink() {
            let children = build_tree(&path, depth + 1);
            dirs.push(FileNode {
                name,
                path,
                is_dir: true,
                children,
            });
        } else if file_type.is_file() {
            files.push(FileNode {
                name,
                path,
                is_dir: false,
                children: Vec::new(),
            });
        }
    }
    dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    dirs.extend(files);
    dirs
}
