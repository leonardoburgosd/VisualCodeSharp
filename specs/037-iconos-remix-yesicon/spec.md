# Especificación 037 — Iconos de Remix Icon desde yesicon.app

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`, `crates/app/src/theme.rs`, `crates/app/assets/fonts/`

## Contexto y requisitos

Los iconos de la interfaz usaban Font Awesome Free Solid (y glifos de Segoe
Fluent Icons en Windows). El usuario pidió que los iconos no se tomen de Font
Awesome sino de https://yesicon.app.

Se elige la colección **Remix Icon** (disponible en https://yesicon.app/ri,
licencia Apache 2.0, estilo de línea minimalista). La fuente
`remixicon.ttf` y su licencia se incrustan en el binario; se retiran los
archivos de Font Awesome.

- **FR-001:** La familia de iconos `FONT_ICONS` (`remixicon`) se registra con
  `crates/app/assets/fonts/remixicon.ttf` incrustada, en todas las plataformas.
- **FR-002:** Todos los glifos de `Icon::glyph` y `FaIcon::glyph` usan
  codepoints de Remix Icon (por ejemplo `search-line` `\u{f0d1}`,
  `folder-line` `\u{ed6a}`, `file-code-line` `\u{ecd1}`,
  `code-s-slash-line` `\u{ebad}`).
- **FR-003:** El pintado `paint_fa` usa la familia `remixicon`; los iconos de
  acciones de inicio, C#/proyectos y el respaldo de la interfaz conservan sus
  nombres y tamaños.
- **FR-004:** Se eliminan `fa-solid-900.ttf` y `fa-LICENSE.txt` del proyecto y
  ninguna referencia a Font Awesome queda en el código.
- **FR-005:** Los iconos vectoriales propios (logotipo «VCS», solución, Git,
  banderas, archivos de texto/imagen/configuración, Razor/XAML/JSON/XML) se
  mantienen.
- **FR-006:** La documentación indica que los iconos provienen de Remix Icon en
  yesicon.app.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
