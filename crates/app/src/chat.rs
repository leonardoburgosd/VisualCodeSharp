//! Pestaña «Chat» del panel derecho: asistente de IA para crear y editar
//! archivos, corregir errores, compilar y ejecutar pruebas.
//!
//! Usa una API compatible con OpenAI Chat Completions (configurable) y delega
//! en `curl` del sistema para evitar dependencias nuevas. Las peticiones se
//! ejecutan en un hilo de fondo y se pueden cancelar.

use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::Duration;
use std::io::Write;

use eframe::egui::{self, Align, Color32, FontId, Layout, RichText};
use serde_json::{json, Value};

use crate::theme;

// ------------------------------------------------------------------ estado

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatRole {
    User,
    Assistant,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: ChatRole,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct ChatProposal {
    pub id: u64,
    pub path: PathBuf,
    pub display_path: String,
    pub old_text: String,
    pub new_text: String,
    pub summary: String,
}

#[derive(Clone, Debug)]
pub struct AiConfig {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            api_key: String::new(),
        }
    }
}

impl AiConfig {
    fn config_path() -> PathBuf {
        crate::platform::config_dir().join("ai.json")
    }

    pub fn load() -> Self {
        let mut config = Self::default();
        if let Ok(text) = std::fs::read_to_string(Self::config_path()) {
            if let Ok(value) = serde_json::from_str::<Value>(&text) {
                if let Some(v) = value.get("base_url").and_then(Value::as_str) {
                    if !v.trim().is_empty() {
                        config.base_url = v.trim().to_string();
                    }
                }
                if let Some(v) = value.get("model").and_then(Value::as_str) {
                    if !v.trim().is_empty() {
                        config.model = v.trim().to_string();
                    }
                }
                if let Some(v) = value.get("api_key").and_then(Value::as_str) {
                    config.api_key = v.to_string();
                }
            }
        }
        if let Ok(v) = std::env::var("VCS_AI_BASE_URL") {
            if !v.trim().is_empty() {
                config.base_url = v.trim().to_string();
            }
        }
        if let Ok(v) = std::env::var("VCS_AI_MODEL") {
            if !v.trim().is_empty() {
                config.model = v.trim().to_string();
            }
        }
        if let Ok(v) = std::env::var("VCS_AI_API_KEY") {
            if !v.trim().is_empty() {
                config.api_key = v.trim().to_string();
            }
        }
        config
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let value = json!({
            "base_url": self.base_url.trim(),
            "model": self.model.trim(),
            "api_key": self.api_key,
        });
        std::fs::write(path, serde_json::to_string_pretty(&value).unwrap_or_default())
    }

    fn endpoint(&self) -> String {
        let base = self.base_url.trim().trim_end_matches('/');
        if base.ends_with("/chat/completions") {
            base.to_string()
        } else {
            format!("{base}/chat/completions")
        }
    }

