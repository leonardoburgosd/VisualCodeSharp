# Tareas 008 — Simplificación de la ventana de inicio

- **Especificación:** `specs/008-simplificar-inicio-sin-cuenta-ni-banner/spec.md`
- **Plan:** `specs/008-simplificar-inicio-sin-cuenta-ni-banner/plan.md`

## Fase 1 — Revisión

- [ ] **T001** Revisar `top_bar`, `show`, `banner`, `LaunchState` y las
  referencias a `LAUNCH_BANNER`.

## Fase 2 — Implementación

- [ ] **T002** Eliminar de `top_bar` el avatar, «Iniciar sesión» y el engranaje
  de opciones.
- [ ] **T003** Eliminar el panel inferior, la función `banner`,
  `LaunchState::banner_visible` y `theme::LAUNCH_BANNER`.

## Fase 3 — Verificación y documentación

- [ ] **T004** `cargo check --workspace --all-targets` sin errores ni avisos.
- [ ] **T005** `cargo test --workspace` en verde.
- [ ] **T006** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T007** Smoke de UI: cabecera sin cuenta/opciones, sin banner, contenido
  y acciones intactos, 1500×940 y 1024×640, IDE sin cambios.
- [ ] **T008** Actualizar `specs/README.md` y el estado de la especificación;
  anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI | Pendiente |
