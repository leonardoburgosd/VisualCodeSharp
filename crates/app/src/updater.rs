//! Actualizaciones con paquetes precompilados por sistema operativo.
//!
//! La app lee `updates/<plataforma>/manifest.json` del repositorio, compara la
//! versión con `CARGO_PKG_VERSION`, descarga el paquete, comprueba su SHA-256 y
//! lo instala sobre la versión actual sin compilar nada en el equipo destino.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const REPO_URL: &str = "https://github.com/leonardoburgosd/VisualCodeSharp.git";
pub const UPDATES_RAW_BASE: &str =
    "https://raw.githubusercontent.com/leonardoburgosd/VisualCodeSharp/main/updates";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateState {
    #[serde(default)]
    pub installed_commit: Option<String>,
    #[serde(default)]
    pub checked_at: Option<i64>,
    #[serde(default)]
    pub skipped_sha: Option<String>,
    #[serde(default)]
    pub installed_version: Option<String>,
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

/// Manifiesto de la plataforma actual en `updates/<plataforma>/manifest.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateManifest {
    pub version: String,
    pub commit: String,
    pub package: String,
    pub sha256: String,
    pub size: Option<u64>,
}

pub fn installed_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Plataforma de actualización soportada: `windows-x86_64` o `linux-x86_64`.
/// Devuelve `None` en sistemas sin paquete (por ejemplo macOS).
pub fn platform_key() -> Option<&'static str> {
    if cfg!(windows) {
        Some("windows-x86_64")
    } else if cfg!(target_os = "linux") && cfg!(target_arch = "x86_64") {
        Some("linux-x86_64")
    } else {
        None
    }
}

/// Base de las actualizaciones. Se puede sobrescribir con
/// `VCS_UPDATES_BASE_URL` para pruebas o espejos; por defecto apunta a
/// `updates/` de la rama `main` del repositorio.
pub fn updates_base() -> String {
    std::env::var("VCS_UPDATES_BASE_URL")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| UPDATES_RAW_BASE.to_string())
}

pub fn manifest_url(platform: &str) -> String {
    format!("{}/{platform}/manifest.json", updates_base())
}

pub fn package_url(platform: &str, package: &str) -> String {
    format!("{}/{platform}/{package}", updates_base())
}

/// Valida un SHA-256 hexadecimal de 64 caracteres.
pub fn valid_sha256(text: &str) -> Option<&str> {
    let text = text.trim();
    let len = text.len();
    if len == 64 && text.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(text)
    } else {
        None
    }
}

fn valid_package_name(text: &str) -> bool {
    !text.is_empty()
        && !text.contains('/')
        && !text.contains('\\')
        && !text.contains("..")
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

/// Interpreta y valida el manifiesto JSON de una plataforma.
pub fn parse_manifest(text: &str) -> Option<UpdateManifest> {
    let value: Value = serde_json::from_str(text).ok()?;
    let version = value.get("version")?.as_str()?.trim().to_string();
    parse_version(&version)?;
    let package = value.get("package")?.as_str()?.trim().to_string();
    if !valid_package_name(&package) {
        return None;
    }
    let sha256 = value
        .get("sha256")
        .and_then(Value::as_str)
        .and_then(valid_sha256)?
        .to_string();
    let commit = value
        .get("commit")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let size = value.get("size").and_then(Value::as_u64);
    Some(UpdateManifest {
        version,
        commit,
        package,
        sha256,
        size,
    })
}

/// Interpreta `mayor.menor.parche`.
pub fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let text = text.trim().trim_start_matches('v');
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let mut nums = [0u64; 3];
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() || !part.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        nums[index] = part.parse().ok()?;
    }
    Some((nums[0], nums[1], nums[2]))
}

/// `true` si la versión remota es mayor que la instalada.
pub fn version_is_newer(installed: &str, remote: &str) -> bool {
    match (parse_version(installed), parse_version(remote)) {
        (Some(installed), Some(remote)) => remote > installed,
        _ => false,
    }
}

