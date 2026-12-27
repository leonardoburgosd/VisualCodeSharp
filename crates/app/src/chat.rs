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
    pub context_limit: u32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o-mini".into(),
            api_key: String::new(),
            context_limit: 0,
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
                if let Some(v) = value.get("context_limit").and_then(Value::as_u64) {
                    config.context_limit = v.min(u32::MAX as u64) as u32;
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
        if let Ok(v) = std::env::var("VCS_AI_CONTEXT_LIMIT") {
            if let Ok(parsed) = v.trim().parse::<u32>() {
                config.context_limit = parsed;
            }
        }
        if config.context_limit > 0 && config.context_limit < MIN_CONTEXT_LIMIT {
            config.context_limit = MIN_CONTEXT_LIMIT;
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
            "context_limit": self.context_limit,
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

pub const MIN_CONTEXT_LIMIT: u32 = 1024;
pub const MAX_MEMORY_MESSAGES: usize = 200;
const SUMMARY_MAX_CHARS: usize = 6000;
const LOCAL_SUMMARY_MAX_CHARS: usize = 4000;

/// Límite de contexto efectivo: el configurado (mínimo 1 024) o el automático
/// según el modelo cuando es 0.
pub fn effective_context_limit(config: &AiConfig) -> u32 {
    if config.context_limit > 0 {
        return config.context_limit.max(MIN_CONTEXT_LIMIT);
    }
    let model = config.model.trim().to_lowercase();
    if model.contains("gpt-4.1") {
        1_000_000
    } else if model.contains("gpt-4o") || model.contains("gpt-4-turbo") || model.contains("gpt-4") {
        128_000
    } else if model.contains("gpt-3.5") {
        16_385
    } else {
        16_000
    }
}

/// Umbral de compresión: 80 % del contexto disponible tras reservar el 25 %
/// del límite (con un mínimo de 1 024 y sin superar la mitad del límite).
pub fn compress_threshold(limit: u32) -> u32 {
    let limit = limit.max(MIN_CONTEXT_LIMIT);
    let reserve = (limit / 4).max(MIN_CONTEXT_LIMIT).min(limit / 2);
    ((limit - reserve) * 4 / 5).max(1)
}

/// Estimación de tokens: caracteres divididos entre 4 (redondeo hacia arriba).
pub fn estimate_tokens(text: &str) -> u32 {
    let chars = text.chars().count();
    if chars == 0 {
        0
    } else {
        ((chars + 3) / 4).min(u32::MAX as usize) as u32
    }
}

pub fn history_tokens(messages: &[ChatMessage], summary: &str) -> u32 {
    let mut total = if summary.trim().is_empty() {
        0
    } else {
        estimate_tokens(summary).saturating_add(16)
    };
    for message in messages {
        total = total
            .saturating_add(estimate_tokens(&message.text))
            .saturating_add(4);
    }
    total
}

pub fn format_tokens(tokens: u32) -> String {
    if tokens < 1000 {
        return tokens.to_string();
    }
    let k = tokens as f64 / 1000.0;
    if (k - k.round()).abs() < 0.05 {
        format!("{} k", k.round() as u32)
    } else {
        format!("{:.1} k", k).replace('.', ",")
    }
}

/// Recorta un mensaje del usuario si supera la mitad del límite de contexto.
pub fn limit_user_message(text: &str, limit: u32) -> (String, bool) {
    let limit = limit.max(MIN_CONTEXT_LIMIT);
    let max_chars = ((limit as usize).saturating_mul(4) / 2).max(4000);
    if text.chars().count() > max_chars {
        (truncate_chars(text, max_chars), true)
    } else {
        (text.to_string(), false)
    }
}

pub fn tool_char_limit(limit: u32) -> usize {
    ((compress_threshold(limit.max(MIN_CONTEXT_LIMIT)) as usize) * 4 / 2).clamp(2_000, 24_000)
}

pub fn format_context_indicator(tokens: u32, limit: u32, has_summary: bool) -> String {
    let limit = limit.max(1);
    let percent = ((tokens as u64 * 100) / limit as u64).min(999) as u32;
    let suffix = if has_summary { " · resumen activo" } else { "" };
    format!(
        "Contexto: {} / {} tokens ({} %){}",
        format_tokens(tokens),
        format_tokens(limit),
        percent,
        suffix
    )
}

#[derive(Clone, Debug)]
pub struct ChatMemory {
    pub version: u32,
    pub summary: String,
    pub messages: Vec<ChatMessage>,
}

impl ChatMemory {
    pub fn new(summary: String, messages: Vec<ChatMessage>) -> Self {
        Self {
            version: 1,
            summary,
            messages: cap_memory_messages(&messages),
        }
    }
}

fn fnv1a(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Clave estable de memoria por espacio de trabajo. None representa el estado
/// sin espacio de trabajo abierto.
pub fn memory_key(root: Option<&Path>) -> String {
    let Some(root) = root else {
        return "sin-espacio".into();
    };
    let normalized = root.to_string_lossy().replace('\\', "/").to_lowercase();
    let mut slug = String::new();
    for ch in normalized.chars() {
        if slug.len() >= 40 {
            break;
        }
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            slug.push(ch);
        } else if ch == '/' || ch == ':' || ch == ' ' {
            slug.push('_');
        }
    }
    let slug = slug.trim_matches('_').to_string();
    let hash = fnv1a(&normalized);
    if slug.is_empty() {
        format!("{hash:016x}")
    } else {
        format!("{slug}-{hash:016x}")
    }
}

pub fn memory_path(root: Option<&Path>) -> PathBuf {
    crate::platform::config_dir()
        .join("chat")
        .join(format!("{}.json", memory_key(root)))
}

#[cfg(test)]
pub fn memory_path_in(dir: &Path, root: Option<&Path>) -> PathBuf {
    dir.join(format!("{}.json", memory_key(root)))
}

pub fn cap_memory_messages(messages: &[ChatMessage]) -> Vec<ChatMessage> {
    if messages.len() <= MAX_MEMORY_MESSAGES {
        return messages.to_vec();
    }
    messages[messages.len() - MAX_MEMORY_MESSAGES..].to_vec()
}

fn memory_role_tag(role: ChatRole) -> &'static str {
    match role {
        ChatRole::User => "user",
        ChatRole::Assistant => "assistant",
    }
}

fn memory_role_from_tag(tag: &str) -> Option<ChatRole> {
    match tag {
        "user" => Some(ChatRole::User),
        "assistant" => Some(ChatRole::Assistant),
        _ => None,
    }
}

pub fn save_memory(root: Option<&Path>, memory: &ChatMemory) -> std::io::Result<()> {
    save_memory_path(&memory_path(root), memory)
}

#[cfg(test)]
pub fn save_memory_in(dir: &Path, root: Option<&Path>, memory: &ChatMemory) -> std::io::Result<()> {
    save_memory_path(&memory_path_in(dir, root), memory)
}

/// Escritura atómica con archivo temporal y renombrado.
fn save_memory_path(path: &Path, memory: &ChatMemory) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let messages: Vec<Value> = cap_memory_messages(&memory.messages)
        .into_iter()
        .map(|m| json!({"role": memory_role_tag(m.role), "text": m.text}))
        .collect();
    let value = json!({
        "version": if memory.version == 0 { 1 } else { memory.version },
        "summary": memory.summary,
        "messages": messages,
    });
    let text = serde_json::to_string_pretty(&value).unwrap_or_default();
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&path);
        if let Err(err) = std::fs::rename(&tmp, &path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    }
    Ok(())
}

