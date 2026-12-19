# Tareas 018 — Actualizaciones desde la rama `main` de GitHub

- **Especificación:** `specs/018-actualizaciones-desde-main/spec.md`
- **Plan:** `specs/018-actualizaciones-desde-main/plan.md`

## Fase 1 — Estado y detección

- [x] **T001** Crear `updater.rs` con `UpdateState`, `UpdateCheck` y la
  lectura/escritura atómica de `update.json`.
- [x] **T002** Implementar la consulta del último commit de `main` con la API
  de GitHub y el respaldo con `git ls-remote` (el repositorio responde 404 en
  la API pública, así que en la práctica se usa `git ls-remote`).
- [x] **T003** Pruebas unitarias de comparación de `sha` y de `update.json`.

## Fase 2 — Descarga, compilación e instalación

- [x] **T004** Descargar `main` al commit detectado (git o ZIP) con validación
  del `sha`.
- [x] **T005** Ejecutar `scripts\build.ps1 -Configuration Release` como trabajo
  de `runner.rs` con streaming y cancelación.
- [x] **T006** Copiar los binarios con copia de seguridad y restauración en caso
  de error, sin tocar los datos del usuario.
- [x] **T007** Escribir `installed_commit` y relanzar la app tras el reinicio.

## Fase 3 — Interfaz

- [x] **T008** Aviso en la ventana de inicio con **Actualizar** y **Ahora no**.
- [x] **T009** Entrada **Ayuda → Buscar actualizaciones** y mensajes en el panel
  Salida.
- [x] **T010** Confirmación del reinicio y deshabilitar acciones mientras hay
  una actualización en curso.

## Fase 4 — Verificación y documentación

- [x] **T011** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T012** `cargo test --workspace` en verde (incluye 4 pruebas nuevas de
  `updater`).
- [x] **T013** `scripts\build.ps1 -Configuration Debug` correcto.
- [ ] **T014** Prueba manual: commit en `main`, detección, actualización y
  reinicio; cancelación y error de compilación. (Pendiente de ejecutar la app.)
- [x] **T015** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.
- [x] **T016** Añadir la vista propia `View::Update` con su pantalla de
  descarga y actualización y dos barras de progreso (FR-009).
- [x] **T017** Cerrar solución, proyectos y documentos abiertos al iniciar la
  actualización (FR-010).
- [x] **T018** Progreso real de `git clone --progress` y animación estimada
  cuando no hay porcentaje; estados de error y cancelación en la pantalla.
- [ ] **T019** Prueba manual de la pantalla de actualización (barras, cierre
  de proyectos, cancelar y volver al inicio). (Pendiente de ejecutar la app.)

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 + 3 + 6 pruebas, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto, código 0 (2026-12-19) |
| Consulta real a GitHub | `curl` a la API devuelve 404; `git ls-remote` devuelve el commit de `main` (`af30f14`) (2026-12-19) |
| Prueba manual de actualización completa | Pendiente de ejecutar la app y subir un commit a `main` |
