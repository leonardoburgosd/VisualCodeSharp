# Tareas 058 — Aviso de actualización solo cuando existe una nueva versión y barra inferior «Nueva actualización»

- **Especificación:** `specs/058-aviso-actualizacion-solo-real/spec.md`
- **Plan:** `specs/058-aviso-actualizacion-solo-real/plan.md`

## Fase 1 — Preparación

- [x] **T001** Incrustar el commit de Git en `crates/app/build.rs` con
  `VCS_BUILD_COMMIT` (entorno o `git rev-parse HEAD`) y validación SHA.
- [x] **T002** Añadir a `updater.rs` las funciones puras de versión instalada
  efectiva y ajustar `update_available`, con pruebas unitarias.

## Fase 2 — Implementación

- [x] **T003** Actualizar `apply_update_check` en `app.rs`: versión efectiva,
  referencia automática con versión desconocida y sin `skipped_sha`.
- [x] **T004** Eliminar `UpdateLater` y simplificar `UpdateNotice`.
- [x] **T005** Rediseñar el aviso en `launch.rs` como barra inferior de ancho
  completo con «Nueva actualización» y un único botón «Instalar».

## Fase 3 — Pruebas y verificación

- [x] **T006** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T007** Ejecutar `cargo test --workspace`.
- [x] **T008** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [x] **T009** Smoke visual de la ventana de inicio con y sin actualización, a
  tamaño normal y estrecho.
- [x] **T010** Actualizar `README.md`, `specs/README.md`, estado de la
  especificación y anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe` ausente) |
| `cargo test --workspace` | Correcto (22 pruebas de la app, incluidas las nuevas de `updater`, y resto del workspace en verde) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke visual | Correcto (ver notas) |

Notas de la verificación:

- La API de GitHub devuelve 404 para este repositorio en este entorno; la app
  usa `git ls-remote` como alternativa y la comprobación termina
  correctamente (se ve en Salida: «Nueva versión disponible en main: Commit
  f472b59»).
- Compilación normal con el commit incrustado `f472b59` (igual a `main`
  remoto) y `update.json` con `installed_commit: null`: la ventana de inicio no
  muestra ninguna barra ni textos de actualización.
- Compilación con `VCS_BUILD_COMMIT=1111…1111`: la ventana de inicio muestra en
  la parte inferior una barra de ancho completo con borde morado de acento,
  texto «Nueva actualización» y un único botón «Instalar»; no aparecen «Hay una
  versión nueva en GitHub», «Actualizar» ni «Ahora no».
- Pulsar «Instalar» abre la confirmación existente «Actualizar Visual Code
  Sharp» con el commit y los botones Cancelar/Actualizar; «Cancelar» vuelve a
  la ventana de inicio con la barra visible.
- Redimensionada a 640 px de ancho, la barra conserva el ancho completo, el
  título se lee y el botón «Instalar» sigue visible.
- No se ejecutó la instalación real de una actualización (eso cambia binarios
  instalados y no se pidió).
