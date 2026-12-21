# Tareas 066 — Ctrl+clic para ir a la definición

- **Especificación:** `specs/066-ctrl-clic-definicion/spec.md`
- **Plan:** `specs/066-ctrl-clic-definicion/plan.md`

- [x] **T001** Añadir `word_at` y la prueba unitaria de límites de palabra.
- [x] **T002** Mostrar el puntero de mano con Ctrl sobre una palabra.
- [x] **T003** Pedir la definición al hacer Ctrl+clic y abrir la pestaña.
- [x] **T004** Subir la versión a `0.9.0` y actualizar `README.md` y `specs/README.md`.
- [x] **T005** Verificar `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar y anotar los artefactos `0.9.0` y comprobar el `.run`.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo avisos de `desktop.rs` en Windows) |
| `cargo test -p visualcodesharp` | Correcto: 45 pruebas (incluye `word_at_finds_identifier_bounds`) |
| `VisualCodeSharp-0.9.0-linux-x86_64.run --prefix <temp>` | Correcto: instala binario, sidecar, `.desktop` e icono |

## Artefactos 0.9.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.9.0-x64.msi` | 13 107 200 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.9.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `1378022899790dbaffee03814f831f6dad71332cb91dd3e9e52498a69544bf57`) | 15 314 575 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.9.0-linux-x86_64.run` | 18 903 230 bytes |
| Linux | `installers/linux/visualcodesharp-0.9.0-linux-x86_64.tar.gz` | 18 907 487 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.9.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `61b7939a31e05272f0ed888cb9f95fc4ce94f6dfeba7a65d3ba660fc9d177d8c`) | 9 190 410 bytes |

Los manifiestos llevan el commit `b2802e8c663e9c106a34bd2d87f5546019c63a7e` (el `HEAD` anterior a este cambio).
