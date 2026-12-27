# Plan técnico 080 — Color naranja al ejecutar el proyecto como Visual Studio

- **Especificación:** `specs/080-color-naranja-ejecucion/spec.md`
- **Estado:** Implementada (pendiente de smoke de UI)

## 1. Resumen del enfoque

Se añade un estado visual «en ejecución» derivado del estado que ya existe en
`App`: hay sesión de depuración (`self.debugger.is_some()`) o hay un trabajo
`JobKind::Run` activo (`self.runner.is_kind_active(JobKind::Run)`). En la vista
IDE se usa ese estado para pintar:

1. Un borde interior naranja de 2 px alrededor del contenedor del editor
   (pestañas, ruta de navegación, editor y estado vacío).
2. La barra de estado con la paleta naranja (`status_bg`, `border_soft` y
   colores de texto/iconos) y el texto «Depurando: …» o «Ejecutando: …».

Los colores se añaden a `Palette` en `theme.rs` con valores para el tema
oscuro y el tema claro (spec 079), de modo que los componentes siguen leyendo
de `theme::current()`.

No hay cambios en el sidecar Roslyn, en `vcs-core` ni en `runner.rs`.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Función pura `RunIndicator` (`Idle`, `Running`, `Debugging`) calculada en `App` | Comprobar condiciones en cada `paint` | Testeable sin UI y una sola fuente de verdad |
| Borde dibujado con `ui.painter().rect_stroke` sobre el rect del contenedor del editor | Panel nuevo o marco exterior que cambie el tamaño | No altera la disposición ni el tamaño de los controles |
| Campos nuevos en `Palette`: `run_frame`, `run_status_bg`, `run_status_border`, `run_status_text` | Colores literales en `app.rs` | Respeta la paleta única de la spec 079 y el tema claro/oscuro |
| La barra de estado sustituye `status_bg` y los colores de texto/iconos por los del modo naranja | Cambiar el color de toda la ventana | Es el comportamiento de Visual Studio (marco del editor + barra inferior) y no rompe el resto del tema |
| Estado calculado tras `runner.poll()` en `update` | Leer el estado en mitad del frame | Evita un frame con el estado anterior al terminar el trabajo |
| «Ejecutando: \<proyecto\>» con el nombre del proyecto de inicio | Texto genérico «Ejecutando» | Igual que «Depurando: \<proyecto\>» de la spec 077 |

## 3. Cambios por componente

### `crates/core`
- Sin cambios.

### `crates/app/src/theme.rs`

- Añadir a `Palette`:
  - `run_frame: Color32` — color del borde del editor (`#D97706` oscuro,
    `#E8912D` claro).
  - `run_status_bg: Color32` — fondo de la barra de estado (`#D97706` oscuro,
    `#E8912D` claro).
  - `run_status_border: Color32` — borde superior de la barra (`#B45309` en
    ambos temas).
  - `run_status_text: Color32` — texto e iconos principales en la barra
    (`#FFFFFF` en ambos temas).
  - `run_status_dim: Color32` — texto secundario en la barra (por ejemplo,
    enlaces de Git en reposo) con contraste sobre naranja (`#FFF3E0` en ambos
    temas).
- Valores en `dark_palette()` y `light_palette()`.

### `crates/app/src/app.rs`