    pub fn is_configured(&self) -> bool {
        !self.api_key.trim().is_empty() && !self.model.trim().is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatToolAction {
    Build,
    Test,
}

#[derive(Debug)]
pub enum ChatEvent {
    Assistant(String),
    Proposal(ChatProposal),
    FileCreated(PathBuf),
    ToolNote(String),
    Action(ChatToolAction),
    Error(String),
    Done,
}

pub struct ChatJob {
    pub rx: Receiver<ChatEvent>,
    pub cancel: Arc<AtomicBool>,
}

pub struct ChatState {
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub busy: bool,
    pub status: String,
    pub proposals: Vec<ChatProposal>,
    pub config: AiConfig,
    pub show_config: bool,
    pub focus_input: bool,
    pub job: Option<ChatJob>,
}

impl Default for ChatState {
    fn default() -> Self {
        Self {
            messages: Vec::new(),
            input: String::new(),
            busy: false,
            status: String::new(),
            proposals: Vec::new(),
            config: AiConfig::load(),
            show_config: false,
            focus_input: false,
            job: None,
        }
    }
}

pub enum ChatUiAction {
    Send,
    Stop,
    Apply(u64),
    Dismiss(u64),
}

// ------------------------------------------------------------------ UI

pub fn show_chat(ui: &mut egui::Ui, state: &mut ChatState) -> Vec<ChatUiAction> {
    let mut actions = Vec::new();
    let width = ui.available_width();

    // Cabecera.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Chat con IA")
                .font(theme::semibold(12.0))
                .color(theme::TEXT_BRIGHT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = if state.show_config {
                "Ocultar configuración"
            } else {
                "Configuración"
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(label).size(10.5).color(theme::TEXT_DIM))
                        .fill(theme::HOVER)
                        .corner_radius(4.0),
                )
                .clicked()
            {
                state.show_config = !state.show_config;
            }
        });
    });

    if state.show_config {
        egui::Frame::NONE
            .fill(theme::IDE_BG)
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.label(
                    RichText::new("API compatible con OpenAI")
                        .size(10.0)
                        .color(theme::TEXT_FAINT),
                );
                ui.label(RichText::new("URL base").size(10.0).color(theme::TEXT_DIM));
                ui.add(
                    egui::TextEdit::singleline(&mut state.config.base_url)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.label(RichText::new("Modelo").size(10.0).color(theme::TEXT_DIM));
                ui.add(
                    egui::TextEdit::singleline(&mut state.config.model)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.label(RichText::new("Clave de API").size(10.0).color(theme::TEXT_DIM));
                ui.add(
                    egui::TextEdit::singleline(&mut state.config.api_key)
                        .password(true)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.add_space(3.0);
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Guardar configuración")
                                .size(10.5)
                                .color(Color32::WHITE),
                        )
                        .fill(theme::ACCENT)
                        .corner_radius(4.0),
                    )
                    .clicked()
                {
                    match state.config.save() {
                        Ok(()) => state.status = "Configuración guardada".into(),
                        Err(err) => {
                            state.status = format!("No se pudo guardar la configuración: {err}")
                        }
                    }
                }
                ui.label(
                    RichText::new(
                        "La clave se guarda fuera del proyecto (carpeta de configuración de la app). También puedes usar VCS_AI_API_KEY.",
                    )
                    .size(9.5)
                    .color(theme::TEXT_FAINT),
                );
            });
        ui.add_space(4.0);
    }

    if !state.config.is_configured() {
        egui::Frame::NONE
            .fill(theme::WARN_BANNER_BG)
            .stroke(egui::Stroke::new(1.0_f32, theme::WARN_BANNER_BORDER))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.label(
                    RichText::new(
                        "Falta configurar la IA. Escribe la URL, el modelo y la clave de API para usar el chat.",
                    )
                    .size(10.5)
                    .color(theme::WARN_BANNER_TEXT),
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Configurar IA").size(10.5).color(theme::TEXT_BRIGHT),
                        )
                        .fill(theme::HOVER)
                        .corner_radius(4.0),
                    )
                    .clicked()
                {
                    state.show_config = true;
                }
            });
        ui.add_space(4.0);
    }

    // Entrada: se procesa Enter antes del TextEdit para enviar sin insertar salto.
    let input_id = egui::Id::new("vcs_chat_input");
    if state.focus_input {
        ui.memory_mut(|m| m.request_focus(input_id));
        state.focus_input = false;
    }
    let input_has_focus = ui.memory(|m| m.has_focus(input_id));
    let enter_pressed = input_has_focus
        && !state.busy
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));

    // Zona de mensajes con scroll.
    let input_height = 76.0;
    let available = ui.available_height();
    let msg_height = (available - input_height - 34.0).max(60.0);
    egui::ScrollArea::vertical()
        .id_salt("vcs_chat_scroll")
        .max_height(msg_height)
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.set_width(width);
            if state.messages.is_empty() && state.proposals.is_empty() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Pide a la IA que cree archivos, corrija errores, compile o ejecute pruebas. Las ediciones sobre archivos existentes se muestran como propuesta para que las confirmes.",
                    )
                    .size(10.8)
                    .color(theme::TEXT_FAINT),
                );
            }
            for message in &state.messages {
                let (title, color, body_color) = match message.role {
                    ChatRole::User => ("Tú", theme::ACCENT, theme::TEXT_BRIGHT),
                    ChatRole::Assistant => ("IA", theme::SUCCESS, theme::TEXT),
                };
                egui::Frame::NONE
                    .fill(if message.role == ChatRole::User {
                        theme::TAB_IDLE_BG
                    } else {
                        theme::IDE_BG
                    })
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(40.0));
                        ui.label(
                            RichText::new(title)
                                .font(theme::semibold(10.0))
                                .color(color),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(&message.text).size(11.0).color(body_color),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(4.0);
            }
            // Propuestas de edición pendientes de confirmar.
            let mut dismiss: Option<u64> = None;
            let mut apply: Option<u64> = None;
            for proposal in &state.proposals {
                egui::Frame::NONE
                    .fill(theme::TAB_IDLE_BG)
                    .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(40.0));
                        ui.label(
                            RichText::new(format!("Propuesta: {}", proposal.display_path))
                                .font(theme::semibold(10.5))
                                .color(theme::TEXT_BRIGHT),
                        );
                        ui.label(
                            RichText::new(&proposal.summary)
                                .size(10.0)
                                .color(theme::TEXT_DIM),
                        );
                        preview_block(ui, "Antes", &proposal.old_text, theme::ERROR);
                        preview_block(ui, "Después", &proposal.new_text, theme::SUCCESS);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Aplicar").size(10.5).color(Color32::WHITE),
                                    )
                                    .fill(theme::ACCENT)
                                    .corner_radius(4.0),
                                )
                                .clicked()
                            {
                                apply = Some(proposal.id);
                            }
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Descartar")
                                            .size(10.5)
                                            .color(theme::TEXT_DIM),
                                    )
                                    .fill(theme::HOVER)
                                    .corner_radius(4.0),
                                )
                                .clicked()
                            {
                                dismiss = Some(proposal.id);
                            }
                        });
                    });
                ui.add_space(4.0);
            }
            if let Some(id) = apply {
                actions.push(ChatUiAction::Apply(id));
            }
            if let Some(id) = dismiss {
                actions.push(ChatUiAction::Dismiss(id));
            }
            if state.busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        RichText::new(if state.status.is_empty() {
                            "La IA está pensando…"
                        } else {
                            state.status.as_str()
                        })
                        .size(10.5)
                        .color(theme::TEXT_DIM),
                    );
                });
                ui.add_space(4.0);
            }
        });

    ui.separator();

    // Entrada multilínea.
    let input_resp = ui.add(
        egui::TextEdit::multiline(&mut state.input)
            .id(input_id)
            .hint_text(
                RichText::new("Escribe qué quieres crear, corregir o compilar…")
                    .size(10.8)
                    .color(theme::TEXT_FAINT),
            )
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .font(FontId::proportional(11.0)),
    );
    let send_clicked = ui
        .horizontal(|ui| {
            let can_send = !state.busy && !state.input.trim().is_empty();
            let send = ui
                .add_enabled(
                    can_send,
                    egui::Button::new(RichText::new("Enviar").size(11.0).color(Color32::WHITE))
                        .fill(if can_send {
                            theme::ACCENT
                        } else {
                            theme::HOVER
                        })
                        .corner_radius(4.0),
                )
                .clicked();
            if state.busy {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Detener").size(11.0).color(theme::ERROR),
                        )
                        .fill(theme::HOVER)
                        .corner_radius(4.0),
                    )
                    .clicked()
                {
                    actions.push(ChatUiAction::Stop);
                }
            } else {
                ui.label(
                    RichText::new("Enter envía · Shift+Enter salto de línea")
                        .size(9.5)
                        .color(theme::TEXT_FAINT),
                );
            }
            send
        })
        .inner;

    if (enter_pressed || send_clicked) && !state.busy && !state.input.trim().is_empty() {
        actions.push(ChatUiAction::Send);
    }
    if input_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
    {
        // Respaldo: algunos backends de egui no dan foco al consumir Enter antes.
    }

    actions
}

