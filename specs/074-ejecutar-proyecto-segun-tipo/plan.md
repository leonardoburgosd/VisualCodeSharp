# Plan técnico 074 — Ejecución con F5 según el tipo de proyecto

- **Especificación:** `specs/074-ejecutar-proyecto-segun-tipo/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se crea el módulo `crates/app/src/run.rs` con la lógica pura (modo de
ejecución, lectura de `launchSettings.json`, detección de documentación de API,
análisis de la salida «Now listening on» y elección de URL). `app.rs` usa esa
lógica en `spawn_run_job` para elegir entre consola visible, servidor web con
apertura del navegador o aplicación de escritorio. `runner.rs` añade
`spawn_visible` para procesos que necesitan una consola o terminal propia.

El navegador se abre desde el bucle de la UI cuando llega la dirección de
escucha, con un pequeño retardo para reunir HTTP y HTTPS, usando
`open_external_url` ya existente.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Módulo `run.rs` con funciones puras | Todo en `app.rs` | Permite pruebas unitarias sin UI y mantiene `app.rs` más legible |
| Consola con `cmd.exe /k` + `CREATE_NEW_CONSOLE` | `CREATE_NEW_CONSOLE` directo sobre el exe | La ventana permanece abierta al terminar el programa y permite escribir en la entrada |
| `Runner::spawn_visible` con salida heredada | Capturar salida con tuberías | Una consola interactiva necesita los flujos reales del terminal; el proceso se sigue pudiendo detener por PID |
| Ejecutable relativo `bin/<Config>/<TFM>/<Nombre>.exe` | Buscar en todo `bin` | Ruta determinista del build de .NET; si falta se usa `dotnet run --no-build` |
| Direcciones de escucha leídas de la salida de `dotnet run` | Usar solo `launchSettings.json` | Refleja el puerto real y funciona sin `launchSettings`; `applicationUrl` queda como respaldo |
| Preferir `http://` sobre `https://` | Abrir la primera línea | Evita el aviso de certificado de desarrollo |
| Documentación: `launchUrl` → Swagger → Scalar → OpenAPI → `/` | Abrir siempre la raíz | La raíz de una API suele devolver 404; la documentación es la página útil |
| Retardo de 350 ms tras la primera línea de escucha | Abrir al instante | Kestrel imprime HTTPS y HTTP seguidos; así se elige HTTP |
| Respaldo a los 2,5 s con `applicationUrl` | Sin respaldo | Cubre apps que no imprimen la dirección de escucha |

## 3. Cambios por componente

### `crates/app/src/run.rs` (nuevo)

- `RunMode { Console, Web, Desktop }` y `run_mode(&ProjectInfo)`.
- `LaunchTarget`, `parse_launch_settings(text)`, `read_launch_target(project)`.
- `docs_path(project)` y `web_browser_path(project)`.
- `listening_url(line)`, `pick_base_url(urls)`, `join_url(base, path)`.
- `relative_executable(project, config)`.
- `RunBrowser` con `start`, `observe_listening`, `due_in` y `target_url`.
- Pruebas unitarias de todas ellas.

### `crates/app/src/main.rs`

- `mod run;`.

### `crates/app/src/runner.rs`

- Nuevo `Runner::spawn_visible(kind, label, program, args, cwd, envs)`:
  `CREATE_NEW_CONSOLE` en Windows, flujos heredados, sin lectores de salida y
  con el mismo seguimiento de trabajos (`Started`/`Finished`, `stop`).

### `crates/app/src/app.rs`

- Campo `run_browser: Option<run::RunBrowser>`.
- `spawn_run_job`:
  - `RunMode::Console`: en Windows busca el ejecutable relativo y lanza
    `cmd.exe /k <ruta>` con `spawn_visible`; en Linux prueba emuladores de
    terminal; si no, usa `dotnet run --no-build`.
  - `RunMode::Web`: prepara `RunBrowser` con `web_browser_path` y
    `applicationUrl` de respaldo; ejecuta `dotnet run --no-build`.
  - `RunMode::Desktop`: ejecuta `dotnet run --no-build` como hasta ahora y lo
    registra en Salida.
- `handle_job_output`: en `JobKind::Run` analiza las líneas de escucha con
  `run::listening_url` y las pasa a `RunBrowser::observe_listening`.
- `poll_run_browser(ctx)`: llamado en `update`; abre la URL con
  `open_external_url` cuando vence el plazo, registra el mensaje y programa
  repintado mientras haya un plazo pendiente.
- `handle_job_finished` (Run) y `stop_run`: limpian `run_browser`.

### Documentación y versión

- `README.md`: describir la ejecución según el tipo de proyecto.
- `specs/README.md`: añadir la fila 074.
- `Cargo.toml` y `Cargo.lock`: subir a `0.19.0`.

## 4. Contratos e interfaces

```rust
pub enum RunMode { Console, Web, Desktop }
pub fn run_mode(project: &ProjectInfo) -> RunMode;

pub fn listening_url(line: &str) -> Option<String>;
pub fn pick_base_url(urls: &[String]) -> Option<String>;
pub fn join_url(base: &str, path: &str) -> String;

pub struct LaunchTarget { pub application_url: Option<String>, pub launch_url: Option<String> }
pub fn parse_launch_settings(text: &str) -> LaunchTarget;
pub fn web_browser_path(project: &ProjectInfo) -> String;
pub fn docs_path(project: &ProjectInfo) -> Option<String>;

pub struct RunBrowser { /* path, fallback, candidates, due, opened */ }
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| La consola se cierra al terminar el programa | `cmd.exe /k` mantiene la ventana abierta |
| Shift+F5 no cierra la consola | El proceso se registra en `Runner` con su PID y `stop_kind(Run)` lo mata con `taskkill /T /F` |
| Se abre HTTPS con certificado no confiable | Preferir `http://` y esperar 350 ms a reunir direcciones |
| La API .NET 10 no tiene Swagger UI | Detectar `MapOpenApi` y abrir `/openapi/v1.json`; respetar `launchUrl` si existe |
| `launchSettings.json` con BOM | Quitar el BOM antes de `serde_json` |
| El navegador se abre dos veces | Indicador `opened` en `RunBrowser` y limpieza al terminar |
| El proceso de escritorio abre consola | Se mantiene `CREATE_NO_WINDOW` para `dotnet run` |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `run.rs` para todos los modos, análisis y elección de
  URL, y detección de documentación con archivos temporales.
- `cargo check --workspace --all-targets`, `cargo test --workspace` y
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI en Windows: F5 en un proyecto de consola abre una ventana de
  consola nueva y Shift+F5 la cierra; F5 en una API abre el navegador en la
  documentación; revisar el registro en Salida.
- Generar artefactos `0.19.0` de Windows y Linux y verificar los manifiestos.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/074-ejecutar-proyecto-segun-tipo/tasks.md`
