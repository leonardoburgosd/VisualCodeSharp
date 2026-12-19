# Tareas 006 — Paleta de la app basada en los colores del logotipo

- **Especificación:** `specs/006-paleta-colores-logo/spec.md`
- **Plan:** `specs/006-paleta-colores-logo/plan.md`

## Fase 1 — Paleta en el tema

- [x] **T001** Actualizar en `theme.rs` los fondos y superficies de la ventana de
  inicio (`LAUNCH_*`) derivados de `#443479`.
- [x] **T002** Actualizar en `theme.rs` los fondos, bordes, hover, selección,
  texto y acentos del IDE (`IDE_BG`, `PANEL_BG`, `CHROME_BG`, `MENU_BG`,
  `SELECTED`, `HOVER`, `TEXT*`, `ACCENT*`, `STATUS_BG`, pestañas, editor).
- [x] **T003** Revisar literales de color fuera de `theme.rs` en `crates/app/src`
  y sustituirlos por las constantes de la paleta (`launch.rs`, `editor.rs`,
  `runner.rs`, `app.rs`; los iconos de color de `icons.rs` no se tocan).

## Fase 2 — Editor

- [x] **T004** Ajustar los colores de resaltado de sintaxis en `highlight.rs`
  según FR-007 y el nuevo fondo del editor.

## Fase 3 — Verificación y documentación

- [x] **T005** Calcular contraste WCAG de los pares principales (texto/fondo,
  texto/selección, sintaxis/fondo) y corregir si no cumple AC-004.
- [x] **T006** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T007** `cargo test --workspace` en verde.
- [x] **T008** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T009** Smoke de UI: capturas de la ventana de inicio y de la ventana
  principal con proyecto de ejemplo (fondos, selección, acentos, errores,
  avisos y sintaxis).
- [x] **T010** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Contraste WCAG | Texto/fondo ≥ 8,25:1 (TEXT, TEXT_DIM y variantes de inicio); texto sobre selección ≥ 6,99:1; sintaxis ≥ 3,88:1 sobre `#1D1931`; error/aviso/info/correcto ≥ 5,17:1; texto de banner 8,81:1. `ACCENT #6D4BD6` se usa como relleno/borde (texto blanco sobre él: 5,8:1), no como texto (2026-12-19) |
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: RoslynBridge y app Rust, código 0 (2026-12-19) |
| Smoke de UI | Correcto: ventana principal con `samples/HelloWorld` (fondos morados oscuros, selección `#443479` con barra de acento, resaltado de sintaxis morado/azul/turquesa legible) y ventana de inicio con la misma paleta (2026-12-19) |