pub fn load_memory(root: Option<&Path>) -> Option<ChatMemory> {
    load_memory_path(&memory_path(root))
}

#[cfg(test)]
pub fn load_memory_in(dir: &Path, root: Option<&Path>) -> Option<ChatMemory> {
    load_memory_path(&memory_path_in(dir, root))
}

fn load_memory_path(path: &Path) -> Option<ChatMemory> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let summary = value
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let mut messages = Vec::new();
    if let Some(items) = value.get("messages").and_then(Value::as_array) {
        for item in items {
            let role = item
                .get("role")
                .and_then(Value::as_str)
                .and_then(memory_role_from_tag);
            let text = item.get("text").and_then(Value::as_str);
            if let (Some(role), Some(text)) = (role, text) {
                messages.push(ChatMessage {
                    role,
                    text: text.to_string(),
                });
            }
        }
    }
    if summary.trim().is_empty() && messages.is_empty() {
        return None;
    }
    let version = value
        .get("version")
        .and_then(Value::as_u64)
        .unwrap_or(1)
        .min(u32::MAX as u64) as u32;
    Some(ChatMemory {
        version,
        summary,
        messages: cap_memory_messages(&messages),
    })
}

pub fn delete_memory(root: Option<&Path>) {
    let _ = std::fs::remove_file(memory_path(root));
}

#[cfg(test)]
pub fn delete_memory_in(dir: &Path, root: Option<&Path>) {
    let _ = std::fs::remove_file(memory_path_in(dir, root));
}