/// Comprueba que el archivo descargado tiene el tamaño y el SHA-256 esperados.
pub fn verify_package(path: &Path, sha256: &str, size: Option<u64>) -> Result<(), String> {
    let expected = valid_sha256(sha256)
        .ok_or_else(|| "El hash SHA-256 del manifiesto no es válido.".to_string())?;
    if let Some(expected_size) = size {
        let actual_size = std::fs::metadata(path)
            .map_err(|err| format!("No se pudo leer el paquete descargado: {err}"))?
            .len();
        if actual_size != expected_size {
            return Err(format!(
                "El tamaño del paquete no coincide (se esperaban {expected_size} bytes y llegaron {actual_size})."
            ));
        }
    }
    let actual = sha256_file(path)?;
    if !actual.eq_ignore_ascii_case(expected) {
        return Err(format!(
            "La verificación de integridad falló: el SHA-256 del paquete no coincide (se esperaba {expected})."
        ));
    }
    Ok(())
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

pub fn updates_root() -> PathBuf {
    local_app_data_dir().join("updates")
}

pub fn update_version_dir(version: &str) -> PathBuf {
    updates_root().join(version)
}

/// Ruta local donde se descarga el paquete de una versión.
pub fn package_path(version: &str, package: &str) -> PathBuf {
    update_version_dir(version).join(package)
}

/// Bytes del paquete que ya están escritos en disco (0 si aún no existe).
pub fn downloaded_bytes(version: &str, package: &str) -> u64 {
    std::fs::metadata(package_path(version, package))
        .map(|meta| meta.len())
        .unwrap_or(0)
}

/// Progreso de descarga en `[0, 1]` a partir de los bytes escritos y el total.
///
/// Devuelve `None` si no se conoce el tamaño total o no es válido, para que la
/// interfaz use un avance indeterminado en lugar de un porcentaje falso.
pub fn download_progress(downloaded: u64, total: Option<u64>) -> Option<f32> {
    let total = total?;
    if total == 0 {
        return None;
    }
    Some((downloaded.min(total) as f32 / total as f32).clamp(0.0, 1.0))
}

/// Formatea un tamaño en bytes con unidades legibles y coma decimal en español.
pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let value = bytes as f64;
    if value >= GB {
        format!("{:.2} GB", value / GB).replace('.', ",")
    } else if value >= MB {
        format!("{:.1} MB", value / MB).replace('.', ",")
    } else if value >= KB {
        format!("{:.1} KB", value / KB).replace('.', ",")
    } else {
        format!("{bytes} B")
    }
}

pub fn backup_dir(timestamp: i64) -> PathBuf {
    local_app_data_dir()
        .join("backup")
        .join(timestamp.to_string())
}

fn copy_dir_files(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to)
        .map_err(|err| format!("No se pudo crear {}: {err}", to.display()))?;
    for entry in std::fs::read_dir(from)
        .map_err(|err| format!("No se pudo leer {}: {err}", from.display()))?
    {
        let entry = entry.map_err(|err| err.to_string())?;
        let path = entry.path();
        if path.is_file() {
            let name = entry.file_name();
            replace_file(&path, &to.join(name))
                .map_err(|err| format!("No se pudo copiar {}: {err}", path.display()))?;
        }
    }
    Ok(())
}

