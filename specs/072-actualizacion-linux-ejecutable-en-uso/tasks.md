# Tareas 072 — Actualización en Linux con el ejecutable en uso

- [x] **T001** Añadir `replace_file` (temporal + renombrado) en `crates/app/src/updater.rs`.
- [x] **T002** Usar `replace_file` en `copy_dir_files` y en la rama Unix de `install_package`.
- [x] **T003** Añadir pruebas unitarias de `replace_file` (contenido, permisos, sin temporales y reemplazo con ejecutable en uso).
- [x] **T003b** Ajustar `chat::tests::resolve_path_rejects_escape_and_absolute` para que pase también en Linux.
- [x] **T004** Subir la versión a `0.18.0`, actualizar `README.md`, `updates/README.md` y `specs/README.md`.
- [x] **T005** Verificar con `cargo check` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar los artefactos `0.18.0` de Windows y Linux y actualizar los manifiestos.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` (Windows) | Correcto, sin errores |
| `cargo test -p visualcodesharp` (Linux, Docker) | 51 pruebas correctas, incluida `replace_file_can_swap_running_executable` |
| `VisualCodeSharp-0.17.0-linux-x86_64.run --prefix <temp>` (Linux, Docker) | Correcto: instala binario, sidecar, `.desktop` (con `Exec` y `StartupWMClass`) e icono |

## Artefactos 0.18.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.18.0-x64.msi` | 13 148 160 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.18.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `2934a35e9c9a04788595ad8b53328e42c7d4f46ecc87c4f56b9dbb87f713f376`) | 15 359 379 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.18.0-linux-x86_64.run` | 18 950 941 bytes |
| Linux | `installers/linux/visualcodesharp-0.18.0-linux-x86_64.tar.gz` | 18 949 473 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.18.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `42bb5d4d983fd27a4573e1bac5cea44be4c153005a96e8c72ef82d1d9bbc473a`) | 18 948 634 bytes |

Los manifiestos de 0.18.0 llevan el commit `00be85bd5a3370c5f2d23b2c34d47c82c7d0c01c` (el `HEAD` anterior a este cambio).