/// Respaldo local y determinista cuando la IA no puede generar el resumen.
pub fn local_summary(messages: &[ChatMessage]) -> String {
    let mut out = String::from("Resumen local de mensajes anteriores:");
    for message in messages {
        let prefix = match message.role {
            ChatRole::User => "Usuario",
            ChatRole::Assistant => "IA",
        };
        let clean = message.text.split_whitespace().collect::<Vec<_>>().join(" ");
        if clean.is_empty() {
            continue;
        }
        let excerpt = if clean.chars().count() > 240 {
            format!("{}…", clean.chars().take(240).collect::<String>())
        } else {
            clean
        };
        out.push_str(&format!("\n- {prefix}: {excerpt}"));
    }
    let mut out = truncate_chars(&out, LOCAL_SUMMARY_MAX_CHARS);
    if out.chars().count() > LOCAL_SUMMARY_MAX_CHARS {
        out = truncate_chars(&out, LOCAL_SUMMARY_MAX_CHARS);
    }
    out
}

pub fn merge_summary(previous: &str, addition: &str) -> String {
    let previous = previous.trim();
    let addition = addition.trim();
    let merged = match (previous.is_empty(), addition.is_empty()) {
        (true, true) => String::new(),
        (true, false) => addition.to_string(),
        (false, true) => previous.to_string(),
        (false, false) => format!("{previous}\n\n{addition}"),
    };
    truncate_chars(&merged, SUMMARY_MAX_CHARS)
}

pub fn split_for_compression(
    history: &[ChatMessage],
    keep_recent: usize,
) -> (Vec<ChatMessage>, Vec<ChatMessage>) {
    let keep = keep_recent.min(history.len());
    let split = history.len() - keep;
    (history[..split].to_vec(), history[split..].to_vec())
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
    Compacting,
    MemoryUpdated {
        summary: String,
        messages: Vec<ChatMessage>,
    },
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
    pub summary: String,
    pub memory_notice: String,
    pub confirm_new_chat: bool,
    pub context_tokens: u32,
    pub context_limit: u32,
    pub context_limit_input: String,
    pub memory_warned: bool,
}

impl Default for ChatState {
    fn default() -> Self {
        let config = AiConfig::load();
        let context_limit = effective_context_limit(&config);
        let context_limit_input = if config.context_limit == 0 {
            String::new()
        } else {
            config.context_limit.to_string()
        };
        Self {
            messages: Vec::new(),
            input: String::new(),
            busy: false,
            status: String::new(),
            proposals: Vec::new(),
            config,
            show_config: false,
            focus_input: false,
            job: None,
            summary: String::new(),
            memory_notice: String::new(),
            confirm_new_chat: false,
            context_tokens: 0,
            context_limit,
            context_limit_input,
            memory_warned: false,
        }
    }
}

pub enum ChatUiAction {
    Send,
    Stop,
    Apply(u64),
    Dismiss(u64),
    NewConversation,
}

// ------------------------------------------------------------------ UI