fn preview_block(ui: &mut egui::Ui, title: &str, text: &str, color: Color32) {
    let preview = ellipsize_lines(text, 6);
    egui::Frame::NONE
        .fill(theme::EDITOR_BG)
        .corner_radius(3.0)
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(9.5)
                    .color(color),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(preview)
                        .font(FontId::monospace(9.5))
                        .color(theme::TEXT_DIM),
                )
                .wrap(),
            );
        });
}

fn ellipsize_lines(text: &str, max_lines: usize) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        let mut out = lines.join("\n");
        out.push_str("\n…");
        out
    } else {
        text.to_string()
    }
}

// ------------------------------------------------------------------ envío / worker

static NEXT_PROPOSAL_ID: AtomicU64 = AtomicU64::new(1);

pub struct ChatRequest {
    pub root: PathBuf,
    pub context: String,
    pub diagnostics: String,
    pub history: Vec<ChatMessage>,
}

pub fn spawn_job(
    ctx: &egui::Context,
    config: AiConfig,
    request: ChatRequest,
) -> ChatJob {
    let (tx, rx) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let cancel_worker = cancel.clone();
    let repaint = ctx.clone();
    let _ = std::thread::Builder::new()
        .name("vcs-chat-ai".into())
        .spawn(move || {
            run_worker(config, request, tx.clone(), cancel_worker, repaint);
        });
    ChatJob { rx, cancel }
}

