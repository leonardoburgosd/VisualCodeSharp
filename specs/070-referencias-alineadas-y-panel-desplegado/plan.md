# Plan técnico 070 — Lentes alineadas con su declaración y panel de referencias desplegado

- **Especificación:** `specs/070-referencias-alineadas-y-panel-desplegado/spec.md`

## 1. Enfoque

1. **Editor (`crates/app/src/editor.rs`)**
   - Nuevo auxiliar `indent_columns(line: &str) -> usize` que cuenta espacios y
     tabuladores (`TAB_WIDTH`) al inicio de la línea.
   - Al dibujar cada lente, usar `text_x + indent_columns(línea) * char_w` como
     coordenada X en lugar de `text_x` fijo. El resto (fila visual, subrayado y
     clic) no cambia.
   - Prueba unitaria de `indent_columns` con espacios, tabuladores y mezcla.
2. **Panel (`crates/app/src/app.rs`)**
   - Al crear `ReferencesState`, dejar `collapsed` vacío para que todos los
     grupos empiecen desplegados. Se elimina el plegado automático cuando hay
     más de tres grupos.
3. Subir la versión a `0.16.0`, actualizar `README.md`, `specs/README.md` y
   generar los artefactos de Windows y Linux.

## 2. Archivos afectados

| Archivo | Cambio |
|---|---|
| `crates/app/src/editor.rs` | `indent_columns` y X de la lente según la sangría de su línea |
| `crates/app/src/app.rs` | `collapsed` vacío al abrir el panel |
| `Cargo.toml`, `Cargo.lock` | Versión `0.16.0` |
| `README.md`, `specs/README.md` | Descripción e índice |

## 3. Verificación

- `cargo check --workspace --all-targets` sin errores.
- `cargo test -p visualcodesharp` con todas las pruebas en verde.
- Instalador Linux `VisualCodeSharp-0.16.0-linux-x86_64.run --prefix <temp>`
  instala binario, sidecar e icono.
