# Plan 027 — Iconos de C# minimalistas con Font Awesome

## Enfoque técnico

En `icons.rs`, ampliar `FaIcon` con `Code` (`\u{f121}`) y `FileCode`
(`\u{f1c9}`). En `paint`, sustituir el dibujo vectorial de `Icon::CsFile` por
`paint_fa(..., FaIcon::FileCode, theme::CSHARP_PURPLE)` y el de
`Icon::Project | Icon::CsprojFile` por
`paint_fa(..., FaIcon::DiagramProject, color)`. Se usa la fuente
`fa-solid-900.ttf` ya incrustada por la spec 016.
