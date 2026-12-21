# Plan técnico 066 — Ctrl+clic para ir a la definición

- **Especificación:** `specs/066-ctrl-clic-definicion/spec.md`
- **Estado:** Verificada

## Enfoque

- Extraer `word_at(doc, idx)` en `editor.rs` para obtener los límites de la
  palabra; `select_word_at` lo reutiliza.
- En `editor::show`, leer `modifiers.command || modifiers.ctrl`. Si hay Ctrl y
  el puntero está sobre una palabra, llamar a `ctx.set_cursor_icon(PointingHand)`,
  después del `on_hover_cursor(Text)` del área para que prevalezca.
- En la rama de clic simple sin Ctrl, si el clic con Ctrl cae sobre una palabra,
  colocar el cursor al inicio de la palabra y marcar
  `EditorOutput::definition_request = true`.
- En `App::apply_editor_output`, si `definition_request` está activo, llamar a
  `go_to_definition()`, que reutiliza `textDocument/definition` y
  `goto_location` (abre o activa la pestaña y salta a la posición).

## Decisiones

| Decisión | Alternativa | Motivo |
|---|---|---|
| Mano con Ctrl sobre cualquier palabra | Consultar Roslyn al mover el ratón | Evita peticiones continuas al sidecar; la respuesta final informa si no hay definición |
| Reutilizar `go_to_definition` | Duplicar la petición | Mantiene un solo flujo de definición con F12 |

## Cambios

- `crates/app/src/editor.rs`: `definition_request`, puntero y clic con Ctrl,
  `word_at` y prueba unitaria.
- `crates/app/src/app.rs`: dispara `go_to_definition` tras el clic.
- `Cargo.toml`: versión `0.9.0`.
- `specs/066-ctrl-clic-definicion/`, `specs/README.md`, `README.md`.
