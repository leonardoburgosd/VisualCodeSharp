# Tareas 008 — Simplificación de la ventana de inicio

- **Especificación:** `specs/008-simplificar-inicio-sin-cuenta-ni-banner/spec.md`
- **Plan:** `specs/008-simplificar-inicio-sin-cuenta-ni-banner/plan.md`

## Fase 1 — Revisión

- [x] **T001** Revisar `top_bar`, `show`, `banner`, `LaunchState` y las
  referencias a `LAUNCH_BANNER`.

## Fase 2 — Implementación

- [x] **T002** Eliminar de `top_bar` el avatar, «Iniciar sesión» y el engranaje
  de opciones.
- [x] **T003** Eliminar el panel inferior, la función `banner`,
  `LaunchState::banner_visible` y `theme::LAUNCH_BANNER`.

## Fase 3 — Verificación y documentación

- [x] **T004** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T005** `cargo test --workspace` en verde.
- [x] **T006** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T007** Smoke de UI: cabecera sin cuenta/opciones, sin banner, contenido
  y acciones intactos, 1500×940 y 1024×640, IDE sin cambios.
- [x] **T008** Actualizar `specs/README.md` y el estado de la especificación;
  anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores, 0 avisos) |
| `cargo test --workspace` | Correcto (49 pruebas en la app con las specs 070 y 071, 7 en `vcs-csharp`, 20 en `vcs-core`) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke de UI | Correcto: cabecera sin avatar, «Iniciar sesión» ni engranaje, sin banner inferior; contenido y acciones intactos en 1500×940 y 1024×640 |
