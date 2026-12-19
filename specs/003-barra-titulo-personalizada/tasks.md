# Tareas 003 — Barra de título personalizada con controles en la fila del menú

- **Especificación:** `specs/003-barra-titulo-personalizada/spec.md`
- **Plan:** `specs/003-barra-titulo-personalizada/plan.md`

## Fase 1 — Ventana e iconos

- [x] **T001** Quitar las decoraciones nativas en `main.rs`
  (`ViewportBuilder::with_decorations(false)`) conservando título, tamaño
  inicial y tamaño mínimo.
- [x] **T002** Añadir `Icon::Minimize`, `Icon::Maximize` e `Icon::Restore` en
  `icons.rs` con glifos Segoe Fluent Icons (`E921`, `E922`, `E923`) y el glifo
  de cierre de barra (`E8BB`).
- [x] **T003** Añadir en `theme.rs` los colores de hover y del botón Cerrar.

## Fase 2 — Controles y arrastre

- [x] **T004** Implementar `window_button` y dibujar Minimizar,
  Maximizar/Restaurar y Cerrar en el extremo derecho de `show_menu_bar`, con la
  misma altura que el menú, ayudas en español e icono según el estado
  `maximized`. Se añadió la misma barra con controles y arrastre a la vista de
  inicio (`show_launch_title_bar`).
- [x] **T005** Conectar las acciones: Minimizar, alternar Maximizar/Restaurar y
  Cerrar mediante `UiAction::Exit`.
- [x] **T006** Añadir el asa de arrastre y doble clic en el hueco libre de la
  fila del menú (`StartDrag` y alternar maximizar) sin interferir con menús ni
  botones. Se añadió el redimensionado propio desde 8 bordes/esquinas con
  `BeginResize` y se bloquea el doble cierre si ya hay confirmación pendiente.

## Fase 3 — Verificación y documentación

- [x] **T007** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T008** `cargo test --workspace` en verde.
- [x] **T009** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T010** Smoke de UI: sin barra nativa, controles a la derecha a la altura
  del menú, Minimizar, Maximizar/Restaurar (icono y ayuda), Cerrar, arrastre,
  doble clic y redimensionado desde bordes.
- [x] **T011** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp` y 2 en `visualcodesharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: RoslynBridge (0 avisos, 0 errores) y app Rust, código 0 (2026-12-19) |
| Smoke de UI | Correcto en ventana real de inicio e IDE (2026-12-19): sin barra nativa (rect ventana = rect cliente) en 1500×940; controles Minimizar, Maximizar/Restaurar y Cerrar al extremo derecho de la fila de 26 px con tooltips en español y hover rojo/blanco en Cerrar; icono y ayuda cambian a Restaurar al maximizar (1936×1056) y vuelven a Maximizar al restaurar (1500×940); Minimizar desde inicio e IDE y restaurar conserva posición/tamaño; arrastre desde hueco libre mueve la ventana en inicio e IDE, doble clic maximiza/restaura; arrastrar o doble clic en logo, etiquetas de menú/solución, botones o borde de menú abierto no mueve ni maximiza; un menú abierto se cierra antes de mover/maximizar; redimensionado verificado en los 8 bordes/esquinas con cursores `sizewe`/`sizens`/`sizenwse`/`sizenesw`, mínimo 1024×640 respetado; Cerrar en inicio y en IDE limpio termina el proceso; en IDE con cambios sin guardar abre «Cambios sin guardar», Cancelar mantiene la app y el documento sucio, Guardar escribe en disco y sale, No guardar descarta y sale, y pulsar Cerrar con el modal abierto no cierra dos veces; `Alt+F4` cierra en inicio e IDE limpio y `Win+↑/↓/←/→` conserva maximizar/restaurar, minimizar y acoplar del sistema |