fn run_worker(
    config: AiConfig,
    request: ChatRequest,
    tx: Sender<ChatEvent>,
    cancel: Arc<AtomicBool>,
    repaint: egui::Context,
) {
    let emit = |event: ChatEvent| {
        let _ = tx.send(event);
        repaint.request_repaint();
    };
    let system = build_system_prompt(&request);
    let mut messages: Vec<Value> = vec![json!({"role":"system","content":system})];
    for m in &request.history {
        messages.push(json!({
            "role": match m.role { ChatRole::User => "user", ChatRole::Assistant => "assistant" },
            "content": m.text
        }));
    }
    let tools = tools_schema();
    for _round in 0..8 {
        if cancel.load(Ordering::SeqCst) {
            emit(ChatEvent::Done);
            return;
        }
        let response = match call_ai(&config, &messages, &tools, &cancel) {
            Ok(v) => v,
            Err(err) => {
                if !cancel.load(Ordering::SeqCst) {
                    emit(ChatEvent::Error(err));
                }
                emit(ChatEvent::Done);
                return;
            }
        };
        let Some(message) = response
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|c| c.first())
            .and_then(|c| c.get("message"))
            .cloned()
        else {
            let detail = response
                .get("error")
                .and_then(|e| e.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("La API no devolvió ningún mensaje");
            emit(ChatEvent::Error(format!("Respuesta inesperada de la IA: {detail}")));
            emit(ChatEvent::Done);
            return;
        };
        let content = message
            .get("content")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !content.is_empty() {
            emit(ChatEvent::Assistant(content));
        }
        let tool_calls = message
            .get("tool_calls")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        if tool_calls.is_empty() {
            emit(ChatEvent::Done);
            return;
        }
        messages.push(message);
        for call in tool_calls {
            if cancel.load(Ordering::SeqCst) {
                emit(ChatEvent::Done);
                return;
            }
            let call_id = call.get("id").and_then(Value::as_str).unwrap_or("").to_string();
            let name = call
                .get("function")
                .and_then(|f| f.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let args = call
                .get("function")
                .and_then(|f| f.get("arguments"))
                .and_then(|a| match a {
                    Value::String(s) => serde_json::from_str::<Value>(s).ok(),
                    other => Some(other.clone()),
                })
                .unwrap_or_else(|| json!({}));
            let result = execute_tool(&request.root, name, &args, &request.diagnostics, &emit);
            messages.push(json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": result
            }));
        }
    }
    emit(ChatEvent::Done);
}

