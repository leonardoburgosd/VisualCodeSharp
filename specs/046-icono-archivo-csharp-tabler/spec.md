# Especificación 046 — Icono de archivo C# de Tabler en verde

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`, `crates/app/src/theme.rs`

## Contexto y requisitos

El usuario pidió que los archivos C# usen el icono
`https://yesicon.app/es/tabler/brand-c-sharp` (Tabler Icons) y el color
`#00bd16`.

- **FR-001:** El icono `Icon::CsFile` (archivos `.cs`) se dibuja como vector con
  el trazado del icono `brand-c-sharp` de Tabler Icons (viewBox 24×24, trazo
  redondeado de 2 px), sin depender de una fuente externa.
- **FR-002:** El color de `Icon::CsFile` es `#00bd16`
  (`theme::CSHARP_GREEN`), tanto en `paint` como en `Icon::tint` (árbol del
  Explorador, pestañas, búsqueda y demás usos).
- **FR-003:** En Linux/Unix el icono también usa el trazado vectorial (se
  añade `CsFile` a la lista de iconos vectoriales para que no lo sustituya el
  respaldo de la fuente).
- **FR-004:** Los proyectos (`Icon::Project` y `Icon::CsprojFile`) mantienen su
  icono y color actuales.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
