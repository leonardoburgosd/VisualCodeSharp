# Especificación 027 — Iconos de C# minimalistas con Font Awesome

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/icons.rs`

## Contexto y requisitos

Los iconos de los archivos C# (y de proyecto C#) son páginas blancas dibujadas a
mano con una placa «C#» morada, con mucho detalle. El usuario pidió cambiarlos
por iconos de Font Awesome o, si no existen, por un pack gratuito minimalista
como el de Visual Studio Code por defecto.

Font Awesome Free no incluye el logotipo de C# en sus iconos gratuitos. Se usan
glifos sólidos monocromos ya disponibles en la fuente incrustada
`fa-solid-900.ttf`, sin añadir dependencias ni recursos nuevos.

- **FR-001:** El icono de archivo C# (`Icon::CsFile`) usa el glifo `file-code`
  (`FaIcon::FileCode`, `\u{f1c9}`) en morado C# (`CSHARP_PURPLE`), sin página
  blanca ni placa de texto.
- **FR-002:** Los iconos de proyecto y `.csproj` (`Icon::Project`,
  `Icon::CsprojFile`) usan `diagram-project` (`FaIcon::DiagramProject`,
  `\u{f542}`) en morado C#.
- **FR-003:** Se añaden `FaIcon::Code` (`code`, `\u{f121}`) y
  `FaIcon::FileCode` al enum `FaIcon`, con sus glifos de Font Awesome Free
  Solid 6.7.2.
- **FR-004:** El resto de iconos de archivo (Razor, XAML, JSON, XML, etc.) no
  cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
