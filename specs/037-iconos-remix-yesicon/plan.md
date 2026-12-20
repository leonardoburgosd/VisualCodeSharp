# Plan 037 — Iconos de Remix Icon desde yesicon.app

## Enfoque técnico

Descargar `remixicon.ttf` (Remix Icon 4.5.0) y su licencia Apache 2.0 a
`crates/app/assets/fonts/`, eliminar los archivos de Font Awesome y sustituir
en `theme.rs` el registro de `FONT_ICONS` por la fuente de Remix Icon. Cambiar
todos los glifos de `Icon::glyph` y `FaIcon::glyph` por los codepoints de
Remix Icon obtenidos del CSS oficial de la colección (lista de nombres →
codepoint), y hacer que `paint_fa` use la familia `FONT_ICONS`.
