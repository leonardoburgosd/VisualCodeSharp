//! Integración con el escritorio Linux (spec 063).
//!
//! Escribe el lanzador `.desktop` y el icono en el directorio de datos del
//! usuario (`$XDG_DATA_HOME` o `~/.local/share`) para que la ventana use el
//! icono de la app en la barra de tareas y aparezca en el menú de aplicaciones,
//! aunque se ejecute el binario descomprimido sin instalar.

#![cfg_attr(windows, allow(dead_code))]

use std::path::{Path, PathBuf};

/// Identificador de la app. Debe coincidir con el nombre del archivo `.desktop`
/// y con `ViewportBuilder::with_app_id` para que Wayland asocie la ventana al
/// icono y al lanzador.
pub const APP_ID: &str = "visualcodesharp";
/// Nombre visible de la app.
pub const APP_NAME: &str = "Visual Code Sharp";

/// Comilla la ruta del ejecutable para la clave `Exec` del archivo `.desktop`.
pub fn quote_exec(path: &Path) -> String {
    let raw = path.to_string_lossy();
    if raw
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '"' | '\'' | '\\' | '$' | '`'))
    {
        let escaped = raw.replace('\\', "\\\\").replace('"', "\\\"");
        format!("\"{escaped}\"")
    } else {
        raw.to_string()
    }
}

/// Contenido del lanzador `.desktop` para el ejecutable indicado.
pub fn desktop_entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version=1.0\n\
Name={APP_NAME}\n\
Comment=IDE ligero para C# y .NET\n\
Exec={} %F\n\
Icon={APP_ID}\n\
Terminal=false\n\
Categories=Development;IDE;TextEditor;\n\
StartupWMClass={APP_ID}\n\
StartupNotify=true\n",
        quote_exec(exe)
    )
}

/// Directorio de datos del usuario (`$XDG_DATA_HOME` o `~/.local/share`).
pub fn data_home(get: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    if let Some(data) = get("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(data);
    }
    if let Some(home) = get("HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(home).join(".local").join("share");
    }
    std::env::temp_dir().join("VisualCodeSharp").join("share")
}

/// Escribe el lanzador y el icono si faltan o si su contenido cambió.
/// Devuelve `true` si escribió algún archivo.
pub fn write_integration(data_home: &Path, exe: &Path, icon_png: &[u8]) -> std::io::Result<bool> {
    let apps_dir = data_home.join("applications");
    let icons_dir = data_home
        .join("icons")
        .join("hicolor")
        .join("256x256")
        .join("apps");
    let desktop_path = apps_dir.join(format!("{APP_ID}.desktop"));
    let icon_path = icons_dir.join(format!("{APP_ID}.png"));
    let entry = desktop_entry(exe);

    let mut changed = false;
    if std::fs::read_to_string(&desktop_path).ok().as_deref() != Some(entry.as_str()) {
        std::fs::create_dir_all(&apps_dir)?;
        std::fs::write(&desktop_path, entry.as_bytes())?;
        changed = true;
    }
    if std::fs::read(&icon_path).ok().as_deref() != Some(icon_png) {
        std::fs::create_dir_all(&icons_dir)?;
        std::fs::write(&icon_path, icon_png)?;
        changed = true;
    }
    Ok(changed)
}

/// Actualiza las cachés del escritorio y del icono si los comandos existen.
fn refresh_caches(data_home: &Path) {
    let apps_dir = data_home.join("applications");
    let _ = std::process::Command::new("update-desktop-database")
        .arg(&apps_dir)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = std::process::Command::new("gtk-update-icon-cache")
        .args(["-q", "-t"])
        .arg(data_home.join("icons").join("hicolor"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

/// Asegura el lanzador y el icono del usuario para el ejecutable actual.
/// No hace nada si falla (la app sigue funcionando sin integración).
pub fn ensure_integration(icon_png: &[u8]) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let home = data_home(&|key| std::env::var(key).ok());
    if let Ok(changed) = write_integration(&home, &exe, icon_png) {
        if changed {
            refresh_caches(&home);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_entry_uses_app_id_and_exec() {
        let entry = desktop_entry(Path::new("/home/me/.local/bin/visualcodesharp"));
        assert!(entry.contains("Name=Visual Code Sharp"));
        assert!(entry.contains("Exec=/home/me/.local/bin/visualcodesharp %F"));
        assert!(entry.contains("Icon=visualcodesharp"));
        assert!(entry.contains("StartupWMClass=visualcodesharp"));
    }

    #[test]
    fn quote_exec_wraps_paths_with_spaces() {
        assert_eq!(quote_exec(Path::new("/opt/vcs/visualcodesharp")), "/opt/vcs/visualcodesharp");
        assert_eq!(
            quote_exec(Path::new("/home/me/Mis Apps/visualcodesharp")),
            "\"/home/me/Mis Apps/visualcodesharp\""
        );
    }

    #[test]
    fn data_home_respects_xdg_and_home() {
        let get = |pairs: &[(&str, &str)]| {
            let map: std::collections::HashMap<String, String> = pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            move |key: &str| map.get(key).cloned()
        };
        let custom = get(&[("XDG_DATA_HOME", "/data/custom"), ("HOME", "/home/me")]);
        assert_eq!(data_home(&custom), PathBuf::from("/data/custom"));
        let home = get(&[("HOME", "/home/me")]);
        assert_eq!(data_home(&home), PathBuf::from("/home/me/.local/share"));
    }

    #[test]
    fn write_integration_creates_and_updates_files() {
        let dir = std::env::temp_dir().join(format!(
            "vcs-desktop-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let exe = Path::new("/home/me/.local/bin/visualcodesharp");
        let icon = b"\x89PNG fake";
        assert!(write_integration(&dir, exe, icon).unwrap());
        assert!(!write_integration(&dir, exe, icon).unwrap());

        let desktop = dir.join("applications").join("visualcodesharp.desktop");
        let text = std::fs::read_to_string(&desktop).unwrap();
        assert!(text.contains("StartupWMClass=visualcodesharp"));
        let icon_path = dir
            .join("icons")
            .join("hicolor")
            .join("256x256")
            .join("apps")
            .join("visualcodesharp.png");
        assert_eq!(std::fs::read(&icon_path).unwrap(), icon);

        assert!(write_integration(&dir, Path::new("/opt/vcs/visualcodesharp"), icon).unwrap());
        let text = std::fs::read_to_string(&desktop).unwrap();
        assert!(text.contains("Exec=/opt/vcs/visualcodesharp %F"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