pub fn show_chat(ui: &mut egui::Ui, state: &mut ChatState) -> Vec<ChatUiAction> {
    let mut actions = Vec::new();
    let width = ui.available_width();
    let context_limit = effective_context_limit(&state.config);
    let context_tokens = history_tokens(&state.messages, &state.summary);
    state.context_limit = context_limit;
    state.context_tokens = context_tokens;

    // Cabecera.
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Chat con IA")
                .font(theme::semibold(12.0))
                .color(theme::current().text_bright),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = if state.show_config {
                "Ocultar configuración"
            } else {
                "Configuración"
            };
            if ui
                .add(
                    egui::Button::new(RichText::new(label).size(10.5).color(theme::current().text_dim))
                        .fill(theme::current().hover)
                        .corner_radius(4.0),
                )
                .clicked()
            {
                state.show_config = !state.show_config;
            }
            let can_reset = !state.busy;
            if ui
                .add_enabled(
                    can_reset,
                    egui::Button::new(
                        RichText::new("Nueva conversación")
                            .size(10.5)
                            .color(theme::current().text_dim),
                    )
                    .fill(theme::current().hover)
                    .corner_radius(4.0),
                )
                .clicked()
            {
                if state.messages.is_empty()
                    && state.summary.is_empty()
                    && state.proposals.is_empty()
                    && state.memory_notice.is_empty()
                {
                    actions.push(ChatUiAction::NewConversation);
                } else {
                    state.confirm_new_chat = true;
                }
            }
        });
    });

    let percent = if context_limit > 0 {
        ((context_tokens as u64 * 100) / context_limit as u64).min(999) as u32
    } else {
        0
    };
    let context_color = if percent >= 80 {
        theme::current().warn_banner_text
    } else {
        theme::current().text_faint
    };
    ui.label(
        RichText::new(format_context_indicator(
            context_tokens,
            context_limit,
            !state.summary.trim().is_empty(),
        ))
        .size(9.8)
        .color(context_color),
    );

    if !state.memory_notice.is_empty() {
        egui::Frame::NONE
            .fill(theme::current().tab_idle_bg)
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(5))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(state.memory_notice.as_str())
                            .size(10.0)
                            .color(theme::current().text_dim),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Ocultar").size(10.0).color(theme::current().text_faint),
                                )
                                .fill(theme::current().hover)
                                .corner_radius(4.0),
                            )
                            .clicked()
                        {
                            state.memory_notice.clear();
                        }
                    });
                });
            });
        ui.add_space(4.0);
    }

    if state.confirm_new_chat {
        egui::Frame::NONE
            .fill(theme::current().warn_banner_bg)
            .stroke(egui::Stroke::new(1.0_f32, theme::current().warn_banner_border))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.label(
                    RichText::new("¿Borrar la conversación actual y su memoria guardada?")
                        .size(10.5)
                        .color(theme::current().warn_banner_text),
                );
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Borrar").size(10.5).color(Color32::WHITE),
                            )
                            .fill(theme::current().error)
                            .corner_radius(4.0),
                        )
                        .clicked()
                    {
                        state.confirm_new_chat = false;
                        actions.push(ChatUiAction::NewConversation);
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Cancelar").size(10.5).color(theme::current().text_dim),
                            )
                            .fill(theme::current().hover)
                            .corner_radius(4.0),
                        )
                        .clicked()
                    {
                        state.confirm_new_chat = false;
                    }
                });
            });
        ui.add_space(4.0);
    }

    if state.show_config {
        egui::Frame::NONE
            .fill(theme::current().ide_bg)
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.label(
                    RichText::new("API compatible con OpenAI")
                        .size(10.0)
                        .color(theme::current().text_faint),
                );
                ui.label(RichText::new("URL base").size(10.0).color(theme::current().text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut state.config.base_url)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.label(RichText::new("Modelo").size(10.0).color(theme::current().text_dim));
                ui.add(
                    egui::TextEdit::singleline(&mut state.config.model)
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.label(
                    RichText::new("Límite de contexto (tokens)")
                        .size(10.0)
                        .color(theme::current().text_dim),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut state.context_limit_input)
                        .hint_text(
                            RichText::new("Automático (vacío o 0)")
                                .size(10.5)
                                .color(theme::current().text_faint),
                        )
                        .desired_width(f32::INFINITY)
                        .font(FontId::proportional(11.0)),
                );
                ui.label(RichText::new("Clave de API").size(10.0).color(theme::current().text_dim));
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
                        .fill(theme::current().accent)
                        .corner_radius(4.0),
                    )
                    .clicked()
                {
                    let raw = state
                        .context_limit_input
                        .trim()
                        .replace(' ', "")
                        .replace('_', "");
                    let parsed: Result<u32, String> = if raw.is_empty() || raw == "0" {
                        Ok(0)
                    } else {
                        raw.parse::<u32>().map_err(|_| {
                            "Límite de contexto no válido: usa un número entero de tokens"
                                .to_string()
                        })
                    };
                    match parsed {
                        Ok(mut limit) => {
                            let mut warning: Option<String> = None;
                            if limit > 0 && limit < MIN_CONTEXT_LIMIT {
                                limit = MIN_CONTEXT_LIMIT;
                                state.context_limit_input = limit.to_string();
                                warning = Some(format!(
                                    "El límite mínimo es {MIN_CONTEXT_LIMIT} tokens; se guardó {MIN_CONTEXT_LIMIT}."
                                ));
                            }
                            state.config.context_limit = limit;
                            match state.config.save() {
                                Ok(()) => {
                                    state.status = warning
                                        .unwrap_or_else(|| "Configuración guardada".into())
                                }
                                Err(err) => {
                                    state.status =
                                        format!("No se pudo guardar la configuración: {err}")
                                }
                            }
                        }
                        Err(message) => state.status = message,
                    }
                }
                ui.label(
                    RichText::new(
                        "Límite de contexto: vacío o 0 elige el automático según el modelo (mínimo 1 024 tokens); también puedes usar VCS_AI_CONTEXT_LIMIT. La clave se guarda fuera del proyecto (carpeta de configuración de la app). También puedes usar VCS_AI_API_KEY.",
                    )
                    .size(9.5)
                    .color(theme::current().text_faint),
                );
            });
        ui.add_space(4.0);
    }

    if !state.config.is_configured() {
        egui::Frame::NONE
            .fill(theme::current().warn_banner_bg)
            .stroke(egui::Stroke::new(1.0_f32, theme::current().warn_banner_border))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                ui.set_width(width);
                ui.label(
                    RichText::new(
                        "Falta configurar la IA. Escribe la URL, el modelo y la clave de API para usar el chat.",
                    )
                    .size(10.5)
                    .color(theme::current().warn_banner_text),
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Configurar IA").size(10.5).color(theme::current().text_bright),
                        )
                        .fill(theme::current().hover)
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
            if !state.summary.trim().is_empty() {
                egui::Frame::NONE
                    .fill(theme::current().ide_bg)
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(40.0));
                        ui.label(
                            RichText::new("Resumen de la conversación anterior")
                                .font(theme::semibold(10.0))
                                .color(theme::current().text_dim),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(state.summary.trim())
                                    .size(10.5)
                                    .color(theme::current().text),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(4.0);
            }
            if state.messages.is_empty()
                && state.proposals.is_empty()
                && state.summary.trim().is_empty()
            {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Pide a la IA que cree archivos, corrija errores, compile o ejecute pruebas. Las ediciones sobre archivos existentes se muestran como propuesta para que las confirmes.",
                    )
                    .size(10.8)
                    .color(theme::current().text_faint),
                );
            }
            for message in &state.messages {
                let (title, color, body_color) = match message.role {
                    ChatRole::User => ("Tú", theme::current().accent, theme::current().text_bright),
                    ChatRole::Assistant => ("IA", theme::current().success, theme::current().text),
                };
                egui::Frame::NONE
                    .fill(if message.role == ChatRole::User {
                        theme::current().tab_idle_bg
                    } else {
                        theme::current().ide_bg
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
                    .fill(theme::current().tab_idle_bg)
                    .stroke(egui::Stroke::new(1.0_f32, theme::current().border))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width((width - 18.0).max(40.0));
                        ui.label(
                            RichText::new(format!("Propuesta: {}", proposal.display_path))
                                .font(theme::semibold(10.5))
                                .color(theme::current().text_bright),
                        );
                        ui.label(
                            RichText::new(&proposal.summary)
                                .size(10.0)
                                .color(theme::current().text_dim),
                        );
                        preview_block(ui, "Antes", &proposal.old_text, theme::current().error);
                        preview_block(ui, "Después", &proposal.new_text, theme::current().success);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Aplicar").size(10.5).color(Color32::WHITE),
                                    )
                                    .fill(theme::current().accent)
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
                                            .color(theme::current().text_dim),
                                    )
                                    .fill(theme::current().hover)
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
                        .color(theme::current().text_dim),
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
                    .color(theme::current().text_faint),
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
                            theme::current().accent
                        } else {
                            theme::current().hover
                        })
                        .corner_radius(4.0),
                )
                .clicked();
            if state.busy {
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Detener").size(11.0).color(theme::current().error),
                        )
                        .fill(theme::current().hover)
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
                        .color(theme::current().text_faint),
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
        .fill(theme::current().editor_bg)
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
                        .color(theme::current().text_dim),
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
    pub summary: String,
    pub context_limit: u32,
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

