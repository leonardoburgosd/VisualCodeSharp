//! Actualizaciones desde la rama `main` de GitHub.
//!
//! Guarda el commit instalado en `%APPDATA%\VisualCodeSharp\update.json`,
//! interpreta la respuesta de la API de GitHub o de `git ls-remote`, descarga
//! el código en `%LOCALAPPDATA%\VisualCodeSharp\updates\<sha>` e instala los
//! binarios compilados con una copia de seguridad previa.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const REPO_URL: &str = "https://github.com/leonardoburgosd/VisualCodeSharp.git";
pub const API_COMMIT_URL: &str =
    "https://api.github.com/repos/leonardoburgosd/VisualCodeSharp/commits/main";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateState {
    #[serde(default)]
    pub installed_commit: Option<String>,
    #[serde(default)]
    pub checked_at: Option<i64>,
    #[serde(default)]
    pub skipped_sha: Option<String>,
}

impl UpdateState {
    pub fn load() -> Self {
        Self::load_from(&update_file())
    }

    pub fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<UpdateState>(&text).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = self.save_to(&update_file());
    }

    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let text = serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".into());
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::remove_file(path);
            std::fs::rename(&tmp, path)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateCheck {
    pub sha: String,
    pub message: String,
}

impl UpdateCheck {
    pub fn short_sha(&self) -> String {
        self.sha.chars().take(7).collect()
    }
}

/// Extracts the commit SHA and first message line from the GitHub API response.
pub fn parse_api_commit(text: &str) -> Option<UpdateCheck> {
    let value: Value = serde_json::from_str(text).ok()?;
    let sha = value.get("sha")?.as_str()?.trim().to_string();
    if !is_sha(&sha) {
        return None;
    }
    let message = value
        .get("commit")
        .and_then(|commit| commit.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    Some(UpdateCheck { sha, message })
}

/// Parses `git ls-remote <url> refs/heads/main`.
pub fn parse_ls_remote(text: &str) -> Option<UpdateCheck> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let sha = parts.next().unwrap_or("");
        if is_sha(sha) {
            return Some(UpdateCheck {
                sha: sha.to_string(),
                message: String::new(),
            });
        }
    }
    None
}

pub fn parse_rev_parse(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| is_sha(line))
        .map(str::to_string)
}

pub fn is_sha(text: &str) -> bool {
    let len = text.len();
    (len == 40 || len == 64) && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// Devuelve el SHA recortado si es un hexadecimal de 40 o 64 caracteres.
pub fn valid_sha(text: Option<&str>) -> Option<&str> {
    let text = text?.trim();
    let len = text.len();
    if (len == 40 || len == 64) && text.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(text)
    } else {
        None
    }
}

/// Commit incrustado en el ejecutable al compilar mediante `build.rs`.
pub fn embedded_commit() -> Option<&'static str> {
    valid_sha(option_env!("VCS_BUILD_COMMIT"))
}

/// Versión instalada efectiva: commit incrustado → `update.json` → desconocida.
pub fn resolve_installed_commit(embedded: Option<&str>, stored: Option<&str>) -> Option<String> {
    valid_sha(embedded)
        .or_else(|| valid_sha(stored))
        .map(str::to_string)
}

/// Versión instalada efectiva de este ejecutable con el estado guardado.
pub fn effective_installed(state: &UpdateState) -> Option<String> {
    resolve_installed_commit(embedded_commit(), state.installed_commit.as_deref())
}

/// Hay actualización solo si se conoce la versión instalada y difiere de la
/// remota. Con versión desconocida se devuelve `false` (se establece como
/// referencia en la primera comprobación).
pub fn update_available(installed: Option<&str>, remote: &str) -> bool {
    match valid_sha(installed) {
        Some(commit) => !commit.eq_ignore_ascii_case(remote.trim()),
        None => false,
    }
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn app_data_dir() -> PathBuf {
    crate::platform::config_dir()
}

pub fn update_file() -> PathBuf {
    app_data_dir().join("update.json")
}

fn local_app_data_dir() -> PathBuf {
    crate::platform::data_dir()
}

pub fn update_source_dir(sha: &str) -> PathBuf {
    local_app_data_dir().join("updates").join(sha)
}

pub fn backup_dir(timestamp: i64) -> PathBuf {
    local_app_data_dir()
        .join("backup")
        .join(timestamp.to_string())
}

pub fn built_exe_dir(source: &Path) -> PathBuf {
    source.join("target").join("release")
}

pub fn built_exe(source: &Path) -> PathBuf {
    built_exe_dir(source).join(crate::platform::exe_name())
}

pub fn built_sidecar_dir(source: &Path) -> PathBuf {
    source
        .join("src-dotnet")
        .join("RoslynBridge")
        .join("bin")
        .join("Release")
        .join("net10.0")
}

fn copy_dir_files(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|err| format!("No se pudo crear {}: {err}", to.display()))?;
    for entry in std::fs::read_dir(from).map_err(|err| format!("No se pudo leer {}: {err}", from.display()))? {
        let entry = entry.map_err(|err| err.to_string())?;
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name();
            std::fs::copy(&path, to.join(name))
                .map_err(|err| format!("No se pudo copiar {}: {err}", path.display()))?;
        }
    }
    Ok(())
}

