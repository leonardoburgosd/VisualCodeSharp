# Plan técnico 072 — Actualización en Linux con el ejecutable en uso

- **Especificación:** `specs/072-actualizacion-linux-ejecutable-en-uso/spec.md`

## 1. Enfoque

1. **`crates/app/src/updater.rs`**
   - Nuevo auxiliar `replace_file(source, target)`:
     - En Unix: `std::fs::copy(source, tmp)` con `tmp` en la misma carpeta
       (`.<nombre>.new-<pid>`), copiar el modo de `source` con
       `PermissionsExt`, y `std::fs::rename(tmp, target)`. Si el renombrado
       falla, borrar `tmp` y devolver el error.
     - En Windows: `std::fs::copy(source, target)` como hasta ahora.
   - `copy_dir_files` llama a `replace_file` en lugar de `std::fs::copy`.
   - La rama `#[cfg(not(windows))]` de `install_package` llama a `replace_file`
     para el ejecutable y después fija `0755`.
   - Pruebas: `replace_file_overwrites_target_and_keeps_permissions` y, en Unix,
     `replace_file_can_swap_running_executable` (lanza el ejecutable en un
     proceso hijo y lo reemplaza mientras está en marcha).
2. **`crates/app/src/chat.rs`** — limitar la aserción de ruta `C:/Windows/win.ini`
   a `#[cfg(windows)]` (en Unix es una ruta relativa válida y el test fallaba).
3. Subir la versión a `0.18.0` y generar los artefactos de Windows y Linux.

## 2. Archivos afectados

| Archivo | Cambio |
|---|---|
| `crates/app/src/updater.rs` | `replace_file` y uso en `install_package`/`copy_dir_files`; pruebas |
| `Cargo.toml`, `Cargo.lock` | Versión `0.18.0` |
| `README.md`, `updates/README.md`, `specs/README.md` | Nota de la actualización en Linux |

## 3. Verificación

- `cargo check --workspace --all-targets`.
- `cargo test -p visualcodesharp` (incluye la prueba de reemplazo con el
  ejecutable en uso en Linux/Docker).
- Instalador Linux `VisualCodeSharp-0.18.0-linux-x86_64.run --prefix <temp>`.
