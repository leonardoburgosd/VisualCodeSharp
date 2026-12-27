# Plan técnico 077 — Depuración con DAP (puntos de interrupción, inspección) y Hot Reload

- **Especificación:** `specs/077-depuracion-dap-hot-reload/spec.md`
- **Estado:** Implementada

## 1. Resumen del enfoque

Se crea el módulo `crates/app/src/debugger.rs` con un cliente **DAP**
ligero: framing `Content-Length` + JSON sobre stdio (stdin/stdout del
proceso `netcoredbg`), correlación de peticiones por `seq`/`request_seq`,
canal de eventos (`stopped`, `continued`, `terminated`, `output`) y
tipos `serde` de los mensajes usados (`initialize`, `launch`,
`setBreakpoints`, `configurationDone`, `stackTrace`, `scopes`,
`variables`, `evaluate`, `continue`, `next`, `stepIn`, `stepOut`,
`disconnect`, `hotReload`/`applyCodeChanges`).

`netcoredbg` se lanza como proceso hijo con las mismas herramientas que el
runner actual (sin ventana de consola en Windows, salida por tuberías),
pero con un manejo propio porque el protocolo es bidireccional por
peticiones. `app.rs` orquesta la sesión (guardar → compilar → lanzar →
configurar puntos → `configurationDone`) y distribuye los eventos a la UI:
resaltado de línea, panel Variables, pila de llamadas, barra de
depuración.

El editor (`editor.rs`) gana el canalón de puntos de interrupción
(dibujo + hit-testing del clic) y el resaltado de la línea detenida. La
inspección al puntero se resuelve con `evaluate` sobre el marco actual en
el momento del hover, con caché por pausa.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Cliente DAP propio con `serde_json` | Dependencia `dap-rs` | La constitución §2 pide evitar dependencias; el subconjunto DAP usado es pequeño y ya manejamos JSON-RPC |
| `netcoredbg` como único adaptador | `dbgshim`/`vsdbg`, CoreCLRdbg | `netcoredbg` es el estándar abierto multiplataforma (Windows y Linux), ya previsto en el roadmap Fase 4 |
| Proceso gestionado con tuberías propias (no `JobKind` de salida a Salida) | Runner genérico | DAP necesita leer y escribir stdio continuamente; se reutiliza la parte de creación sin ventana y de kill del runner |
| F5 = compilar + `launch` con `console` interno del adaptador | Ejecutar ya hecho y adjuntar | `launch` es el flujo documentado de DAP y evita carreras |
| Puntos por archivo en memoria (`HashMap<PathBuf, Vec<Breakpoint>>`) | Persistencia en disco | Iteración 1 por sesión (Q-001); el reenvío al adaptador es simple |
| Hover = `evaluate` con caché por pausa | Escuchar `stopped` y evaluar todo | Evaluar bajo demanda evita coste por cada identificador |
| Hot Reload vía `hotReload` con degradación informativa | Exigir soporte | `netcoredbg` puede no soportarlo en todas las versiones; no debe romper la sesión |
| Resaltado de la línea detenida en `editor.rs` | Overlays en `app.rs` | El editor ya conoce el mapeo línea↔y; recibe `debug_line: Option<(PathBuf, usize)>` |

## 3. Cambios por componente

### `crates/core`
- Sin cambios.

### `crates/csharp` / `src-dotnet/RoslynBridge`
- Sin cambios (la depuración no pasa por Roslyn).

### `crates/app/src/debugger.rs` (nuevo)

- `DapClient`: spawn de `netcoredbg`, framing, `send_request`,
  `poll_events`, `disconnect`.
- Tipos: `DapEvent { Stopped{…}, Continued{…}, Output{…}, Terminated{…} }`,
  `Scope`, `Variable`, `StackFrame`, `Breakpoint`.
- `DebuggerSession`: máquina de estados `Idle → Launching → Running →
  Stopped(linea) → Terminated`.
- `fn netcoredbg_command() -> Option<(PathBuf, Vec<String>)>` (PATH /
  `VCS_NETCOREDBG`), testeable.
- Pruebas unitarias del framing (parseo de `Content-Length`, mensajes de
  ejemplo) y de la máquina de estados.

### `crates/app/src/runner.rs`

- `spawn_debug_adapter(program, args, cwd)`: creación de proceso sin
  ventana con stdin/stdout enrreados (en Windows `CREATE_NO_WINDOW` +
  pipes; en Linux pipes), devolviendo `Child` con handles.

### `crates/app/src/editor.rs`

- Estado `breakpoints: HashSet<usize>` por documento y
  `debug_stopped_line: Option<usize>`.
- Canalón: dibujo del círculo rojo, hit-testing del clic (alterna punto) y
  clic derecho → menú **Quitar punto de interrupción**.
