# Plan 068 — Icono oscuro del estado vacío del editor

- **Especificación:** `specs/068-icono-oscuro-estado-vacio/spec.md`

## 1. Enfoque técnico

1. Generar `crates/app/assets/empty_logo.png` (256×256 RGBA) con `System.Drawing`
   a partir de la imagen oscura aportada: recorte `(181,181)` de 662×663 px,
   escalado con `HighQualityBicubic` y fondo transparente para conservar las
   esquinas redondeadas.
2. En `crates/app/src/main.rs`, añadir `EMPTY_LOGO_PNG` con
   `include_bytes!("../assets/empty_logo.png")`.
3. En `crates/app/src/app.rs`:
   - Añadir el campo `empty_logo: Option<egui::TextureHandle>` a `App` y cargarlo
     con `load_texture("vcs_empty_logo", crate::EMPTY_LOGO_PNG)`.
   - En `show_empty_state`, dibujar `empty_logo` con tinte blanco de alfa 128
     (`Color32::from_white_alpha(128)`, 50 % de opacidad) en lugar de
     `app_icon` con tinte `#151515`, para atenuar el logo un 50 %.
4. Subir la versión a `0.14.0`, actualizar `README.md`, `specs/README.md` y
   generar los artefactos de Windows y Linux.

No se añaden dependencias.

## 2. Archivos afectados

| Archivo | Cambio |
|---|---|
| `crates/app/assets/empty_logo.png` | Variante oscura 256×256 RGBA |
| `crates/app/src/main.rs` | Constante `EMPTY_LOGO_PNG` |
| `crates/app/src/app.rs` | Textura `empty_logo` y estado vacío con tinte blanco alfa 128 |
| `Cargo.toml`, `Cargo.lock` | Versión `0.14.0` |
| `README.md`, `specs/README.md` | Documentación e índice |

## 3. Verificación

- Inspeccionar `empty_logo.png` (tamaño, canal alfa y colores).
- `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- Generar artefactos `0.14.0` de Windows y Linux y anotarlos en `tasks.md`.
