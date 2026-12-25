# Tareas 072 — Actualización en Linux con el ejecutable en uso

- [x] **T001** Añadir `replace_file` (temporal + renombrado) en `crates/app/src/updater.rs`.
- [x] **T002** Usar `replace_file` en `copy_dir_files` y en la rama Unix de `install_package`.
- [x] **T003** Añadir pruebas unitarias de `replace_file` (contenido, permisos, sin temporales y reemplazo con ejecutable en uso).
- [x] **T003b** Ajustar `chat::tests::resolve_path_rejects_escape_and_absolute` para que pase también en Linux.
- [x] **T004** Subir la versión a `0.18.0`, actualizar `README.md`, `updates/README.md` y `specs/README.md`.
- [x] **T005** Verificar con `cargo check` y `cargo test -p visualcodesharp`.
- [ ] **T006** Generar los artefactos `0.18.0` de Windows y Linux y actualizar los manifiestos.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` (Windows) | Correcto, sin errores |
| `cargo test -p visualcodesharp` (Windows) | 49 pruebas correctas |
| `cargo test -p visualcodesharp` (Linux, Docker) | 50 pruebas correctas, incluida `replace_file_can_swap_running_executable` |
| `VisualCodeSharp-0.17.0-linux-x86_64.run --prefix <temp>` (Linux, Docker) | Correcto: instala binario, sidecar, `.desktop` (con `Exec` y `StartupWMClass`) e icono |

## Artefactos 0.18.0

Pendiente de generación.