- Resaltado de la línea detenida (fondo naranja tenue).
- Soporte de resaltado de la línea en curso en `paint`.

### `crates/app/src/app.rs`

- Campo `debugger: Option<debugger::DebuggerSession>` + panel **Variables**
  y **Pila de llamadas** en el panel lateral/inferior (junto a Chat, con
  pestañas).
- `start_debug()`: guarda → `start_build` → al terminar con éxito lanza la
  sesión, envía `initialize`/`launch`/`setBreakpoints`/`configurationDone`.
- Manejo de eventos en `update`: `stopped` → resaltado + refresco de
  Variables/Pila + `set_status("Depurando: …")`; `terminated` → limpieza.
- Atajos nuevos: `F9` (toggle punto), `F10`, `F11`, `Shift+F11`,
  `Ctrl+Shift+F5` (detener todo); `F5` con sesión → Continuar.
- Barra de depuración (visible con sesión): Continuar / Paso sobre / Paso
  dentro / Paso fuera / Detener / Aplicar cambios.
- Menú **Depurar** ampliado (hoy solo tiene Ejecutar/Detener según
  spec 074) con las entradas nuevas.
- Menú **Ver** → **Quitar todos los puntos de interrupción**.
- Clic derecho en identificador con sesión detenida → **Agregar
  inspección** (y ayuda emergente al puntero vía `evaluate`).
- Hot Reload: `UiAction::HotReload` → petición DAP + aviso si no está
  soportado.

### Documentación y versión
- `README.md`: nueva sección «Depuración», atajos en la tabla,
  limitaciones actualizadas.
- `specs/README.md`: fila 077.
- `Cargo.toml`/`Cargo.lock`: subir versión al verificar.

## 4. Contratos e interfaces

### DAP (proceso `netcoredbg` por stdio)

Framing: `Content-Length: N\r\n\r\n{json}`.

```rust
// debugAdapterProtocol (subconjunto usado)
initialize → capabilities
launch { project, console?, stopAtEntry? } 
setBreakpoints { source, breakpoints: [{ line }] }
configurationDone
events: initialized, stopped { reason, threadId, allThreadsStopped },
        continued, output { category, output }, terminated, exited
stackTrace { threadId } → frames
scopes { frameId } → Locals/Arguments
variables { variablesReference } → variables
evaluate { expression, frameId } → result
continue / next / stepIn / stepOut / disconnect
hotReload | applyCodeChanges   // con degradación si la capability no está
```

### Tipos Rust

```rust
pub struct DapClient { /* child, seq, pending, events */ }
impl DapClient {
    pub fn start(cmd: (PathBuf, Vec<String>), cwd: &Path) -> io::Result<Self>;
    pub fn request(&mut self, command: &str, args: Value) -> u64;
    pub fn poll(&mut self) -> Vec<DapEvent>;
    pub fn disconnect(&mut self);
}
pub struct DebuggerSession { /* state, breakpoints, frames, scopes */ }
pub fn netcoredbg_command() -> Option<(PathBuf, Vec<String>)>;
```

No hay cambios en el protocolo JSON-RPC con `RoslynBridge`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| `netcoredbg` no instalado o versión sin Hot Reload | Detección previa + mensaje informativo; Hot Reload degradado |
| Bloqueo de la UI esperando DAP | Todo el I/O en hilo propio con canales; `update` solo lee eventos disponibles |
| Procesos huérfanos al cerrar | `disconnect` + kill del árbol en `Drop`/al cerrar la app |
| Puntos en líneas que cambian al editar | Recálculo/eliminación de puntos fuera de rango al reenviar |
| Falsos positivos de `evaluate` en hover (coste) | Caché por pausa + solo identificadores detectados por tree-sitter |
| Windows sin `CREATE_NO_WINDOW` en pipes | Reutilizar el patrón ya usado por `spawn_visible` |
| Compilación Debug requerida por el adaptador | `start_build(JobKind::Build, …)` con configuración actual antes del `launch` |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias en `debugger.rs`: framing (encode/decode
  `Content-Length`), correlación de respuestas, máquina de estados,
  `netcoredbg_command` con `VCS_NETCOREDBG` (usando `std::env` de test o
  inyección de función).
- Pruebas en `editor.rs`: toggle de punto por línea, dibujo y
  hit-testing del canalón (lógica pura de `gutter_hit(y) -> Option<usize>`).
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI con `netcoredbg` instalado: depurar `samples/HelloWorld`
  con dos puntos, `F10`/`F11`, pila de llamadas, inspección al puntero y
  Hot Reload (editar un `Console.WriteLine` y aplicar).

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/077-depuracion-dap-hot-reload/tasks.md`
