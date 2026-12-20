//! Incrusta el icono de la aplicación en el ejecutable de Windows para que el
//! Administrador de tareas, el Explorador y la barra de tareas lo muestren.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=assets/icon.rc");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let rc = manifest_dir.join("assets").join("icon.rc");
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "msvc" {
        let res = out_dir.join("icon.res");
        if compile_msvc(&rc, &res) {
            println!("cargo:rustc-link-arg={}", res.display());
        } else {
            println!("cargo:warning=No se encontró rc.exe; el ejecutable no tendrá el icono incrustado");
        }
    } else {
        let obj = out_dir.join("icon.o");
        if compile_gnu(&rc, &obj) {
            println!("cargo:rustc-link-arg={}", obj.display());
        } else {
            println!("cargo:warning=No se encontró windres; el ejecutable no tendrá el icono incrustado");
        }
    }
}

fn compile_gnu(rc: &std::path::Path, obj: &std::path::Path) -> bool {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    for dir in ["C:\\msys64\\mingw64\\bin", "C:\\msys64\\ucrt64\\bin"] {
        candidates.push(std::path::PathBuf::from(dir).join("windres.exe"));
    }
    candidates.push(std::path::PathBuf::from("windres.exe"));
    candidates.push(std::path::PathBuf::from("windres"));
    for tool in candidates {
        let status = std::process::Command::new(&tool)
            .arg("-O")
            .arg("coff")
            .arg("-i")
            .arg(rc)
            .arg("-o")
            .arg(obj)
            .status();
        if let Ok(status) = status {
            if status.success() {
                return true;
            }
            eprintln!("windres falló con {tool:?}: {status}");
        }
    }
    false
}

fn compile_msvc(rc: &std::path::Path, res: &std::path::Path) -> bool {
    let status = std::process::Command::new("rc.exe")
        .arg("/nologo")
        .arg("/fo")
        .arg(res)
        .arg(rc)
        .status();
    matches!(status, Ok(s) if s.success())
}
