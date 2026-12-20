# Especificación 043 — Ocultar aviso sin vulnerabilidades NuGet

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/explorer.rs`

## Contexto y requisitos

El Explorador de soluciones mostraba «Sin vulnerabilidades conocidas» con un
escudo verde cuando la auditoría NuGet no encontraba problemas (y «Analizando
paquetes NuGet…» mientras tanto). El usuario pidió no mostrar texto si no hay
vulnerabilidades, solo cuando exista alguna.

- **FR-001:** Si no hay paquetes con vulnerabilidades, el Explorador no muestra
  ningún texto, icono ni banner de estado NuGet.
- **FR-002:** El banner de advertencia con el número de paquetes vulnerables y
  el enlace para ver detalles se mantiene igual cuando sí hay vulnerabilidades.
- **FR-003:** El resto del Explorador no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
