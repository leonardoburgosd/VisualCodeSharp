# Tareas 005 — Marca «Visual Studio Sharp», versión y icono en la ventana de inicio

- **Especificación:** `specs/005-marca-ventana-inicio/spec.md`
- **Plan:** `specs/005-marca-ventana-inicio/plan.md`

## Fase 1 — Recurso y textura

- [x] **T001** Exponer o reutilizar el PNG incrustado de la app
  (`crates/app/assets/icon.png`) sin nuevas dependencias.
- [x] **T002** Crear en `App::new` la textura del icono (una sola vez) y
  pasarla a `launch::show`.

## Fase 2 — Cabecera de la ventana de inicio

- [x] **T003** Dibujar el icono PNG en el hueco izquierdo de 28×28 de `top_bar`
  en lugar del logotipo vectorial.
- [x] **T004** Cambiar el texto «Visual Studio 2026» por «Visual Studio Sharp» en
  la cabecera de inicio.
- [x] **T005** Mostrar la versión `v<CARGO_PKG_VERSION>` junto a «Vista previa»,
  con estilo atenuado, sin solaparse con el bloque derecho.

## Fase 3 — Verificación y documentación

- [x] **T006** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T007** `cargo test --workspace` en verde.
- [x] **T008** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T009** Smoke de UI de la ventana de inicio: icono PNG, «Visual Studio
  Sharp», «Vista previa», versión `v0.1.0` y bloque derecho correcto.
- [x] **T010** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp`, 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: RoslynBridge y app Rust, código 0 (2026-12-19) |
| Smoke de UI | Correcto en captura de la ventana de inicio: icono PNG a la izquierda, «Visual Studio Sharp», «Vista previa», «v0.1.0» y «Iniciar sesión»/«Opciones» a la derecha (2026-12-19) |
