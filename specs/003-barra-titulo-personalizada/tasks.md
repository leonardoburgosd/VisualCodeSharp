# Tareas 003 — Barra de título personalizada con controles en la fila del menú

- **Especificación:** `specs/003-barra-titulo-personalizada/spec.md`
- **Plan:** `specs/003-barra-titulo-personalizada/plan.md`

## Fase 1 — Ventana e iconos

- [ ] **T001** Quitar las decoraciones nativas en `main.rs`
  (`ViewportBuilder::with_decorations(false)`) conservando título, tamaño
  inicial y tamaño mínimo.
- [ ] **T002** Añadir `Icon::Minimize`, `Icon::Maximize` e `Icon::Restore` en
  `icons.rs` con glifos Segoe Fluent Icons (`E921`, `E922`, `E923`) y el glifo
  de cierre de barra (`E8BB`).
- [ ] **T003** Añadir en `theme.rs` los colores de hover y del botón Cerrar.

## Fase 2 — Controles y arrastre

- [ ] **T004** Implementar `window_button` y dibujar Minimizar,
  Maximizar/Restaurar y Cerrar en el extremo derecho de `show_menu_bar`, con la
  misma altura que el menú, ayudas en español e icono según el estado
  `maximized`.
- [ ] **T005** Conectar las acciones: Minimizar, alternar Maximizar/Restaurar y
  Cerrar mediante `UiAction::Exit`.
- [ ] **T006** Añadir el asa de arrastre y doble clic en el hueco libre de la
  fila del menú (`StartDrag` y alternar maximizar) sin interferir con menús ni
  botones.

## Fase 3 — Verificación y documentación

- [ ] **T007** `cargo check --workspace --all-targets` sin errores ni avisos.
- [ ] **T008** `cargo test --workspace` en verde.
- [ ] **T009** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T010** Smoke de UI: sin barra nativa, controles a la derecha a la altura
  del menú, Minimizar, Maximizar/Restaurar (icono y ayuda), Cerrar, arrastre,
  doble clic y redimensionado desde bordes.
- [ ] **T011** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI | Pendiente |
