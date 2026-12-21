# Tareas 063 — Instalador ejecutable de Linux e icono en el escritorio

- **Especificación:** `specs/063-instalador-linux-icono/spec.md`
- **Plan:** `specs/063-instalador-linux-icono/plan.md`

- [x] **T001** Crear `crates/app/src/desktop.rs` con lanzador, icono y pruebas.
- [x] **T002** Cambiar `app_id` a `visualcodesharp` y llamar a la integración al abrir en Linux.
- [x] **T003** Actualizar `installers/linux/install.sh` y `scripts/package-linux.sh` (lanzador y `.run`).
- [x] **T004** Subir la versión a `0.5.0` y actualizar `README.md` y `specs/README.md`.
- [x] **T005** Verificar `cargo test --workspace` y el `.run` con `--prefix` temporal.
- [x] **T006** Generar y anotar los artefactos `0.5.0` y marcar la spec como `Verificada`.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo test --workspace` | Correcto: 44 pruebas de app (4 de `desktop`), 20 de core y 7 de csharp |
| `VisualCodeSharp-0.5.0-linux-x86_64.run --prefix <temp>` | Correcto: instala bin, sidecar, `.desktop` con `StartupWMClass=visualcodesharp` e icono |
| Build Windows y Linux release | Correcto: código 0 en `publish-update.ps1`, `package-windows.ps1` y compilación Linux en contenedor |
| Artefactos 0.5.0 | Correcto: MSI, `.run`, tar.gz de Linux, ZIP y tar.gz de actualización con manifiestos 0.5.0 |

## Artefactos 0.5.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.5.0-x64.msi` | 13 086 720 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.5.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `76e155c3edb3adda0e9ea01aeed54185b1ce8aac68dd5139645c69c74f8f60c4`) | 15 286 311 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.5.0-linux-x86_64.run` | 18 918 753 bytes |
| Linux | `installers/linux/visualcodesharp-0.5.0-linux-x86_64.tar.gz` | 18 921 490 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.5.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `f2a5936b459b24280c1ffd88b06f7b1444bf61b8fc7388059445441026281f7d`) | 19 741 291 bytes |

Los manifiestos llevan el commit `d64f493e20797a5248567e131b96bc4ed261d516` (el `HEAD` anterior a este cambio).