fn build_system_prompt(request: &ChatRequest) -> String {
    format!(
        "Eres el asistente de Visual Code Sharp, un IDE ligero para C# y .NET.\n\
         Responde siempre en español, de forma breve y clara.\n\
         Trabaja dentro de la carpeta del proyecto usando rutas relativas a la raíz: {root}.\n\
         Herramientas disponibles: read_file, list_files, create_file, edit_file, build, run_tests, get_diagnostics.\n\
         Reglas:\n\
         - Para crear archivos nuevos usa create_file con el contenido completo.\n\
         - Para modificar archivos existentes usa edit_file con old_text (texto exacto existente) y new_text; la edición se mostrará al usuario como propuesta para confirmar.\n\
         - Puedes compilar con build y ejecutar pruebas con run_tests cuando el usuario lo pida.\n\
         - No inventes contenido de archivos: léelos con read_file antes de editarlos si hace falta.\n\
         - No incluyas contraseñas, claves ni datos sensibles.\n\n\
         Contexto actual del espacio de trabajo:\n{context}\n\n\
         Diagnósticos recientes:\n{diagnostics}",
        root = request.root.display(),
        context = request.context,
        diagnostics = request.diagnostics,
    )
}

fn tools_schema() -> Value {
    json!([
        {
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Lee el contenido de un archivo del proyecto (ruta relativa a la raíz).",
                "parameters": {
                    "type": "object",
                    "properties": {"path": {"type": "string", "description": "Ruta relativa del archivo"}},
                    "required": ["path"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "list_files",
                "description": "Lista archivos y carpetas del proyecto desde una ruta relativa opcional.",
                "parameters": {
                    "type": "object",
                    "properties": {"path": {"type": "string", "description": "Carpeta relativa (opcional)"}}
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "create_file",
                "description": "Crea un archivo nuevo con el contenido indicado (y sus carpetas).",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string"},
                        "content": {"type": "string"}
                    },
                    "required": ["path", "content"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "edit_file",
                "description": "Propone una edición en un archivo existente: reemplaza old_text por new_text. Requiere confirmación del usuario.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string"},
                        "old_text": {"type": "string"},
                        "new_text": {"type": "string"},
                        "summary": {"type": "string", "description": "Resumen breve del cambio"}
                    },
                    "required": ["path", "old_text", "new_text"]
                }
            }
        },
        {
            "type": "function",
            "function": {
                "name": "build",
                "description": "Compila la solución o proyecto actual.",
                "parameters": {"type": "object", "properties": {}}
            }
        },
        {
            "type": "function",
            "function": {
                "name": "run_tests",
                "description": "Ejecuta las pruebas del proyecto actual.",
                "parameters": {"type": "object", "properties": {}}
            }
        },
        {
            "type": "function",
            "function": {
                "name": "get_diagnostics",
                "description": "Devuelve los errores y diagnósticos recientes.",
                "parameters": {"type": "object", "properties": {}}
            }
        }
    ])
}