- Enum privado:
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  enum RunIndicator {
      Idle,
      Running,
      Debugging,
  }
  ```
- Método `fn run_indicator(&self) -> RunIndicator`:
  - `Debugging` si `self.debugger.is_some()`.
  - `Running` si `self.runner.is_kind_active(JobKind::Run)`.
  - `Idle` en otro caso.
- En `update`: recalcular el indicador después de `self.runner.poll()` y de
  `self.poll_debugger(ctx)` (al inicio de la parte IDE) y guardarlo en un campo
  `run_indicator: RunIndicator` para usarlo en `show_status_bar` y en el marco
  del editor.
- `show_status_bar`:
  - Si `run_indicator != Idle`, usar `run_status_bg`, `run_status_border`,
    `run_status_text` y `run_status_dim` en el `Frame`, en el texto de estado y
    en los iconos/enlaces (incluido el botón **Abrir carpeta**, los trabajos
    activos con **Cancelar proceso** y el área de Git).
  - Texto: «Depurando: \<proyecto\>» (ya existente) si `Debugging`;
    «Ejecutando: \<proyecto\>» si `Running`, tomando el nombre de
    `startup_project_info()`.
- Marco del editor:
  - En el panel central del editor (`show_editor_area`/punto donde se muestran
    pestañas, ruta de navegación y editor, incluido el estado vacío), guardar el
    `Rect` del contenido y, si `run_indicator != Idle`, pintar
    `painter.rect_stroke(rect.shrink(1.0), 0.0, Stroke::new(2.0, theme::current().run_frame), StrokeKind::Inside)`.
  - Mantener el orden de pintado para que el borde quede encima del contenido
    pero debajo de los diálogos modales.
- `close_workspace`/`new`: inicializar `run_indicator: RunIndicator::Idle`.
- Pruebas unitarias:
  - `run_indicator` con depurador presente → `Debugging`.
  - Sin depurador y con `Run` activo → `Running` (se puede extraer la decisión
    a una función pura `run_indicator_state(debugging: bool, run_active: bool)`
    y probarla directamente).
  - Sin nada → `Idle`.
- En `theme.rs`: prueba de los colores naranjas en ambos temas.

### `README.md`
- En «Compilar, ejecutar y proyectos» o «Ventana principal»: indicar que al
  ejecutar o depurar el proyecto el editor muestra un marco naranja y la barra
  de estado se vuelve naranja con «Ejecutando: \<proyecto\>» o «Depurando:
  \<proyecto\>».

### `specs/README.md`
- Fila 080 con estado `Borrador` y fecha `2026-12-27`.

## 4. Contratos e interfaces

No hay cambios de protocolo JSON-RPC ni de tipos públicos entre crates.

```rust
// theme.rs (Palette)
pub run_frame: Color32,
pub run_status_bg: Color32,
pub run_status_border: Color32,
pub run_status_text: Color32,
pub run_status_dim: Color32,

// app.rs (privado)
enum RunIndicator { Idle, Running, Debugging }
fn run_indicator_state(debugging: bool, run_active: bool) -> RunIndicator;
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| El marco naranja tapa texto o bordes de pestañas | Se pinta con `StrokeKind::Inside` y 2 px sobre el rect del contenedor; se prueba en ambos temas |
| Contraste bajo del texto sobre naranja | Texto blanco `#FFFFFF` y secundario `#FFF3E0` sobre `#D97706`/`#E8912D`; smoke visual |
| La barra de estado mantiene colores antiguos al detener | El estado se recalcula cada frame desde `debugger` y `runner`; no se guarda color en caché |
| Trabajo `Run` de un proyecto web que sigue vivo tras cerrar el navegador | El modo naranja sigue mientras el trabajo `Run` esté activo; al detenerlo o cerrar la solución se apaga |
| La barra naranja oculta los botones de Git o de cancelar | Los enlaces usan `run_status_text`/`run_status_dim` cuando el indicador está activo; prueba manual |

## 6. Estrategia de pruebas y verificación

- Unitarias: `run_indicator_state` (depurando, ejecutando, reposo), colores
  `run_*` en la paleta oscura y clara.
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: ejecutar `samples/HelloWorld` con `Ctrl+F5` y `F5`, comprobar
  marco y barra naranja en tema oscuro y claro, detener con `Shift+F5` y
  verificar el retorno al tema normal.
- Artefactos: subir la versión al implementar y generar MSI, tar.gz, `.run`,
  paquetes de actualización y manifiestos de Windows y Linux.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/080-color-naranja-ejecucion/tasks.md`
