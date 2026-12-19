//! Recent solutions/projects/folders for the Visual Studio 2026 style launch window.


#![allow(dead_code)]

use std::path::{Path, PathBuf};

use std::time::{SystemTime, UNIX_EPOCH};


use chrono::{DateTime, Datelike, Local, TimeZone};

use serde::{Deserialize, Serialize};


const MAX_RECENTS: usize = 40;

#[derive(Clone, Debug, Serialize, Deserialize)]

pub struct RecentEntry {
    pub name: String,
    pub path: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    pub timestamp: i64,
}

fn default_kind() -> String {
    "folder".into()
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct RecentFile {
    #[serde(default)]
    entries: Vec<RecentEntry>,
}


pub struct Recents {
    entries: Vec<RecentEntry>,
    file: PathBuf,
}

impl Recents {
    pub fn load() -> Self {
        let file = recents_file();
        let entries = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str::<RecentFile>(&text).ok())
            .map(|file| file.entries)
            .unwrap_or_default();
        let mut entries = entries;
        entries.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
        entries.truncate(MAX_RECENTS);
        Self { entries, file }
    }

    pub fn save(&self) {
        if let Some(parent) = self.file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = RecentFile {
            entries: self.entries.clone(),
        };
        if let Ok(text) = serde_json::to_string_pretty(&file) {
            let _ = std::fs::write(&self.file, text);
        }
    }

    pub fn add(&mut self, path: &Path, name: impl Into<String>, kind: &str) {
        let key = normalize_key(path);
        self.entries.retain(|entry| normalize_key(Path::new(&entry.path)) != key);
        self.entries.insert(
            0,
            RecentEntry {
                name: name.into(),
                path: path.to_string_lossy().to_string(),
                kind: kind.to_string(),
                timestamp: now_unix(),
            },
        );
        self.entries.truncate(MAX_RECENTS);
        self.save();
    }

    pub fn remove(&mut self, path: &str) {
        let key = normalize_key(Path::new(path));
        self.entries.retain(|entry| normalize_key(Path::new(&entry.path)) != key);
        self.save();
    }

    pub fn entries(&self) -> &[RecentEntry] {
        &self.entries
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn filtered(&self, query: &str) -> Vec<&RecentEntry> {
        let query = query.trim().to_lowercase();
        self.entries
            .iter()
            .filter(|entry| {
                query.is_empty()
                    || entry.name.to_lowercase().contains(&query)
                    || entry.path.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// Groups filtered recents in the same order as the Visual Studio launch window.
    pub fn groups(&self, query: &str) -> Vec<(&'static str, Vec<&RecentEntry>)> {
        let today = Local::now().date_naive();
        let mut groups: Vec<(&'static str, Vec<&RecentEntry>)> = vec![
            ("Hoy", Vec::new()),
            ("Ayer", Vec::new()),
            ("Esta semana", Vec::new()),
            ("Anterior", Vec::new()),
        ];
        for entry in self.filtered(query) {
            let date = timestamp_to_local(entry.timestamp)
                .map(|dt| dt.date_naive())
                .unwrap_or(today);
            let days = (today - date).num_days();
            let index = if days <= 0 {
                0
            } else if days == 1 {
                1
            } else if days < 7 {
                2
            } else {
                3
            };
            groups[index].1.push(entry);
        }
        groups.retain(|(_, entries)| !entries.is_empty());
        groups
    }
}


pub fn format_timestamp(timestamp: i64) -> String {
    timestamp_to_local(timestamp)
        .map(|dt| dt.format("%d/%m/%Y %H:%M").to_string())
        .unwrap_or_default()
}

fn timestamp_to_local(timestamp: i64) -> Option<DateTime<Local>> {
    Local.timestamp_opt(timestamp, 0).single()
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn recents_file() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        return PathBuf::from(appdata)
            .join("VisualCodeSharp")
            .join("recent.json");
    }
    if let Ok(config) = std::env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(config)
            .join("VisualCodeSharp")
            .join("recent.json");
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home)
        .join(".config")
        .join("VisualCodeSharp")
        .join("recent.json")
}

fn normalize_key(path: &Path) -> String {
    let text = path.to_string_lossy().to_string();
    if cfg!(windows) {
        text.trim_end_matches(['\\', '/']).to_lowercase()
    } else {
        text.trim_end_matches('/').to_string()
    }
}


pub fn kind_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();
    match ext.as_str() {
        "sln" | "slnx" => "solution",
        "csproj" => "project",
        "code-workspace" => "workspace",
        _ if path.is_dir() => "folder",
        _ => "file",
    }
}


pub fn display_name(path: &Path) -> String {
    if path.is_dir() {
        return path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
    }
    path.file_stem()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string())
}


pub fn day_label(timestamp: i64) -> String {
    let Some(dt) = timestamp_to_local(timestamp) else {
        return String::new();
    };
    let today = Local::now().date_naive();
    let days = (today - dt.date_naive()).num_days();
    match days {
        0 => "hoy".into(),
        1 => "ayer".into(),
        n if n < 7 => format!("hace {n} días"),
        _ => format!("{}", dt.year()),
    }
}