fn messages_tokens(messages: &[Value]) -> u32 {
    let mut total = 0u32;
    for message in messages {
        if let Some(content) = message.get("content").and_then(Value::as_str) {
            total = total.saturating_add(estimate_tokens(content)).saturating_add(4);
        }
        if let Some(calls) = message.get("tool_calls") {
            total = total
                .saturating_add(estimate_tokens(&calls.to_string()))
                .saturating_add(4);
        }
    }
    total
}

fn trim_tool_messages(messages: &mut [Value], max_chars: usize) {
    for message in messages.iter_mut() {
        if message.get("role").and_then(Value::as_str) == Some("tool") {
            if let Some(content) = message.get("content").and_then(Value::as_str) {
                if content.chars().count() > max_chars {
                    message["content"] = Value::String(truncate_chars(content, max_chars));
                }
            }
        }
    }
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
    let tools = tools_schema();
    let tools_tokens = estimate_tokens(&tools.to_string());
    let limit = request.context_limit.max(MIN_CONTEXT_LIMIT);
    let threshold = compress_threshold(limit);
    let tool_limit = tool_char_limit(limit);
    let mut summary = request.summary.clone();
    let mut history = request.history.clone();
    let mut context = request.context.clone();
    let mut diagnostics = request.diagnostics.clone();

    // Presupuesto de contexto: comprime los mensajes antiguos en un resumen antes de enviar.
    for _attempt in 0..8 {
        if cancel.load(Ordering::SeqCst) {
            emit(ChatEvent::Done);
            return;
        }
        let system = build_system_prompt(&request.root, &context, &diagnostics, &summary);
        let budget = estimate_tokens(&system)
            .saturating_add(history_tokens(&history, ""))
            .saturating_add(tools_tokens);
        if budget <= threshold {
            break;
        }
        let keep = history.len().min(4);
        if keep < history.len() {
            emit(ChatEvent::Compacting);
            let (older, recent) = split_for_compression(&history, keep);
            let addition = match summarize_with_ai(&config, &summary, &older, &cancel) {
                Some(text) => text,
                None => local_summary(&older),
            };
            if cancel.load(Ordering::SeqCst) {
                emit(ChatEvent::Done);
                return;
            }
            summary = merge_summary(&summary, &addition);
            history = recent;
            emit(ChatEvent::MemoryUpdated {
                summary: summary.clone(),
                messages: history.clone(),
            });
            continue;
        }
        // No hay mensajes antiguos: reduce el contexto del espacio de trabajo y los diagnósticos.
        if context.chars().count() > 600 {
            context = truncate_chars(&context, (context.chars().count() / 2).max(600));
            continue;
        }
        if diagnostics.chars().count() > 400 {
            diagnostics = truncate_chars(&diagnostics, 400);
            continue;
        }
        // Último recurso: recorta el mensaje más largo conservando el más reciente.
        if history.len() > 1 {
            let idx = history
                .iter()
                .enumerate()
                .take(history.len() - 1)
                .max_by_key(|(_, m)| m.text.chars().count())
                .map(|(i, _)| i);
            if let Some(idx) = idx {
                let chars = history[idx].text.chars().count();
                if chars > 80 {
                    history[idx].text = truncate_chars(&history[idx].text, chars / 2);
                    emit(ChatEvent::MemoryUpdated {
                        summary: summary.clone(),
                        messages: history.clone(),
                    });
                    continue;
                }
            }
        }
        break;
    }
    if cancel.load(Ordering::SeqCst) {
        emit(ChatEvent::Done);
        return;
    }

    let system = build_system_prompt(&request.root, &context, &diagnostics, &summary);
    let mut messages: Vec<Value> = vec![json!({"role":"system","content":system})];
    for m in &history {
        messages.push(json!({
            "role": match m.role { ChatRole::User => "user", ChatRole::Assistant => "assistant" },
            "content": m.text
        }));
    }
    for _round in 0..8 {
        if cancel.load(Ordering::SeqCst) {
            emit(ChatEvent::Done);
            return;
        }
        // Antes de cada ronda se comprueba el presupuesto y se recortan resultados de herramientas.
        if messages_tokens(&messages).saturating_add(tools_tokens) > threshold {
            trim_tool_messages(&mut messages, tool_limit);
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
            let result = execute_tool(
                &request.root,
                name,
                &args,
                &diagnostics,
                &emit,
                tool_limit,
            );
            messages.push(json!({
                "role": "tool",
                "tool_call_id": call_id,
                "content": result
            }));
        }
    }
    emit(ChatEvent::Done);
}

