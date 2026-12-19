# Plan técnico 007 — Compatibilidad de fuentes de iconos y texto en Windows 10

- **Especificación:** `specs/007-compatibilidad-fuentes-windows10/spec.md`
- **Estado:** Verificado

## 1. Resumen del enfoque

Centralizar el registro de familias personalizadas en una función auxiliar de
`theme.rs` que, si no recibe datos de fuente, enlaza la familia a las fuentes
proporcionales por defecto de egui. Para los iconos se encadena
`SegoeIcons.ttf` → `segmdl2.ttf` → familia proporcional. Así ninguna familia
usada por `theme::icons` o `theme::semibold` puede quedar sin enlazar.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Probar `SegoeIcons.ttf` y luego `segmdl2.ttf` | Dibujar todos los iconos con vectores o incrustar una fuente | Reutiliza las fuentes del sistema, sin dependencias ni peso extra; los códigos comunes coinciden |
| Función `register_custom_font` con `Option<Vec<u8>>` | Duplicar `if let Some` por familia | Un único punto garantiza que la familia siempre exista y es testeable sin `egui::Context` |
| Alias a la lista de `FontFamily::Proportional` por defecto | Vector vacío o fuente inventada | egui ya trae fuentes de reemplazo utilizables; evita pánicos y mantiene texto legible |
| Pruebas unitarias sobre `FontDefinitions` | Solo smoke manual | Verifica la regresión sin depender del sistema de archivos de Windows |

## 3. Cambios por componente

### `crates/app/src/theme.rs`
- Añadir `register_custom_font(fonts, name, data: Option<Vec<u8>>, family_name)`:
  - con `Some(data)` llama a `register` como hasta ahora;
  - con `None` copia la lista de fuentes de `FontFamily::Proportional` en la
    familia personalizada.
- `configure`:
  - `segoe-ui-semibold`: `windows_font("seguisb.ttf")` mediante la función
    auxiliar.
  - `segoe-fluent-icons`: `windows_font("SegoeIcons.ttf").or_else(|| windows_font("segmdl2.ttf"))`
    mediante la función auxiliar.
- Pruebas unitarias: familia personalizada con `None` queda no vacía; con
  `Some` incluye el nombre de fuente al inicio.

### Documentación
- `README.md`: nota de compatibilidad de fuentes de iconos en Requisitos.
- `specs/README.md`: nueva fila 007.
- `specs/007-compatibilidad-fuentes-windows10/tasks.md`: tareas y verificación.

## 4. Contratos e interfaces

No cambian firmas públicas ni JSON-RPC. Se mantienen las constantes
`FONT_ICONS`, `FONT_UI_SEMIBOLD`, `icons(size)` y `semibold(size)`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Algunos glifos modernos no existen en Segoe MDL2 Assets | Se usan los códigos comunes; si falta un glifo se muestra el reemplazo de la fuente sin pánico |
| El alias a Proportional cambia el aspecto si faltan todas las fuentes | Solo ocurre como último recurso; en Windows 10/11 hay al menos `segmdl2.ttf` o `SegoeIcons.ttf` |
| `WINDIR` apunta a una carpeta sin fuentes | La familia se enlaza igualmente al fallback y la app arranca |

## 6. Estrategia de pruebas y verificación

- `cargo check --workspace --all-targets`.
- `cargo test --workspace` (incluye pruebas nuevas en `theme.rs`).
- `scripts\build.ps1 -Configuration Debug`.
- Arranque real en Windows 10 sin variables de entorno especiales:
  `target\debug\visualcodesharp.exe`, comprobar ausencia de pánico y capturas
  de ventana de inicio e IDE con proyecto temporal.
- Documentación: `README.md`, `specs/README.md`, `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/007-compatibilidad-fuentes-windows10/tasks.md`
- Estado de esta especificación y del plan al verificar.