fn call_ai(
    config: &AiConfig,
    messages: &[Value],
    tools: &Value,
    cancel: &Arc<AtomicBool>,
) -> Result<Value, String> {
    if cancel.load(Ordering::SeqCst) {
        return Err("Cancelado".into());
    }
    if config.api_key.trim().is_empty() {
        return Err("Falta configurar la clave de la API de IA.".into());
    }
    if config.model.trim().is_empty() {
        return Err("Falta configurar el modelo de IA.".into());
    }
    let body = json!({
        "model": config.model.trim(),
        "messages": messages,
        "tools": tools,
        "tool_choice": "auto",
        "temperature": 0.2
    })
    .to_string();

    let mut command = Command::new("curl");
    command
        .arg("-sS")
        .arg("--max-time")
        .arg("120")
        .arg("-X")
        .arg("POST")
        .arg(config.endpoint())
        .arg("-H")
        .arg("Content-Type: application/json")
        .arg("-H")
        .arg(format!("Authorization: Bearer {}", config.api_key.trim()))
        .arg("-d")
        .arg("@-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command
        .spawn()
        .map_err(|err| format!("No se pudo ejecutar curl para contactar con la IA: {err}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
        let _ = stdin.flush();
    }
    // Espera con comprobación periódica de cancelación.
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if cancel.load(Ordering::SeqCst) {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("Cancelado".into());
                }
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(err) => return Err(format!("Error al esperar la respuesta de la IA: {err}")),
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|err| format!("No se pudo leer la respuesta de la IA: {err}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let value: Value = serde_json::from_str(stdout.trim()).map_err(|_| {
        let detail = stderr.trim();
        if detail.is_empty() {
            format!(
                "La IA no devolvió una respuesta válida (código {:?}). Revisa la URL, el modelo y la conexión.",
                output.status.code()
            )
        } else {
            format!("Error de conexión con la IA: {detail}")
        }
    })?;
    if let Some(err) = value.get("error") {
        let message = err
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("Error desconocido de la API");
        return Err(format!("La API de IA devolvió un error: {message}"));
    }
    Ok(value)
}

fn execute_tool(
    root: &Path,
    name: &str,
    args: &Value,
    diagnostics: &str,
    emit: &dyn Fn(ChatEvent),
) -> String {
    match name {
        "read_file" => {
            let Some(path) = args.get("path").and_then(Value::as_str) else {
                return "Error: falta el parámetro path".into();
            };
            match resolve_path(root, path).and_then(|p| {
                std::fs::read_to_string(&p).map_err(|e| format!("No se pudo leer {}: {e}", p.display()))
            }) {
                Ok(content) => truncate_chars(&content, 24000),
                Err(err) => format!("Error: {err}"),
            }
        }
        "list_files" => {
            let rel = args.get("path").and_then(Value::as_str).unwrap_or("");
            let base = if rel.trim().is_empty() {
                Ok(root.to_path_buf())
            } else {
                resolve_path(root, rel)
            };
            match base {
                Ok(base) => {
                    let mut out = Vec::new();
                    collect_files(root, &base, 0, &mut out);
                    out.sort();
                    out.truncate(300);
                    if out.is_empty() {
                        "(carpeta vacía)".into()
                    } else {
                        out.join("\n")
                    }
                }
                Err(err) => format!("Error: {err}"),
            }
        }
        "create_file" => {
            let Some(path) = args.get("path").and_then(Value::as_str) else {
                return "Error: falta el parámetro path".into();
            };
            let content = args.get("content").and_then(Value::as_str).unwrap_or("");
            match resolve_path(root, path) {
                Ok(target) => {
                    if target.exists() {
                        return format!(
                            "Error: el archivo {path} ya existe. Usa edit_file para modificarlo."
                        );
                    }
                    if let Some(parent) = target.parent() {
                        if let Err(err) = std::fs::create_dir_all(parent) {
                            return format!("Error al crear la carpeta: {err}");
                        }
                    }
                    match std::fs::write(&target, content) {
                        Ok(()) => {
                            emit(ChatEvent::FileCreated(target));
                            emit(ChatEvent::ToolNote(format!("Archivo creado: {path}")));
                            format!("Archivo creado: {path}")
                        }
                        Err(err) => format!("Error al crear {path}: {err}"),
                    }
                }
                Err(err) => format!("Error: {err}"),
            }
        }
        "edit_file" => {
            let Some(path) = args.get("path").and_then(Value::as_str) else {
                return "Error: falta el parámetro path".into();
            };
            let old_text = args.get("old_text").and_then(Value::as_str).unwrap_or("");
            let new_text = args.get("new_text").and_then(Value::as_str).unwrap_or("");
            if old_text.is_empty() {
                return "Error: old_text no puede estar vacío".into();
            }
            match resolve_path(root, path) {
                Ok(target) => match std::fs::read_to_string(&target) {
                    Ok(content) => {
                        if !content.contains(old_text) {
                            return format!(
                                "Error: no se encontró el texto old_text en {path}. Lee el archivo con read_file y usa un fragmento exacto."
                            );
                        }
                        let summary = args
                            .get("summary")
                            .and_then(Value::as_str)
                            .filter(|s| !s.trim().is_empty())
                            .unwrap_or("Cambio propuesto por la IA")
                            .to_string();
                        let id = NEXT_PROPOSAL_ID.fetch_add(1, Ordering::SeqCst);
                        emit(ChatEvent::Proposal(ChatProposal {
                            id,
                            path: target,
                            display_path: path.to_string(),
                            old_text: old_text.to_string(),
                            new_text: new_text.to_string(),
                            summary: summary.clone(),
                        }));
                        format!(
                            "Propuesta de edición creada para {path} ({summary}). Queda pendiente de confirmación del usuario; no se ha modificado el archivo."
                        )
                    }
                    Err(err) => format!("Error al leer {path}: {err}"),
                },
                Err(err) => format!("Error: {err}"),
            }
        }
        "build" => {
            emit(ChatEvent::Action(ChatToolAction::Build));
            emit(ChatEvent::ToolNote("Compilación solicitada".into()));
            "Compilación solicitada al IDE. El resultado aparecerá en el panel de salida.".into()
        }
        "run_tests" => {
            emit(ChatEvent::Action(ChatToolAction::Test));
            emit(ChatEvent::ToolNote("Pruebas solicitadas".into()));
            "Ejecución de pruebas solicitada al IDE. El resultado aparecerá en el panel de salida.".into()
        }
        "get_diagnostics" => {
            if diagnostics.trim().is_empty() {
                "No hay diagnósticos recientes.".into()
            } else {
                diagnostics.to_string()
            }
        }
        other => format!("Error: herramienta desconocida '{other}'"),
    }
}

fn resolve_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let rel = relative.trim().replace('\\', "/");
    if rel.is_empty() {
        return Err("La ruta está vacía".into());
    }
    let path = Path::new(&rel);
    if path.is_absolute() {
        return Err("Usa una ruta relativa a la raíz del proyecto".into());
    }
    for comp in path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err("La ruta no puede salir de la carpeta del proyecto".into());
        }
    }
    Ok(root.join(path))
}

