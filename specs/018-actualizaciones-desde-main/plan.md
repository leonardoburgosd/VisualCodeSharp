# Plan técnico 018 — Actualizaciones desde la rama `main` de GitHub

- **Especificación:** `specs/018-actualizaciones-desde-main/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Nuevo módulo `crates/app/src/updater.rs` con la lógica pura de versiones y
archivos (`update.json`, comparación de commit) y las tareas de red/compilación
lanzadas como trabajos de `runner.rs`. La UI añade un aviso en la ventana de
inicio y una entrada en el menú **Ayuda**.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Detectar el último commit con la API de GitHub y `git ls-remote` como respaldo | Solo API | Evita fallar por límite de peticiones |
| Descargar el código con `git clone --depth 1 --branch main` y ZIP como respaldo | Descargar solo un binario | No hay Releases publicados; el repositorio es la fuente de verdad |
| Compilar en local con `scripts\build.ps1 -Configuration Release` | Compilación integrada en Rust | Reutiliza el proceso actual de build, sidecar incluido |
| Instalar copiando sobre la carpeta del ejecutable tras copia de seguridad | Instalador MSI | La app se distribuye como carpeta portable |
| Reiniciar lanzando de nuevo el `.exe` tras cerrar la ventana | Reemplazo en caliente | Windows bloquea el `.exe` en ejecución |
| Guardar estado en `%APPDATA%\VisualCodeSharp\update.json` | En el registro o junto al `.exe` | Misma carpeta que `recent.json`, sin permisos de administrador |

## 3. Cambios por componente

### `crates/app/src/updater.rs` (nuevo)

- Estructuras `UpdateState` (`installed_commit`, `checked_at`, `skipped_sha`),
  `UpdateCheck` (`sha`, `message`, `available`).
- Lectura y escritura atómica de `update.json`.
- Funciones para consultar `commits/main` y `git ls-remote`, normalizar el
  `sha` y comparar.
- Preparación de la descarga, compilación e instalación con copia de seguridad.
- Pruebas unitarias con `sha` y archivos temporales.

### `crates/app/src/runner.rs`

- Añadir las etapas del actualizador (consulta, descarga, compilación,
  instalación) si no encajan en los `JobKind` existentes, con streaming y
  cancelación.

### `crates/app/src/launch.rs`

- Barra de aviso de versión nueva encima de las acciones, con **Actualizar** y
  **Ahora no**.

### `crates/app/src/app.rs`

- Campos de estado del actualizador en `App`, comprobación al arrancar en la
  ventana de inicio, **Ayuda → Buscar actualizaciones**, confirmación del
  reinicio y lanzamiento del nuevo ejecutable.
- Nueva vista `View::Update` (`show_update_screen`) con dos barras de progreso
  dibujadas a mano (`progress_bar`): descarga (`update_download_progress`,
  porcentaje de `git clone --progress` o animación temporal) e instalación
  (`update_install_progress`, animación durante la compilación y 100 % al
  copiar los binarios). Botones **Cancelar actualización**, **Volver al
  inicio**, **Reiniciar ahora** y **Más tarde**.
- Antes de entrar en `View::Update`, `begin_update_install` llama a
  `close_workspace` para cerrar la solución, los proyectos y los documentos
  abiertos.

### Documentación

- `README.md` (flujo de publicación en `main` y actualización desde la app).
- `specs/README.md`.

## 4. Contratos e interfaces

No cambian JSON-RPC, `vcs-core` ni `vcs-csharp`. `runner.rs` amplía sus
trabajos con las nuevas etapas del actualizador.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Sustituir el `.exe` mientras se ejecuta | Copia de seguridad, cierre de la ventana y relanzamiento |
| Un commit en `main` rompe la compilación | No se toca la versión instalada hasta que la compilación termina bien |
| Pérdida de datos del usuario | Solo se sustituyen binarios; `%APPDATA%\VisualCodeSharp` no se toca |
| Sin `cargo` o `dotnet` en la máquina | Mensaje claro en Salida con la herramienta que falta |
| Límite de la API de GitHub | Respaldo con `git ls-remote` |

## 6. Estrategia de pruebas y verificación

- `cargo check --workspace --all-targets` y `cargo test --workspace`.
- `scripts\build.ps1 -Configuration Debug`.
- Prueba manual: subir un commit a `main`, abrir la app instalada, ver el
  aviso, actualizar, confirmar el reinicio y comprobar las nuevas funciones y
  que `recent.json` sigue intacto.
- Prueba manual de cancelación y de error de compilación.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/018-actualizaciones-desde-main/tasks.md`
