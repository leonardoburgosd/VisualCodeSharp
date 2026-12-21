# Tareas 068 — Icono oscuro del estado vacío del editor

- **Especificación:** `specs/068-icono-oscuro-estado-vacio/spec.md`
- **Plan:** `specs/068-icono-oscuro-estado-vacio/plan.md`

- [x] **T001** Generar `crates/app/assets/empty_logo.png` (256×256 RGBA) con el cuadro negro y las cintas grises.
- [x] **T002** Incrustar `EMPTY_LOGO_PNG` y dibujar `empty_logo` sin tinte en `show_empty_state`.
- [x] **T003** Subir la versión a `0.11.0` y actualizar `README.md` y `specs/README.md`.
- [x] **T004** Verificar `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- [x] **T005** Generar los artefactos `0.11.0` de Windows y Linux y anotarlos.

## Verificación

| Comprobación | Resultado |
|---|---|
| `empty_logo.png` | 256×256 RGBA (35 552 bytes); cuadro negro, cintas grises y esquinas transparentes |
| `cargo check --workspace --all-targets` | Correcto (solo avisos de `desktop.rs` en Windows) |
| `cargo test -p visualcodesharp` | Correcto: 45 pruebas |
| `VisualCodeSharp-0.11.0-linux-x86_64.run --prefix <temp>` | Correcto: instala binario, sidecar, `.desktop` e icono |

## Artefactos 0.11.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.11.0-x64.msi` | 13 144 064 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.11.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `76500b37e6a3085f9aaad23c62a95e7433558cca9ebd256f4f6acc73500f09a3`) | 15 349 873 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.11.0-linux-x86_64.run` | 18 938 656 bytes |
| Linux | `installers/linux/visualcodesharp-0.11.0-linux-x86_64.tar.gz` | 18 938 001 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.11.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `8af3cbe04f43919c457400d22c18ffd22da3e221bd545810a758f92377023c82`) | 9 226 322 bytes |

Los manifiestos llevan el commit `4161dd15df946c90374578f372961847af03fafe` (el `HEAD` anterior a este cambio).
