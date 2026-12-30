# Tareas 082 - Parpadeo estable del caret al hacer scroll

- **Especificación:** `specs/082-parpadeo-caret-al-hacer-scroll/spec.md`
- **Plan:** `specs/082-parpadeo-caret-al-hacer-scroll/plan.md`

## Fase 1 - Preparación

- [x] **T001** Revisar el cálculo del caret en `editor.rs` y el origen de los
      eventos de scroll/rueda en egui.

## Fase 2 - Implementación

- [x] **T002** Añadir `is_typing_event` y `caret_visible_elapsed` en
      `crates/app/src/editor.rs`.
- [x] **T003** Guardar el instante de la última actividad de teclado con el
      editor enfocado y usarlo para calcular la visibilidad del caret.

## Fase 3 - Pruebas y verificación

- [x] **T004** Añadir pruebas unitarias para `is_typing_event` y
      `caret_visible_elapsed`.
- [x] **T005** Ejecutar `cargo check --workspace --all-targets`,
      `cargo test --workspace` y `scripts\build.ps1 -Configuration Debug`.
- [x] **T006** Smoke de UI: comprobar que el caret parpadea a ritmo constante al
      hacer scroll.
- [x] **T007** Actualizar `README.md` y `specs/README.md`.
- [ ] **T008** Subir la versión de `Cargo.toml`/`Cargo.lock` a `0.28.0` y
      generar instaladores y paquetes de actualización de Windows y Linux con
      sus manifiestos.
- [ ] **T009** Publicar el release `v0.28.0` con `scripts/publish-release`
      después de confirmar y subir los cambios y `updates/` a `main`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (sin errores ni avisos, 2026-12-30) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 94 `visualcodesharp`, 0 fallos, 2026-12-30) |
| `scripts\build.ps1 -Configuration Debug` | OK (código 0, 2026-12-30) |
| Smoke de UI | OK (2026-12-30): con `LongDemo.cs` en el editor, el caret alternó visible/oculto cada 0,512–0,539 s en reposo y cada 0,514–0,565 s mientras se enviaban eventos de rueda del ratón alternos cada 70 ms; sin titileo acelerado |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | Pendiente (T008) |
| Release en GitHub con los instaladores | Pendiente (T009) |