fn collect_files(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth > 6 || out.len() >= 400 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().to_string();
        if matches!(name.as_str(), ".git" | "bin" | "obj" | "node_modules" | "target") {
            continue;
        }
        let path = entry.path();
        let display = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            out.push(format!("{display}/"));
            collect_files(root, &path, depth + 1, out);
        } else {
            out.push(display);
        }
        if out.len() >= 400 {
            return;
        }
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push_str("\n… (contenido recortado)");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_path_rejects_escape_and_absolute() {
        let root = Path::new("/tmp/project");
        assert!(resolve_path(root, "src/App.cs").is_ok());
        assert!(resolve_path(root, "../secret.txt").is_err());
        #[cfg(windows)]
        assert!(resolve_path(root, "C:/Windows/win.ini").is_err());
        assert!(resolve_path(root, "/etc/passwd").is_err());
        assert!(resolve_path(root, "   ").is_err());
    }

    #[test]
    fn endpoint_appends_chat_completions_once() {
        let mut cfg = AiConfig::default();
        cfg.base_url = "https://api.example.com/v1/".into();
        assert_eq!(cfg.endpoint(), "https://api.example.com/v1/chat/completions");
        cfg.base_url = "https://api.example.com/v1/chat/completions".into();
        assert_eq!(cfg.endpoint(), "https://api.example.com/v1/chat/completions");
    }

    #[test]
    fn edit_file_creates_proposal_without_touching_disk() {
        let dir = std::env::temp_dir().join(format!(
            "vcs_chat_test_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("Program.cs");
        std::fs::write(&file, "class A { }").unwrap();
        let proposal = std::cell::RefCell::new(None);
        let emit = |event: ChatEvent| {
            if let ChatEvent::Proposal(p) = event {
                *proposal.borrow_mut() = Some(p);
            }
        };
        let args = json!({
            "path": "Program.cs",
            "old_text": "class A { }",
            "new_text": "class B { }",
            "summary": "Renombrar clase"
        });
        let result = execute_tool(&dir, "edit_file", &args, "", &emit);
        assert!(result.contains("Propuesta"));
        assert!(proposal.borrow().is_some());
        // El archivo no cambia hasta que el usuario confirme.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "class A { }");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
