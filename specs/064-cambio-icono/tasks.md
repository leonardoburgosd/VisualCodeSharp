# Tareas 064 — Nuevo icono de la aplicación en todas sus variantes

- **Especificación:** `specs/064-cambio-icono/spec.md`
- **Plan:** `specs/064-cambio-icono/plan.md`

- [x] **T001** Recortar la imagen aportada al cuadro blanco (181,181)–(842,843).
- [x] **T002** Generar `icon.png` (512×512), `crates/app/assets/icon.png` y `launch_logo.png` (256×256).
- [x] **T003** Generar `crates/app/assets/icon.ico` con 7 tamaños y copiarlo a `installers/windows/icon.ico`.
- [x] **T004** Subir la versión a `0.7.0` y actualizar comentarios, `README.md` y `specs/README.md`.
- [x] **T005** Verificar `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar y anotar los artefactos `0.7.0` y comprobar el `.run` con `--prefix` temporal.

## Verificación

| Comprobación | Resultado |
|---|---|
| Tamaños y transparencia de `icon.png` | 256×256 RGBA; esquinas transparentes; solo el cuadro blanco |
| `icon.ico` | 16, 24, 32, 48, 64, 128 y 256 px con marcos PNG; copia idéntica en `installers/windows/icon.ico` |
| Icono incrustado del `.exe` | `ExtractAssociatedIcon` devuelve el icono nuevo |
| `cargo check --workspace --all-targets` | Correcto (solo avisos de `desktop.rs` en Windows) |
| `cargo test -p visualcodesharp` | Correcto: 44 pruebas |
| `VisualCodeSharp-0.7.0-linux-x86_64.run --prefix <temp>` | Correcto: instala binario, sidecar, `.desktop` e icono nuevo idéntico a `crates/app/assets/icon.png` |

## Artefactos 0.7.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.7.0-x64.msi` | 13 115 392 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.7.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `bc4ed325cde7129f0e24ed12c39a7378dc3a849edfcd509df2f9c53f15c58e54`) | 15 313 304 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.7.0-linux-x86_64.run` | 18 910 206 bytes |
| Linux | `installers/linux/visualcodesharp-0.7.0-linux-x86_64.tar.gz` | 18 911 644 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.7.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `ca4be956cb068e64cd53461fce24977fa691bd7962d083d0c6d6ff7ff78b5d81`) | 9 193 139 bytes |

Los manifiestos llevan el commit `b2802e8c663e9c106a34bd2d87f5546019c63a7e` (el `HEAD` anterior a este cambio).
