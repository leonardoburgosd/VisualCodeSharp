# Tareas 012 — Revisar que todos los proyectos del `.sln` se abran en el IDE

- **Especificación:** `specs/012-verificar-proyectos-sln/spec.md`
- **Plan:** `specs/012-verificar-proyectos-sln/plan.md`

## Fase 1 — Lógica de solución

- [ ] **T001** Hacer que `parse_sln` y `parse_slnx` devuelvan todas las entradas
  `.csproj` declaradas, existan o no.
- [ ] **T002** Añadir `ProjectOpenReport` y la apertura revisada de la solución
  en `solution.rs`.
- [ ] **T003** Añadir pruebas unitarias: todos abiertos, uno ausente, `.csproj`
  ilegible, solución sin proyectos.

## Fase 2 — Apertura en la segunda vista

- [ ] **T004** Usar la apertura revisada en `App::open_workspace` para
  `.sln`/`.slnx` y pasar siempre a `View::Ide`.
- [ ] **T005** Registrar avisos por proyecto fallido y el resumen
  `N de M proyectos abiertos` en Salida y barra de estado.
- [ ] **T006** Garantizar que el proyecto de inicio se elige entre los
  proyectos abiertos.
- [ ] **T007** Añadir la solución de ejemplo multi-proyecto en `samples/`.

## Fase 3 — Verificación y documentación

- [ ] **T008** `cargo check --workspace --all-targets` sin errores ni avisos.
- [ ] **T009** `cargo test --workspace` en verde.
- [ ] **T010** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T011** Smoke de UI: `.sln` completo y `.sln` con un proyecto ausente.
- [ ] **T012** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI | Pendiente |
