# Tareas 070 — Lentes alineadas con su declaración y panel de referencias desplegado

- [x] **T001** Contar la sangría de la línea de declaración (`indent_columns`) y dibujar la lente en esa columna.
- [x] **T002** Abrir el panel de referencias con todos los grupos desplegados (`collapsed` vacío en `app.rs`).
- [x] **T003** Añadir la prueba unitaria de `indent_columns`.
- [x] **T004** Subir la versión a `0.16.0`, actualizar `README.md` y `specs/README.md`.
- [x] **T005** Verificar con `cargo check`, `cargo test` y el instalador Linux.
- [x] **T006** Generar los artefactos `0.16.0` de Windows y Linux y actualizar los manifiestos.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, sin errores |
| `cargo test -p visualcodesharp` | 48 pruebas correctas |
| `VisualCodeSharp-0.16.0-linux-x86_64.run --prefix <temp>` | Correcto: instala binario, sidecar, `.desktop` e icono |

## Artefactos 0.16.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.16.0-x64.msi` | 13 156 352 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.16.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `7164cf83db66ca1646ba72a1c63954af9d4c416d237e46f56f714d93a58f8675`) | 15 357 042 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.16.0-linux-x86_64.run` | 18 948 678 bytes |
| Linux | `installers/linux/visualcodesharp-0.16.0-linux-x86_64.tar.gz` | 18 949 123 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.16.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `754e583ca9020143160b18f3b6a7e9856da7cb8a5bcbfe727b2839e9a0f754d2`) | 18 943 734 bytes |

Los manifiestos de 0.16.0 llevan el commit `dff36ecbb17abb055512d6c192f74ff1f48b56e6` (el `HEAD` anterior a este cambio).
