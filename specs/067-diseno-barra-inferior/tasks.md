# Tareas 067 — Nuevo diseño de la barra inferior

- **Especificación:** `specs/067-diseno-barra-inferior/spec.md`
- **Plan:** `specs/067-diseno-barra-inferior/plan.md`

- [x] **T001** Mostrar el icono de la app y «Listo» cuando no hay trabajos en segundo plano.
- [x] **T002** Dejar a la derecha solo las acciones de Git (rama o enlaces con iconos y flechas).
- [x] **T003** Añadir la fila de pestañas plegada y hacer que «Lista de errores» muestre u oculte el panel.
- [x] **T004** Subir la versión a `0.10.0` y actualizar `README.md` y `specs/README.md`.
- [x] **T005** Verificar `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar y anotar los artefactos `0.10.0` y comprobar el `.run`.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo avisos de `desktop.rs` en Windows) |
| `cargo test -p visualcodesharp` | Correcto: 45 pruebas |
| `VisualCodeSharp-0.10.0-linux-x86_64.run --prefix <temp>` | Correcto: instala binario, sidecar, `.desktop` e icono |

## Artefactos 0.10.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.10.0-x64.msi` | 13 115 392 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.10.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `1b5dd1da7b9b337c59c2353d7764c0307209ba431630d2f47b85782b1e6a087b`) | 15 315 027 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.10.0-linux-x86_64.run` | 18 904 545 bytes |
| Linux | `installers/linux/visualcodesharp-0.10.0-linux-x86_64.tar.gz` | 18 906 704 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.10.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `4bab17ecf22c82fb36fdca958da2daf35b8688094164b65f1317f67f3001d53d`) | 9 191 210 bytes |

Los manifiestos llevan el commit `b2802e8c663e9c106a34bd2d87f5546019c63a7e` (el `HEAD` anterior a este cambio).