fn build_system_prompt(root: &Path, context: &str, diagnostics: &str, summary: &str) -> String {
    let summary_block = if summary.trim().is_empty() {
        String::new()
    } else {
        format!("Resumen de la conversación anterior:\n{}\n\n", summary.trim())
    };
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
         {summary_block}Contexto actual del espacio de trabajo:\n{context}\n\n\
         Diagnósticos recientes:\n{diagnostics}",
        root = root.display(),
        summary_block = summary_block,
        context = context,
        diagnostics = diagnostics,
    )
}

/// Pide a la IA un resumen breve de los mensajes antiguos. Devuelve None si
/// falla o no está configurada, para que el llamador use el respaldo local.
fn summarize_with_ai(
    config: &AiConfig,
    previous: &str,
    older: &[ChatMessage],
    cancel: &Arc<AtomicBool>,
) -> Option<String> {
    if !config.is_configured() {
        return None;
    }
    let mut transcript = String::new();
    for message in older {
        let prefix = match message.role {
            ChatRole::User => "Usuario",
            ChatRole::Assistant => "IA",
        };
        transcript.push_str(&format!(
            "{prefix}: {}\n",
            truncate_chars(message.text.trim(), 2000)
        ));
        if transcript.chars().count() > 18000 {
            break;
        }
    }
    let transcript = truncate_chars(&transcript, 20000);
    let mut content = String::new();
    if !previous.trim().is_empty() {
        content.push_str(&format!("Resumen anterior:\n{}\n\n", previous.trim()));
    }
    content.push_str(&format!("Conversación a resumir:\n{transcript}"));
    content.push_str(
        "\nDevuelve un resumen breve en español con los objetivos, decisiones, archivos y pendientes importantes. No inventes datos.",
    );
    let messages = vec![
        json!({"role": "system", "content": "Eres un asistente que resume conversaciones de desarrollo de software en español, de forma breve y fiel."}),
        json!({"role": "user", "content": content}),
    ];
    match call_ai_text(config, &messages, cancel) {
        Ok(value) => value
            .get("choices")
            .and_then(Value::as_array)
            .and_then(|c| c.first())
            .and_then(|c| c.get("message"))
            .and_then(|m| m.get("content"))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        Err(_) => None,
    }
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
    call_ai_request(config, messages, Some(tools), None, cancel)
}

