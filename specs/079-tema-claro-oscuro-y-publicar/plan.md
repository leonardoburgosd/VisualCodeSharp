# Plan técnico 079 — Tema claro/oscuro y publicación simple de la aplicación

- **Especificación:** `specs/079-tema-claro-oscuro-y-publicar/spec.md`
- **Estado:** Implementada (pendiente de smoke de UI)

## 1. Resumen del enfoque

`theme.rs` pasa de constantes globales a un struct `Palette` con las dos
variantes (Oscuro = constantes actuales sin cambios; Claro = constantes
nuevas paralelas). Un singleton/estado `theme::current()` devuelve la
paleta activa; `app.rs` mantiene `theme_preference: Theme` que se aplica en
`update` (repintado) y se persiste en `config_dir()/settings.json`
(nuevo archivo de ajustes, con el patrón de lectura/escritura atómica ya
usado por la memoria del chat).

La publicación reutiliza `start_build(JobKind::Publish, …)` con un
`JobKind` nuevo (o `JobKind::Build` con etiqueta/flag de publicación) que
ejecuta `dotnet publish -c Release <sln/csproj>` por el runner existente,
con el mismo manejo de salida, errores y cancelación que compilar.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Struct `Palette` + `theme::current()`; `app` guarda `Theme` | `static mut` o recolorear por código en cada `paint` | Los componentes ya leen de `theme`; cambiar a accessor mantiene el pintado intacto |
| Oscuro = constantes actuales renombradas dentro de la paleta | Recolorear el oscuro | Cero regresión visual en el tema por defecto |
| `settings.json` nuevo en `config_dir()` con escritura atómica | Reutilizar `recent.json` | Separar recientes de ajustes; patrón ya probado en `chat::memory` |
| Preferencia aplicada en `update` con repintado único | Reiniciar | Requisito: al instante sin reiniciar |
| `JobKind::Publish` nuevo en `runner.rs` | `JobKind::Build` con argumento | Etiqueta y cancelación propias; el árbol de procesos ya se mata con `Stop` |
| Argumentos: `dotnet publish -c Release <ruta>` (sin `--self-contained`) | Perfiles/flags | Alcance «simple» decidido con el usuario |
| Carpeta de salida leída de la salida de MSBuild (`->…publish` o patrón conocido) | Calcular `bin/Release/<TFM>/publish` a mano | MSBuild ya imprime la ruta; el cálculo es respaldo |
| `Ctrl+Shift+P` como atajo de publicar | Sin atajo | Consistente con VS (`Ctrl+Shift+P` es «Publicar» en VS para web) y con la tabla de atajos |

## 3. Cambios por componente

### `crates/core`
- Sin cambios.

### `crates/app/src/theme.rs`

- `pub enum Theme { Dark, Light }`.
- `pub struct Palette { … }` con todos los campos `Color32` que hoy son
  constantes (`IDE_BG`, `PANEL_BG`, `MODAL_BG`, `MODAL_FIELD_BG`,
  `STATUS_BG`, `TEXT_*`, acentos, `LAUNCH_*`, colores de borde, selección…).
- `pub fn current() -> &'static Palette` (lectura de un `RwLock`/`OnceLock`
  con `set_theme(Theme)`), y `pub fn set_theme(Theme)`.
- Paleta `LIGHT`: valores de FR-001; el oscuro es el actual.
- Los colores de sintaxis de `highlight.rs` no cambian.

### `crates/app/src/platform.rs`

- `pub fn settings_path() -> PathBuf` (`config_dir()/settings.json`).

### `crates/app/src/app.rs`

- Campo `theme: theme::Theme`; al arrancar lee `settings.json`; en
  `handle_actions` la acción `UiAction::ThemeDark`/`ThemeLight` (entrada
  **Herramientas → Tema → Oscuro/Claro** con marca) cambia
  `theme::set_theme`, guarda y pide repintado.
- Diálogo/ajuste inicial también en la ventana de inicio (misma
  paleta global).
- `UiAction::Publish` (**Compilar → Publicar solución**, `Ctrl+Shift+P`):
  comprueba proyecto de inicio, `start_build(JobKind::Publish, None, …)`.
- `handle_job_finished` (Publish): extrae la carpeta de salida de la
  salida, la registra en **Salida** y en la barra de estado.

### `crates/app/src/runner.rs`

- `JobKind::Publish` con etiqueta «Publicar» y comando
  `dotnet publish -c Release <sln|csproj>`.

### Documentación y versión
- `README.md`: tema en «Ventana principal»/«Requisitos», publicación en
  «Compilar, ejecutar y proyectos», atajo `Ctrl+Shift+P`.
- `specs/README.md`: fila 079.
- `Cargo.toml`/`Cargo.lock`: subir versión al verificar.

## 4. Contratos e interfaces

```rust
// theme.rs
pub enum Theme { Dark, Light }
pub struct Palette { pub ide_bg: Color32, pub panel_bg: Color32, /* … */ }
pub fn current() -> &'static Palette;
pub fn set_theme(t: Theme);
pub fn theme_from_str(s: &str) -> Theme;   // "light" → Light, resto → Dark

// platform.rs
pub fn settings_path() -> PathBuf;

// app.rs (privado)
struct Settings { theme: String }          // serde_json en settings.json
fn load_settings() -> Settings;
fn save_settings(s: &Settings);
```

Runner: `JobKind::Publish` → `dotnet publish -c Release <ruta>` con el
mismo `spawn` sin ventana que `JobKind::Build`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Regresión visual del tema oscuro | El oscuro son literalmente las constantes actuales; se compara antes/después |
| Componentes que usan `Color32` literales fuera de `theme` | Auditoría con grep de `from_rgb` en `crates/app/src` antes de cerrar; pasarlos a `theme::current()` |
| `settings.json` corrupto | `serde_json::from_str` con `unwrap_or_default` → Oscuro |
| Ruta de salida de `publish` no encontrada | Patrón de MSBuild + respaldo `bin/Release/<TFM>/publish` |
| Publicar con la solución sin proyecto de inicio | Comprobación previa + aviso, sin lanzar trabajo |
| `dotnet publish` muy largo | Cancelación con **Detener** (mismo árbol de procesos) |

## 6. Estrategia de pruebas y verificación

- Unitarias: `theme_from_str`, round-trip de `Settings`, selección de la
  carpeta de salida de un texto de ejemplo de MSBuild, argumentos de
  `JobKind::Publish`.
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: cambiar tema en ventana de inicio e IDE (instantáneo),
  reiniciar y comprobar persistencia, publicar `samples/HelloWorld` y
  abrir la carpeta de salida, cancelar una publicación.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/079-tema-claro-oscuro-y-publicar/tasks.md`