/// Copies the Release binaries built from `source` over the installed app.
/// Keeps a backup in `%LOCALAPPDATA%\VisualCodeSharp\backup\<fecha>\` and
/// restores it if any copy fails.
pub fn install_build(source: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| format!("No se pudo localizar el ejecutable: {err}"))?;
    let install_dir = exe
        .parent()
        .ok_or_else(|| "No se pudo obtener la carpeta de instalación".to_string())?
        .to_path_buf();
    let new_exe = built_exe(source);
    if !new_exe.is_file() {
        return Err(format!(
            "No se encontró el ejecutable compilado: {}",
            new_exe.display()
        ));
    }
    let new_sidecar = built_sidecar_dir(source);
    if !new_sidecar.is_dir() {
        return Err(format!(
            "No se encontró el sidecar Roslyn compilado: {}",
            new_sidecar.display()
        ));
    }

    let backup = backup_dir(now_unix());
    std::fs::create_dir_all(&backup).map_err(|err| format!("No se pudo crear la copia de seguridad: {err}"))?;
    let backup_exe = backup.join(crate::platform::exe_name());
    std::fs::copy(&exe, &backup_exe).map_err(|err| format!("No se pudo guardar la copia de seguridad: {err}"))?;
    let current_sidecar = vcs_csharp::locate_sidecar().and_then(|path| path.parent().map(Path::to_path_buf));
    if let Some(dir) = &current_sidecar {
        if dir.is_dir() {
            let _ = copy_dir_files(dir, &backup.join("sidecar"));
        }
    }

    let sidecar_target = install_dir.join("sidecar");
    if let Err(err) = copy_dir_files(&new_sidecar, &sidecar_target) {
        let _ = restore_backup(&backup_exe, &exe, &backup.join("sidecar"), &sidecar_target);
        return Err(err);
    }

    #[cfg(not(windows))]
    {
        // En Linux/Unix se puede sobrescribir el ejecutable en marcha sin el
        // renombrado a `.old` de Windows. Se conserva el permiso de ejecución.
        if let Err(err) = std::fs::copy(&new_exe, &exe) {
            let _ = restore_backup(&backup_exe, &exe, &backup.join("sidecar"), &sidecar_target);
            return Err(format!("No se pudo instalar el ejecutable: {err}"));
        }
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755));
        }
    }
    #[cfg(windows)]
    {
        let old_exe = exe.with_file_name(format!(
            "{}.old",
            exe.file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_else(|| crate::platform::exe_name().to_string())
        ));
        let _ = std::fs::remove_file(&old_exe);
        let renamed = std::fs::rename(&exe, &old_exe).is_ok();
        if !renamed {
            if let Err(err) = std::fs::copy(&new_exe, &exe) {
                let _ = restore_backup(&backup_exe, &exe, &backup.join("sidecar"), &sidecar_target);
                return Err(format!("No se pudo instalar el ejecutable: {err}"));
            }
        } else if let Err(err) = std::fs::copy(&new_exe, &exe) {
            let _ = std::fs::rename(&old_exe, &exe);
            let _ = restore_backup(&backup_exe, &exe, &backup.join("sidecar"), &sidecar_target);
            return Err(format!("No se pudo instalar el ejecutable: {err}"));
        }
        let _ = std::fs::remove_file(&old_exe);
    }
    Ok(())
}

fn restore_backup(
    backup_exe: &Path,
    exe: &Path,
    backup_sidecar: &Path,
    sidecar_target: &Path,
) -> std::io::Result<()> {
    if backup_exe.is_file() {
        let _ = std::fs::rename(exe, exe.with_extension("failed"));
        let _ = std::fs::copy(backup_exe, exe);
    }
    if backup_sidecar.is_dir() && sidecar_target.is_dir() {
        let _ = copy_dir_files(backup_sidecar, sidecar_target);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_api_commit() {
        let json = r#"{
            "sha": "0123456789abcdef0123456789abcdef01234567",
            "commit": { "message": "Feature: nueva función\n\nDetalle" }
        }"#;
        let check = parse_api_commit(json).expect("commit");
        assert_eq!(check.sha, "0123456789abcdef0123456789abcdef01234567");
        assert_eq!(check.message, "Feature: nueva función");
    }

    #[test]
    fn parses_ls_remote_output() {
        let text = "abcdef0123456789abcdef0123456789abcdef01\trefs/heads/main\n";
        let check = parse_ls_remote(text).expect("commit");
        assert_eq!(check.sha, "abcdef0123456789abcdef0123456789abcdef01");
    }

    #[test]
    fn detects_update_available() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        assert!(!update_available(Some(sha), sha));
        assert!(!update_available(Some(&sha.to_uppercase()), sha));
        assert!(update_available(Some("1111111111111111111111111111111111111111"), sha));
        assert!(!update_available(None, sha));
    }

    #[test]
    fn resolves_installed_commit_priority() {
        let embedded = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let stored = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
        let sha256 = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
        assert_eq!(
            resolve_installed_commit(Some(embedded), Some(stored)),
            Some(embedded.to_string())
        );
        assert_eq!(
            resolve_installed_commit(None, Some(stored)),
            Some(stored.to_string())
        );
        assert_eq!(
            resolve_installed_commit(Some("no-es-un-sha"), Some(stored)),
            Some(stored.to_string())
        );
        assert_eq!(resolve_installed_commit(None, Some("abc")), None);
        assert_eq!(resolve_installed_commit(Some(""), None), None);
        assert_eq!(resolve_installed_commit(None, None), None);
        assert_eq!(
            resolve_installed_commit(Some(sha256), None),
            Some(sha256.to_string())
        );
    }

    #[test]
    fn unknown_installed_does_not_report_update() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        assert!(!update_available(None, sha));
        assert!(!update_available(Some("no-valido"), sha));
        let state = UpdateState::default();
        let _ = effective_installed(&state);
    }

    #[test]
    fn update_state_roundtrip() {
        let dir = std::env::temp_dir().join(format!("vcs-updater-test-{}", now_unix()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("update.json");
        let state = UpdateState {
            installed_commit: Some("abc".into()),
            checked_at: Some(42),
            skipped_sha: Some("def".into()),
        };
        state.save_to(&file).expect("save");
        assert_eq!(UpdateState::load_from(&file), state);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
