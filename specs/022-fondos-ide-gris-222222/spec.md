# Especificación 022 — Fondos del IDE derivados de #222222

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/theme.rs`, `crates/app/src/editor.rs`

## Contexto y requisitos

El usuario pidió cambiar los colores de fondo de la segunda pantalla (el IDE)
por tonos neutros derivados de `#222222` como color principal, manteniendo la
relación de más claro u oscuro que tienen los colores actuales.

- **FR-001:** `PANEL_BG` (fondo principal de paneles y `panel_fill`) pasa a
  `#222222`.
- **FR-002:** El resto de fondos, bordes y estados del IDE pasan a grises
  neutros con la misma luminancia relativa que tenían respecto de `PANEL_BG`:

  | Constante | Antes | Ahora |
  |---|---|---|
  | `IDE_BG` | `#1C1830` | `#1C1C1C` |
  | `PANEL_BG` | `#221D3A` | `#222222` |
  | `CHROME_BG` | `#201B37` | `#202020` |
  | `TOOLBAR_BG` / `MENU_BG` | `#1E1934` | `#1D1D1D` |
  | `BORDER` | `#3E3468` | `#3B3B3B` |
  | `BORDER_SOFT` | `#2E2752` | `#2D2D2D` |
  | `HOVER` / `TITLE_BUTTON_HOVER` | `#352C5C` | `#333333` |
  | `SELECTED` | `#443479` | `#3E3E3E` |
  | `SELECTED_STRONG` | `#513B95` | `#484848` |
  | `WARN_BANNER_BG` | `#3A2E55` | `#353535` |
  | `WARN_BANNER_BORDER` | `#5C4A85` | `#545454` |
  | `STATUS_BG` | `#181428` | `#181818` |
  | `TAB_ACTIVE_BG` | `#262046` | `#252525` |
  | `TAB_INACTIVE_BG` | `#1B1632` | `#1B1B1B` |
  | `EDITOR_BG` | `#1D1931` | `#1D1D1D` |
  | `EDITOR_CURRENT_LINE` | `#272149` | `#272727` |
  | `EDITOR_SELECTION` | `#54489C` (α B0) | `#525252` (α B0) |
  | `faint_bg_color` | `#251F40` | `#242424` |
  | controles inactivos (`bg_fill`) | `#2B2448` | `#2A2A2A` |
  | guías de tabulación (editor) | `#4E448A` (α 55) | `#4A4A4A` (α 55) |
  | borde de selección sin foco (editor) | `#6A619A` | `#6A6A6A` |

- **FR-003:** Textos, colores de sintaxis, acentos (morado, azul, verde) y el
  botón rojo de cerrar no cambian. La ventana de inicio conserva su paleta
  (`LAUNCH_*` y `#181818`).

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
