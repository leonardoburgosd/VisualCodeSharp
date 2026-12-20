# Tareas 052 — Pestañas en el panel Explorador: Explorador y Chat con IA

- **Especificación:** `specs/052-pestanas-panel-explorador-chat/spec.md`
- **Plan:** `specs/052-pestanas-panel-explorador-chat/plan.md`

- [x] **T001** Añadir estado de pestaña activa al panel y la barra de pestañas inferior con «Explorador de soluciones» y «Chat».
- [x] **T002** Recortar las etiquetas con `ellipsize`, tooltip y reparto de ancho sin solapamientos.
- [x] **T003** Separar el contenido del Explorador (`show_explorer`) y conservar su estado al cambiar de pestaña.
- [x] **T004** Crear `chat.rs` con estado, historial con scroll, entrada multilínea, Enter/Shift+Enter y botón detener.
- [x] **T005** Usar `curl` del sistema (sin dependencias nuevas) con worker en segundo plano, cancelación y configuración de proveedor/modelo/clave fuera del repositorio.
- [x] **T006** Implementar el contexto del espacio de trabajo y las herramientas de IA (leer, listar, crear, editar con propuesta/diff, compilar, probar, diagnósticos).
- [x] **T007** Aplicar cambios confirmados con un solo paso de deshacer y reflejarlos en editor y Explorador; conectar compilación/pruebas con el runner existente.
- [x] **T008** Mostrar avisos en español sin conexión, sin clave o con error, sin bloquear el IDE.
- [x] **T009** Pruebas unitarias de recorte con «…», rutas seguras, endpoint y propuesta de edición sin tocar el disco.
- [x] **T010** Actualizar `README.md` y `specs/README.md`.
- [x] **T011** Verificación (`cargo check`, `cargo test`; revisión visual y flujo real con API pendientes de prueba manual).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores y 0 avisos (2026-12-19) |
| `cargo test --workspace` | Correcto, 19 + 3 + 15 pruebas, 0 fallos (2026-12-19) |
| Revisión visual de pestañas y recorte con «…» | Pendiente de prueba manual del usuario |
| Flujo de chat real con proveedor de IA: crear/corregir/compilar y confirmar cambios | Pendiente de prueba manual del usuario (requiere clave de API) |
