//! Utilidades dependientes de la plataforma (Windows y Linux/Unix).
//!
//! Centraliza las rutas de configuración y datos, el nombre del ejecutable y
//! los comandos de compilación de la actualización para no depender de
//! PowerShell ni de `%APPDATA%` fuera de Windows.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

/// `true` en Windows.
pub fn is_windows() -> bool {
    cfg!(windows)
}

/// Nombre del ejecutable de la aplicación según la plataforma.
pub fn exe_name() -> &'static str {
    if cfg!(windows) {
        "visualcodesharp.exe"
    } else {
        "visualcodesharp"
    }
}

/// Directorio de configuración (`recent.json`, `update.json`).
///
/// Windows: `%APPDATA%\VisualCodeSharp`. Linux: `$XDG_CONFIG_HOME/VisualCodeSharp`
/// o `~/.config/VisualCodeSharp`.
pub fn config_dir() -> PathBuf {
    config_dir_impl(cfg!(windows), &|key| std::env::var(key).ok())
}

/// Directorio de datos (actualizaciones y copias de seguridad).
///
/// Windows: `%LOCALAPPDATA%\VisualCodeSharp`. Linux: `$XDG_DATA_HOME/VisualCodeSharp`
/// o `~/.local/share/VisualCodeSharp`.
pub fn data_dir() -> PathBuf {
    data_dir_impl(cfg!(windows), &|key| std::env::var(key).ok())
}

/// Directorio temporal de la aplicación (último recurso si faltan variables).
fn fallback_dir() -> PathBuf {
    std::env::temp_dir().join("VisualCodeSharp")
}

fn config_dir_impl(is_windows: bool, get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if is_windows {
        if let Some(appdata) = get("APPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(appdata).join("VisualCodeSharp");
        }
    }
    if let Some(config) = get("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(config).join("VisualCodeSharp");
    }
    if let Some(home) = get("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home)
            .join(".config")
            .join("VisualCodeSharp");
    }
    if let Some(profile) = get("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(profile)
            .join(".config")
            .join("VisualCodeSharp");
    }
    fallback_dir()
}

fn data_dir_impl(is_windows: bool, get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if is_windows {
        if let Some(local) = get("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(local).join("VisualCodeSharp");
        }
    }
    if let Some(data) = get("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(data).join("VisualCodeSharp");
    }
    if let Some(home) = get("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("VisualCodeSharp");
    }
    if let Some(profile) = get("USERPROFILE").filter(|v| !v.is_empty()) {
        return PathBuf::from(profile)
            .join(".local")
            .join("share")
            .join("VisualCodeSharp");
    }
    fallback_dir()
}

/// Script de compilación de la actualización incluido en la descarga.
pub fn update_build_script(source: &Path) -> PathBuf {
    if cfg!(windows) {
        source.join("scripts").join("build.ps1")
    } else {
        source.join("scripts").join("build.sh")
    }
}

/// Programa y argumentos para compilar la actualización en Release.
pub fn update_build_command(source: &Path) -> (PathBuf, Vec<String>) {
    let script = update_build_script(source);
    if cfg!(windows) {
        (
            PathBuf::from("powershell"),
            vec![
                "-NoProfile".to_string(),
                "-ExecutionPolicy".to_string(),
                "Bypass".to_string(),
                "-File".to_string(),
                script.to_string_lossy().to_string(),
                "-Configuration".to_string(),
                "Release".to_string(),
            ],
        )
    } else {
        (
            PathBuf::from("bash"),
            vec![
                script.to_string_lossy().to_string(),
                "--release".to_string(),
            ],
        )
    }
}

/// Comando para abrir una carpeta en el explorador del sistema.
pub fn reveal_command(path: &Path, is_file: bool) -> (PathBuf, Vec<String>) {
    if cfg!(windows) {
        let arg = if is_file {
            format!("/select,{}", path.display())
        } else {
            path.display().to_string()
        };
        (PathBuf::from("explorer.exe"), vec![arg])
    } else {
        let target = if is_file || !path.is_dir() {
            path.parent().map(Path::to_path_buf).unwrap_or_else(|| path.to_path_buf())
        } else {
            path.to_path_buf()
        };
        (PathBuf::from("xdg-open"), vec![target.to_string_lossy().to_string()])
    }
}

/// Comando para abrir una URL en el navegador del sistema.
pub fn open_url_command(url: &str) -> (PathBuf, Vec<String>) {
    if cfg!(windows) {
        (
            PathBuf::from("rundll32"),
            vec!["url.dll,FileProtocolHandler".to_string(), url.to_string()],
        )
    } else if cfg!(target_os = "macos") {
        (PathBuf::from("open"), vec![url.to_string()])
    } else {
        (PathBuf::from("xdg-open"), vec![url.to_string()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |key: &str| map.get(key).cloned()
    }

    #[test]
    fn windows_config_uses_appdata() {
        let get = env(&[("APPDATA", r"C:\Users\me\AppData\Roaming"), ("HOME", "/home/me")]);
        assert_eq!(
            config_dir_impl(true, &get),
            PathBuf::from(r"C:\Users\me\AppData\Roaming").join("VisualCodeSharp")
        );
        let get = env(&[("LOCALAPPDATA", r"C:\Users\me\AppData\Local"), ("HOME", "/home/me")]);
        assert_eq!(
            data_dir_impl(true, &get),
            PathBuf::from(r"C:\Users\me\AppData\Local").join("VisualCodeSharp")
        );
    }

    #[test]
    fn linux_uses_xdg_dirs() {
        let get = env(&[
            ("XDG_CONFIG_HOME", "/home/me/.config-custom"),
            ("XDG_DATA_HOME", "/home/me/.data-custom"),
            ("HOME", "/home/me"),
        ]);
        assert_eq!(
            config_dir_impl(false, &get),
            PathBuf::from("/home/me/.config-custom/VisualCodeSharp")
        );
        assert_eq!(
            data_dir_impl(false, &get),
            PathBuf::from("/home/me/.data-custom/VisualCodeSharp")
        );
    }

    #[test]
    fn linux_falls_back_to_home_and_temp() {
        let get = env(&[("HOME", "/home/me")]);
        assert_eq!(
            config_dir_impl(false, &get),
            PathBuf::from("/home/me/.config/VisualCodeSharp")
        );
        assert_eq!(
            data_dir_impl(false, &get),
            PathBuf::from("/home/me/.local/share/VisualCodeSharp")
        );
        let empty = env(&[]);
        assert!(config_dir_impl(false, &empty).ends_with("VisualCodeSharp"));
    }

    #[test]
    fn exe_name_matches_platform() {
        if cfg!(windows) {
            assert_eq!(exe_name(), "visualcodesharp.exe");
        } else {
            assert_eq!(exe_name(), "visualcodesharp");
        }
    }
}
