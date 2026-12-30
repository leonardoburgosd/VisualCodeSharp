# Plan técnico 082 - Parpadeo estable del caret al hacer scroll

- **Especificación:** `specs/082-parpadeo-caret-al-hacer-scroll/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

Sustituir la detección genérica `!i.events.is_empty()` por un filtro de eventos
de teclado/edición y guardar en la memoria temporal de egui el instante de la
última actividad de teclado del editor enfocado. La visibilidad del caret se
calcula con el tiempo transcurrido desde ese instante (o desde el inicio de la
aplicación si aún no hubo tecleo), aplicando el ciclo de 1,06 s (0,53 s visible
y 0,53 s oculto).

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Filtrar eventos con `is_typing_event` | Usar `keyboard_moved` | `keyboard_moved` solo cubre teclas que mueven o editan el documento y se calcula durante el manejo; el filtro de eventos expresa directamente FR-002 y excluye ratón y rueda. |
| Guardar la última tecla en `ui.data_mut` con un id temporal | Campo nuevo en `EditorOutput` o en el estado de la app | Evita cambiar la firma de `editor::show` y la app; el dato es de presentación. |
| Reiniciar la fase desde la última tecla | Solo `typing || phase` | Mantiene el caret visible un intervalo completo tras teclear y evita que desaparezca al soltar la tecla si la fase global estaba oculta. |
| Funciones puras `is_typing_event` y `caret_visible_elapsed` | Lógica en línea | Permite pruebas unitarias sin UI. |

## 3. Cambios por componente

### `crates/core`

- Ninguno.

### `src-dotnet/RoslynBridge`

- Ninguno.

### `crates/csharp`

- Ninguno.

### `crates/app`

- `crates/app/src/editor.rs`: helpers puros, estado temporal de la última
  actividad de teclado y cálculo de visibilidad del caret en el bloque de
  pintado.

## 4. Contratos e interfaces

Sin cambios de protocolo ni de tipos públicos.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Que el caret no se muestre al hacer clic con el ratón | Fuera de alcance: FR-003 de la spec 039 solo exige teclado y escritura; el clic no reinicia la fase. |
| Estado temporal compartido si hubiera varios editores | La clave se deriva del `id` del editor (`vcs_code_editor`); la app muestra un único editor. |
| Dependencia del reloj de egui | Se usa `i.time` (tiempo real en eframe, verificado en la spec 039); se maneja el caso de tiempo no finito o negativo. |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias: `is_typing_event` reconoce teclado, texto y edición y
  rechaza rueda, puntero, foco y zoom; `caret_visible_elapsed` valida las
  transiciones en 0, 0,529, 0,53, 1,059, 1,06 s y valores negativos.
- Smoke de UI: revisión manual del parpadeo al hacer scroll con la app
  compilada.
- Comandos de calidad: `cargo check --workspace --all-targets`,
  `cargo test --workspace`, `scripts\build.ps1 -Configuration Debug`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/082-parpadeo-caret-al-hacer-scroll/tasks.md`
