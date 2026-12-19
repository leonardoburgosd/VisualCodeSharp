# Tareas 004 — Icono de la aplicación desde `icon.png`

- **Especificación:** `specs/004-icono-aplicacion/spec.md`
- **Plan:** `specs/004-icono-aplicacion/plan.md`

## Fase 1 — Recurso

- [x] **T001** Extraer el logotipo de la imagen aportada y guardar
  `crates/app/assets/icon.png` (256×256, fondo transparente).

## Fase 2 — Implementación

- [x] **T002** Aplicar el icono en `main.rs` con
  `eframe::icon_data::from_png_bytes` y `ViewportBuilder::with_icon`, tolerando
  errores de decodificación.

## Fase 3 — Verificación y documentación

- [x] **T003** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T004** `cargo test --workspace` en verde.
- [ ] **T005** `scripts\build.ps1 -Configuration Debug` correcto. RoslynBridge
  compiló con 0 avisos y 0 errores; el paso `cargo build` falló al reemplazar
  `target\debug\visualcodesharp.exe` porque una instancia abierta de la app lo
  bloqueaba (acceso denegado). Verificación alternativa: `cargo build -p
  visualcodesharp` en un directorio de salida temporal terminó con código 0.
- [x] **T006** Comprobar el icono en la app arrancada: la ventana arrancada en
  primer plano devolvió identificadores de icono no nulos para `WM_GETICON`
  pequeño y grande (`small=97388023`, `big=29362097`) y se revisó el PNG
  generado sobre fondo oscuro.
- [x] **T007** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | RoslynBridge correcto; paso Rust bloqueado por instancia abierta del usuario. Build Rust en salida temporal: correcto |
| Icono visible en la app | `WM_GETICON` devolvió icono pequeño y grande no nulos en la ventana arrancada |
