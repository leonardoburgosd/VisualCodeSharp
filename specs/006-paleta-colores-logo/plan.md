# Plan técnico 006 — Paleta de la app basada en los colores del logotipo

- **Especificación:** `specs/006-paleta-colores-logo/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se sustituyen las constantes de color de `crates/app/src/theme.rs` por una
paleta derivada del logotipo (principal oscuro `#443479`, morados `#513B95`,
`#6D4BD6`, `#8B5CE8`, azul `#61A4FF` y turquesa `#4EC9B0`), y se ajustan los
colores de `highlight.rs`. Como la UI ya consume las constantes de `theme`,
el cambio se propaga sin tocar la lógica de los paneles.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Cambiar los valores de las constantes existentes de `theme.rs` | Crear un módulo de paleta y renombrar todas las referencias | Menos riesgo y cambios acotados; toda la UI ya usa `theme::*` |
| Derivar fondos oscuros del tono de `#443479` | Usar `#443479` tal cual como fondo | Un fondo `#443479` sería demasiado claro para un editor; se usa como color principal en selección y realce, y sus derivados oscuros en fondos |
| Ajustar `highlight.rs` con tonos de la paleta | Dejar la sintaxis como está | Evita que los azules/verdes antiguos desentonen y garantiza contraste ≥ 3:1 sobre el nuevo fondo |
| Mantener rojo/ámbar/verde semánticos | Teñir errores de morado | Los errores y avisos deben seguir siendo inconfundibles |
| Comprobar contraste con un script temporal (fórmula WCAG) | Revisión visual sola | Verificación objetiva de AC-004 |

## 3. Cambios por componente

### `crates/app/src/theme.rs`
- Actualizar constantes de ventana de inicio (`LAUNCH_*`), chrome del IDE
  (`IDE_BG`, `PANEL_BG`, `CHROME_BG`, `TOOLBAR_BG`, `MENU_BG`, `BORDER*`,
  `HOVER`, `SELECTED*`, `TEXT*`, `ACCENT*`, `STATUS_BG`, `TAB_*`), editor
  (`EDITOR_*`), banner de aviso y colores de acentos.
- Revisar que todos los valores cumplan la tabla de `spec.md`.

### `crates/app/src/highlight.rs`
- Actualizar `COL_TEXT`, `COL_KEYWORD`, `COL_CONTROL`, `COL_TYPE`,
  `COL_VARIABLE`, `COL_CONSTANT`, `COL_OPERATOR`, `COL_PUNCTUATION`, etc., según
  FR-007, verificando contraste sobre `EDITOR_BG`.

### UI (`app.rs`, `launch.rs`, `explorer.rs`, `editor.rs`)
- Sustituir cualquier color literal puntual que quede fuera de `theme.rs` por la
  constante equivalente o por su versión en la paleta.
- Revisar el velo de los diálogos modales y el color de selección del editor.

### Documentación
- `README.md` y `specs/README.md`.

## 4. Contratos e interfaces

No hay cambios de API pública ni de JSON-RPC. Las constantes `pub const` de
`theme.rs` conservan sus nombres; solo cambian sus valores RGB/RGBA.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Texto poco legible sobre nuevos fondos morados | Calcular contraste WCAG de los pares principales y ajustar luminosidad si baja de 4,5:1 |
| Selección `#443479` demasiado cercana al hover `#352C5C` | Mantener diferencia de luminosidad y de tono; la selección usa además barra/indicador existente |
| Errores/avisos se confunden con acentos morados | Conservar rojo `#F15B5B` y ámbar `#E5B73B`, y revisar su contraste sobre los nuevos fondos |
| Colores literales fuera de `theme.rs` dejan partes grises | Buscar literales `Color32::from_rgb` en `crates/app/src` y sustituirlos o justificarlos |
| Capturas antiguas usadas como referencia visual | Repetir el smoke de UI con la app recompilada |

## 6. Estrategia de pruebas y verificación

- Compilación y pruebas: `cargo check --workspace --all-targets`,
  `cargo test --workspace`.
- Build: `scripts\build.ps1 -Configuration Debug`.
- Contraste: script temporal con la fórmula WCAG 2.1 para los pares
  principales (texto/fondo, texto/selección, sintaxis/fondo de editor).
- Smoke de UI: capturas de la ventana de inicio y de la ventana principal con
  proyecto de ejemplo, revisando fondos, selección, acentos, errores y avisos.
- Documentación: `README.md`, `specs/README.md`, `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/006-paleta-colores-logo/tasks.md`