/// Reemplaza `target` con el contenido de `source` sin abrir el archivo destino
/// para escritura (en Unix, `ETXTBSY` si el ejecutable o una biblioteca está en
/// uso por el proceso actual).
///
/// En Unix se copia primero a un archivo temporal en la misma carpeta y se
/// renombra sobre el destino: `rename` sustituye la entrada del directorio y el
/// proceso en marcha sigue usando el inodo antiguo hasta que se cierre. En
/// Windows se mantiene la copia directa (un archivo en uso no se puede
/// reemplazar por renombrado).
fn replace_file(source: &Path, target: &Path) -> std::io::Result<()> {
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        let parent = target
            .parent()
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "ruta sin carpeta"))?;
        let name = target
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "archivo".to_string());
        let tmp = parent.join(format!(".{name}.new-{}", std::process::id()));
        let _ = std::fs::remove_file(&tmp);
        std::fs::copy(source, &tmp)?;
        let mode = std::fs::metadata(source)
            .map(|meta| meta.permissions().mode())
            .unwrap_or(0o755);
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode));
        if let Err(err) = std::fs::rename(&tmp, target) {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        std::fs::copy(source, target).map(|_| ())
    }
}

/// Instala el ejecutable y el `sidecar/` de un paquete ya extraído sobre la
/// instalación actual. Guarda una copia de seguridad y la restaura si falla.
pub fn install_package(package_dir: &Path) -> Result<(), String> {
    let exe = std::env::current_exe()
        .map_err(|err| format!("No se pudo localizar el ejecutable: {err}"))?;
    let install_dir = exe
        .parent()
        .ok_or_else(|| "No se pudo obtener la carpeta de instalación".to_string())?
        .to_path_buf();
    let new_exe = package_dir.join(crate::platform::exe_name());
    if !new_exe.is_file() {
        return Err(format!(
            "No se encontró el ejecutable en el paquete: {}",
            new_exe.display()
        ));
    }
    let new_sidecar = package_dir.join("sidecar");
    if !new_sidecar.is_dir() {
        return Err(format!(
            "No se encontró la carpeta sidecar en el paquete: {}",
            new_sidecar.display()
        ));
    }

    let backup = backup_dir(now_unix());
    std::fs::create_dir_all(&backup)
        .map_err(|err| format!("No se pudo crear la copia de seguridad: {err}"))?;
    let backup_exe = backup.join(crate::platform::exe_name());
    std::fs::copy(&exe, &backup_exe)
        .map_err(|err| format!("No se pudo guardar la copia de seguridad: {err}"))?;
    let current_sidecar =
        vcs_csharp::locate_sidecar().and_then(|path| path.parent().map(Path::to_path_buf));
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
        // En Linux/Unix el ejecutable en marcha no se puede abrir para
        // escritura (ETXTBSY): se copia a un temporal y se renombra sobre él.
        // El proceso actual sigue usando el inodo antiguo hasta que se cierre.
        if let Err(err) = replace_file(&new_exe, &exe) {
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
                let _ =
                    restore_backup(&backup_exe, &exe, &backup.join("sidecar"), &sidecar_target);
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

// ----------------------------------------------------------------------- SHA-256

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
    0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
    0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
    0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
    0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
    0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
    0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buffered: usize,
    length_bits: u64,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
                0x1f83d9ab, 0x5be0cd19,
            ],
            buffer: [0; 64],
            buffered: 0,
            length_bits: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.length_bits = self.length_bits.wrapping_add((data.len() as u64) * 8);
        if self.buffered > 0 {
            let need = 64 - self.buffered;
            let take = need.min(data.len());
            self.buffer[self.buffered..self.buffered + take].copy_from_slice(&data[..take]);
            self.buffered += take;
            data = &data[take..];
            if self.buffered == 64 {
                let block = self.buffer;
                self.compress(&block);
                self.buffered = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            self.compress(&block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buffer[..data.len()].copy_from_slice(data);
            self.buffered = data.len();
        }
    }

    fn compress(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for (index, chunk) in block.chunks_exact(4).enumerate() {
            w[index] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        }
        for index in 16..64 {
            let s0 = w[index - 15].rotate_right(7)
                ^ w[index - 15].rotate_right(18)
                ^ (w[index - 15] >> 3);
            let s1 = w[index - 2].rotate_right(17)
                ^ w[index - 2].rotate_right(19)
                ^ (w[index - 2] >> 10);
            w[index] = w[index - 16]
                .wrapping_add(s0)
                .wrapping_add(w[index - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
        for index in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[index])
                .wrapping_add(w[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        self.state[0] = self.state[0].wrapping_add(a);
        self.state[1] = self.state[1].wrapping_add(b);
        self.state[2] = self.state[2].wrapping_add(c);
        self.state[3] = self.state[3].wrapping_add(d);
        self.state[4] = self.state[4].wrapping_add(e);
        self.state[5] = self.state[5].wrapping_add(f);
        self.state[6] = self.state[6].wrapping_add(g);
        self.state[7] = self.state[7].wrapping_add(h);
    }

    fn finish(mut self) -> [u8; 32] {
        let bits = self.length_bits;
        self.update(&[0x80]);
        // update() cuenta los bits del relleno; se corrige la longitud final.
        self.length_bits = bits;
        while self.buffered != 56 {
            self.update(&[0]);
            self.length_bits = bits;
        }
        self.update(&bits.to_be_bytes());
        let mut out = [0u8; 32];
        for (index, word) in self.state.iter().enumerate() {
            out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

/// SHA-256 de un bloque de bytes en hexadecimal minúscula.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finish();
    let mut text = String::with_capacity(64);
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    text
}

/// SHA-256 de un archivo leído por bloques.
pub fn sha256_file(path: &Path) -> Result<String, String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path)
        .map_err(|err| format!("No se pudo abrir {}: {err}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|err| format!("No se pudo leer {}: {err}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finish();
    let mut text = String::with_capacity(64);
    for byte in digest {
        text.push_str(&format!("{byte:02x}"));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn sha256_file_matches_hex() {
        let dir = std::env::temp_dir().join(format!("vcs-sha-test-{}", now_unix()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("datos.bin");
        std::fs::write(&file, b"hola mundo").expect("write");
        assert_eq!(sha256_file(&file).expect("hash"), sha256_hex(b"hola mundo"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validates_manifest() {
        let json = r#"{
            "version": "0.2.0",
            "commit": "bc05b23334a5d7c231b7edaf1b9c1b75c0b66ede",
            "package": "visualcodesharp-0.2.0-windows-x86_64.zip",
            "sha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "size": 123
        }"#;
        let manifest = parse_manifest(json).expect("manifest");
        assert_eq!(manifest.version, "0.2.0");
        assert_eq!(manifest.package, "visualcodesharp-0.2.0-windows-x86_64.zip");
        assert_eq!(manifest.size, Some(123));
        assert!(parse_manifest("{").is_none());
        assert!(parse_manifest(r#"{"version":"1","package":"a.zip","sha256":"00"}"#).is_none());
        let bad_path = json.replace(
            "visualcodesharp-0.2.0-windows-x86_64.zip",
            "../visualcodesharp.zip",
        );
        assert!(parse_manifest(&bad_path).is_none());
        let bad_hash = json.replace(
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            "xyz",
        );
        assert!(parse_manifest(&bad_hash).is_none());
    }

    #[test]
    fn compares_versions() {
        assert_eq!(parse_version("0.2.0"), Some((0, 2, 0)));
        assert_eq!(parse_version("v1.10.3"), Some((1, 10, 3)));
        assert_eq!(parse_version("1.2"), None);
        assert!(version_is_newer("0.1.0", "0.2.0"));
        assert!(version_is_newer("0.1.0", "0.1.1"));
        assert!(version_is_newer("0.9.0", "0.10.0"));
        assert!(!version_is_newer("0.2.0", "0.2.0"));
        assert!(!version_is_newer("0.2.1", "0.2.0"));
        assert!(!version_is_newer("0.2.0", "no-valida"));
        assert!(!version_is_newer("no-valida", "0.2.0"));
    }

    #[test]
    fn verifies_integrity_size_and_hash() {
        let dir = std::env::temp_dir().join(format!("vcs-integrity-test-{}", now_unix()));
        let _ = std::fs::create_dir_all(&dir);
        let file = dir.join("paquete.zip");
        std::fs::write(&file, b"abc").expect("write");
        let hash = sha256_hex(b"abc");
        assert!(verify_package(&file, &hash, Some(3)).is_ok());
        assert!(verify_package(&file, &hash, None).is_ok());
        assert!(verify_package(&file, &hash, Some(4)).is_err());
        assert!(verify_package(&file, &"0".repeat(64), Some(3)).is_err());
        assert!(verify_package(&file, "no-valido", None).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn platform_and_urls() {
        let platform = platform_key().expect("plataforma soportada en los sistemas de prueba");
        assert!(platform == "windows-x86_64" || platform == "linux-x86_64");
        assert_eq!(
            manifest_url("linux-x86_64"),
            "https://raw.githubusercontent.com/leonardoburgosd/VisualCodeSharp/main/updates/linux-x86_64/manifest.json"
        );
        assert!(package_url("windows-x86_64", "paquete.zip").ends_with("/updates/windows-x86_64/paquete.zip"));
    }

    #[test]
    fn formats_sizes_with_spanish_decimal_comma() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1,0 KB");
        assert_eq!(format_size(1536), "1,5 KB");
        assert_eq!(format_size(15 * 1024 * 1024 + 300 * 1024), "15,3 MB");
        assert_eq!(format_size(2 * 1024 * 1024 * 1024), "2,00 GB");
    }

    #[test]
    fn computes_download_progress_from_bytes() {
        assert_eq!(download_progress(0, Some(100)), Some(0.0));
        assert_eq!(download_progress(50, Some(100)), Some(0.5));
        assert_eq!(download_progress(150, Some(100)), Some(1.0));
        assert_eq!(download_progress(10, None), None);
        assert_eq!(download_progress(10, Some(0)), None);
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
            installed_version: Some("0.2.0".into()),
        };
        state.save_to(&file).expect("save");
        assert_eq!(UpdateState::load_from(&file), state);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn replace_file_overwrites_target_and_keeps_permissions() {
        let dir = std::env::temp_dir().join(format!("vcs-replace-test-{}", now_unix()));
        let _ = std::fs::create_dir_all(&dir);
        let source = dir.join("nuevo");
        let target = dir.join("actual");
        std::fs::write(&source, b"version nueva").expect("write source");
        std::fs::write(&target, b"version vieja").expect("write target");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o755))
                .expect("permisos source");
        }
        replace_file(&source, &target).expect("replace");
        assert_eq!(std::fs::read(&target).expect("read"), b"version nueva");
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&target)
                .expect("metadata")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o755);
        }
        assert!(!dir.join("nuevo").exists() || true);
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .expect("read_dir")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .filter(|name| name.contains(".new-"))
            .collect();
        assert!(leftovers.is_empty(), "temporales sin limpiar: {leftovers:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(not(windows))]
    #[test]
    fn replace_file_can_swap_running_executable() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("vcs-etxtbsy-test-{}", now_unix()));
        let _ = std::fs::create_dir_all(&dir);
        let script = dir.join("app");
        std::fs::write(&script, "#!/bin/sh\nsleep 2\n").expect("write script");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
            .expect("permisos");
        // Un proceso hijo mantiene el ejecutable abierto mientras se reemplaza.
        let mut child = std::process::Command::new(&script)
            .spawn()
            .expect("spawn");
        std::thread::sleep(std::time::Duration::from_millis(200));
        let source = dir.join("nuevo");
        std::fs::write(&source, "#!/bin/sh\necho nueva\n").expect("write source");
        std::fs::set_permissions(&source, std::fs::Permissions::from_mode(0o755))
            .expect("permisos source");
        replace_file(&source, &script).expect("reemplazo con ejecutable en uso");
        let content = std::fs::read_to_string(&script).expect("leer");
        assert!(content.contains("echo nueva"));
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
