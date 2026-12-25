# Tareas 071 — Actualización en Linux con el ejecutable en uso

- [x] **T001** Añadir `replace_file` (temporal + renombrado) en `crates/app/src/updater.rs`.
- [x] **T002** Usar `replace_file` en `copy_dir_files` y en la rama Unix de `install_package`.
- [x] **T003** Añadir pruebas unitarias de `replace_file` (contenido, permisos, sin temporales y reemplazo con ejecutable en uso).
- [x] **T003b** Ajustar `chat::tests::resolve_path_rejects_escape_and_absolute` para que pase también en Linux.
- [x] **T004** Subir la versión a `0.17.0`, actualizar `README.md`, `updates/README.md` y `specs/README.md`.
- [x] **T005** Verificar con `cargo check` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar los artefactos `0.17.0` de Windows y Linux y actualizar los manifiestos.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` (Windows) | Correcto, sin errores |
| `cargo test -p visualcodesharp` (Windows) | 49 pruebas correctas |
| `cargo test -p visualcodesharp` (Linux, Docker) | 50 pruebas correctas, incluida `replace_file_can_swap_running_executable` |
| `VisualCodeSharp-0.17.0-linux-x86_64.run --prefix <temp>` (Linux, Docker) | Correcto: instala binario, sidecar, `.desktop` (con `Exec` y `StartupWMClass`) e icono |

## Artefactos 0.17.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.17.0-x64.msi` | 13 148 160 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.17.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `e0fcc43ba87455c69fcf5d5893293e84bdb7d9afb95fba5aaff798c4a89c0246`) | 15 356 733 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.17.0-linux-x86_64.run` | 18 951 702 bytes |
| Linux | `installers/linux/visualcodesharp-0.17.0-linux-x86_64.tar.gz` | 18 950 347 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.17.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `44ad93e1f4f9a4652a6f4f6d80d5990e902f4d00f8228908d39ce995d48d1d37`) | 18 943 840 bytes |

Los manifiestos de 0.17.0 llevan el commit `137b04fdba7a344097659de0787e46317845e2e5` (el `HEAD` anterior a este cambio).