fn call_ai_text(
    config: &AiConfig,
    messages: &[Value],
    cancel: &Arc<AtomicBool>,
) -> Result<Value, String> {
    call_ai_request(config, messages, None, Some(800), cancel)
}

fn call_ai_request(
    config: &AiConfig,
    messages: &[Value],
    tools: Option<&Value>,
    max_tokens: Option<u32>,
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
    let mut payload = json!({
        "model": config.model.trim(),
        "messages": messages,
        "temperature": 0.2
    });
    if let Some(tools) = tools {
        payload["tools"] = tools.clone();
        payload["tool_choice"] = json!("auto");
    }
    if let Some(max_tokens) = max_tokens {
        payload["max_tokens"] = json!(max_tokens);
    }
    let body = payload.to_string();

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
    tool_limit: usize,
) -> String {
    match name {
        "read_file" => {
            let Some(path) = args.get("path").and_then(Value::as_str) else {
                return "Error: falta el parámetro path".into();
            };
            match resolve_path(root, path).and_then(|p| {
                std::fs::read_to_string(&p).map_err(|e| format!("No se pudo leer {}: {e}", p.display()))
            }) {
                Ok(content) => truncate_chars(&content, tool_limit),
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
                truncate_chars(diagnostics, tool_limit)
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
        let result = execute_tool(&dir, "edit_file", &args, "", &emit, 24000);
        assert!(result.contains("Propuesta"));
        assert!(proposal.borrow().is_some());
        // El archivo no cambia hasta que el usuario confirme.
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "class A { }");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn estimate_tokens_uses_chars_over_four() {
        assert_eq!(estimate_tokens(""), 0);
        assert_eq!(estimate_tokens("hola"), 1);
        assert_eq!(estimate_tokens("12345"), 2);
        assert_eq!(estimate_tokens(&"a".repeat(400)), 100);
    }

    #[test]
    fn effective_limit_is_auto_or_manual_with_minimum() {
        let mut cfg = AiConfig::default();
        cfg.model = "gpt-4o-mini".into();
        cfg.context_limit = 0;
        assert_eq!(effective_context_limit(&cfg), 128_000);
        cfg.model = "gpt-4.1-mini".into();
        assert_eq!(effective_context_limit(&cfg), 1_000_000);
        cfg.model = "modelo-desconocido".into();
        assert_eq!(effective_context_limit(&cfg), 16_000);
        cfg.context_limit = 2048;
        assert_eq!(effective_context_limit(&cfg), 2048);
        cfg.context_limit = 100;
        assert_eq!(effective_context_limit(&cfg), MIN_CONTEXT_LIMIT);
    }

    #[test]
    fn compress_threshold_reserves_a_quarter() {
        assert_eq!(compress_threshold(128_000), 76_800);
        assert_eq!(compress_threshold(16_000), 9_600);
        assert_eq!(compress_threshold(1024), 409);
    }

    #[test]
    fn context_indicator_and_token_format() {
        assert_eq!(format_tokens(820), "820");
        assert_eq!(format_tokens(3_200), "3,2 k");
        assert_eq!(format_tokens(32_000), "32 k");
        assert_eq!(
            format_context_indicator(3_200, 32_000, false),
            "Contexto: 3,2 k / 32 k tokens (10 %)"
        );
        assert!(format_context_indicator(3_200, 32_000, true).ends_with("· resumen activo"));
    }

    #[test]
    fn user_message_is_limited_to_half_the_budget() {
        let (text, truncated) = limit_user_message("hola", 16_000);
        assert!(!truncated);
        assert_eq!(text, "hola");
        let long = "x".repeat(100_000);
        let (text, truncated) = limit_user_message(&long, 1024);
        assert!(truncated);
        assert!(text.chars().count() < long.chars().count());
    }

    #[test]
    fn memory_key_is_stable_and_unique_per_workspace() {
        let a = memory_key(Some(Path::new("C:\\Repo\\App")));
        let b = memory_key(Some(Path::new("c:/repo/app")));
        let c = memory_key(Some(Path::new("C:/Repo/Otro")));
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_eq!(memory_key(None), "sin-espacio");
        assert!(a.ends_with(".json") == false);
        assert!(memory_path(Some(Path::new("C:/Repo/App")))
            .to_string_lossy()
            .ends_with(&format!("chat{sep}{a}.json", sep = std::path::MAIN_SEPARATOR)));
    }

    #[test]
    fn memory_save_load_and_atomic_file() {
        let dir = std::env::temp_dir().join(format!("vcs_chat_mem_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = Path::new("C:/Repo/Memoria");
        let messages = vec![
            ChatMessage { role: ChatRole::User, text: "Hola".into() },
            ChatMessage { role: ChatRole::Assistant, text: "¿En qué te ayudo?".into() },
        ];
        let memory = ChatMemory::new("Resumen previo".into(), messages.clone());
        save_memory_in(&dir, Some(root), &memory).unwrap();
        let file = memory_path_in(&dir, Some(root));
        let raw = std::fs::read_to_string(&file).unwrap();
        let value: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(value["version"], 1);
        assert_eq!(value["summary"], "Resumen previo");
        assert_eq!(value["messages"].as_array().unwrap().len(), 2);
        assert_eq!(value["messages"][0]["role"], "user");
        assert_eq!(value["messages"][0]["text"], "Hola");
        assert_eq!(value["messages"][1]["role"], "assistant");
        assert!(dir.join(format!("{}.json.tmp", memory_key(Some(root)))).exists() == false);
        let loaded = load_memory_in(&dir, Some(root)).unwrap();
        assert_eq!(loaded.version, 1);
        assert_eq!(loaded.summary, "Resumen previo");
        assert_eq!(loaded.messages.len(), 2);
        assert_eq!(loaded.messages[0].role, ChatRole::User);
        assert_eq!(loaded.messages[1].text, "¿En qué te ayudo?");
        delete_memory_in(&dir, Some(root));
        assert!(load_memory_in(&dir, Some(root)).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn memory_limits_to_two_hundred_messages_and_ignores_corrupt_files() {
        let dir = std::env::temp_dir().join(format!("vcs_chat_cap_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = Path::new("C:/Repo/Cap");
        let messages: Vec<ChatMessage> = (0..230)
            .map(|i| ChatMessage { role: ChatRole::User, text: format!("m{i}") })
            .collect();
        let memory = ChatMemory::new(String::new(), messages);
        assert_eq!(memory.messages.len(), MAX_MEMORY_MESSAGES);
        save_memory_in(&dir, Some(root), &memory).unwrap();
        let loaded = load_memory_in(&dir, Some(root)).unwrap();
        assert_eq!(loaded.messages.len(), MAX_MEMORY_MESSAGES);
        assert_eq!(loaded.messages[0].text, "m30");
        let file = memory_path_in(&dir, Some(root));
        std::fs::write(&file, "{ no es json").unwrap();
        assert!(load_memory_in(&dir, Some(root)).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn local_summary_is_deterministic_and_splits_recent_messages() {
        let history: Vec<ChatMessage> = (0..10)
            .map(|i| ChatMessage {
                role: if i % 2 == 0 { ChatRole::User } else { ChatRole::Assistant },
                text: format!("mensaje {i} con    espacios"),
            })
            .collect();
        let (older, recent) = split_for_compression(&history, 4);
        assert_eq!(older.len(), 6);
        assert_eq!(recent.len(), 4);
        assert_eq!(recent[3].text, "mensaje 9 con    espacios");
        let a = local_summary(&older);
        let b = local_summary(&older);
        assert_eq!(a, b);
        assert!(a.contains("Usuario: mensaje 0 con espacios"));
        assert!(a.contains("IA: mensaje 3 con espacios"));
        assert!(!a.contains("mensaje 9"));
        let merged = merge_summary("Resumen previo", &a);
        assert!(merged.starts_with("Resumen previo"));
        assert!(merged.contains("Resumen local"));
    }
}
