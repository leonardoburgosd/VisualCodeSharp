# Tareas 007 — Compatibilidad de fuentes de iconos y texto en Windows 10

- **Especificación:** `specs/007-compatibilidad-fuentes-windows10/spec.md`
- **Plan:** `specs/007-compatibilidad-fuentes-windows10/plan.md`

## Fase 1 — Implementación

- [x] **T001** Añadir `register_custom_font` con fallback a las fuentes
  proporcionales por defecto y usarlo para `segoe-ui-semibold`.
- [x] **T002** Encadenar `SegoeIcons.ttf` → `segmdl2.ttf` → fallback para la
  familia `segoe-fluent-icons`.
- [x] **T003** Añadir pruebas unitarias de familias personalizadas con y sin
  datos de fuente.

## Fase 2 — Verificación y documentación

- [x] **T004** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T005** `cargo test --workspace` en verde.
- [x] **T006** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T007** Arrancar la app en Windows 10 con el entorno normal (sin
  `WINDIR` modificado) y comprobar ventana de inicio y IDE con iconos.
- [x] **T008** Actualizar `README.md`, `specs/README.md` y el estado de la
  especificación; anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto: 19 pruebas en `vcs-core`, 3 en `vcs-csharp` y 2 en `visualcodesharp` (`theme`), 0 fallos (2026-12-19) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: RoslynBridge (0 avisos, 0 errores) y app Rust, código 0 (2026-12-19) |
| Smoke en Windows 10 sin `WINDIR` modificado | Correcto: `SegoeIcons.ttf` ausente y `segmdl2.ttf` presente; la app arrancó sin pánico ni salida en stderr, mostró la ventana de inicio con iconos/textos y el IDE de `AuditApp` con iconos en menús, barra de herramientas, explorador y pestañas (2026-12-19) |
