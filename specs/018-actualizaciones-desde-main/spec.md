# Especificación 018 — Actualizaciones desde la rama `main` de GitHub

- **Estado:** Implementada (pendiente de prueba manual de actualización)
- **Fecha:** 2026-12-19
- **Ámbito:** actualización de la app instalada desde
  `https://github.com/leonardoburgosd/VisualCodeSharp` (rama `main`),
  `crates/app/src/` (nuevo módulo de actualizaciones), `launch.rs`, `app.rs`,
  `runner.rs`, `scripts/`

## 1. Contexto y problema

El desarrollo se hace en la rama `main` del repositorio de GitHub
(`origin = https://github.com/leonardoburgosd/VisualCodeSharp.git`). Hoy la app
instalada (`target\...\visualcodesharp.exe` y el sidecar Roslyn) no sabe que
hay cambios nuevos: no consulta el repositorio ni permite descargar y aplicar
una versión más reciente sin volver a compilar y copiar a mano.

El usuario quiere poder subir cambios a `main` y que el proyecto instalado los
detecte, los baje y añada las nuevas funciones.

## 2. Objetivos y no objetivos

### Objetivos

- Detectar si la rama `main` del repositorio tiene cambios posteriores a la
  versión instalada.
- Avisar al usuario desde la ventana de inicio y desde el menú **Ayuda**, sin
  bloquear la interfaz.
- Descargar esos cambios, compilar una versión nueva y sustituir la instalada
  conservando los datos del usuario (recientes y configuración).
- Pedir confirmación antes de instalar y permitir aplazar la actualización.
- Si el proceso falla, conservar la versión actual y mostrar el motivo.

### Fuera de alcance

- Publicar en GitHub Releases, firmar binarios o tener un servidor propio.
- Actualizar el proyecto automáticamente sin confirmación del usuario.
- Sincronizar cambios locales del usuario hacia GitHub (eso ya lo hace el menú
  Git con `commit`/`push`).
- Cambiar el protocolo JSON-RPC de Roslyn.
- Canales beta/estables separados: solo se usa la rama `main`.

## 3. Historias de usuario

- **US-1:** Como desarrollador quiero subir cambios a `main` en GitHub y que la
  app instalada me avise de que hay una versión nueva.
- **US-2:** Como usuario quiero descargar e instalar esa versión desde la app
  con un clic, sin perder mis soluciones recientes.
- **US-3:** Como usuario quiero ver qué cambió y poder cancelar o posponer la
  actualización.

## 4. Requisitos funcionales

### FR-001 — Identificación de la versión instalada

- La app guarda en `%APPDATA%\VisualCodeSharp\update.json` el commit de
  `main` que corresponde a la versión instalada (`installed_commit`), junto con
  la fecha de la última comprobación.
- Al instalar la app por primera vez (o si el archivo no existe) se toma como
  versión base el commit actual de `main` solo si coincide con la versión del
  paquete (`CARGO_PKG_VERSION`); si no, se trata como «desconocida» y la
  primera comprobación pedirá confirmación antes de instalar.

### FR-002 — Detección de cambios en `main`

- Al abrir la ventana de inicio y al pulsar **Ayuda → Buscar actualizaciones**,
  la app consulta el último commit de `main` en GitHub:
  `GET https://api.github.com/repos/leonardoburgosd/VisualCodeSharp/commits/main`
  (solo `sha` y mensaje) o, si no hay red para la API, `git ls-remote origin
  refs/heads/main`.
- La consulta se hace en segundo plano con tiempo límite de 10 s; nunca bloquea
  la interfaz. Si falla (sin red, límite de la API, error de Git), se registra
  en el panel Salida y no se muestra aviso de error en la ventana de inicio.
- Si el `sha` remoto es distinto de `installed_commit`, hay actualización
  disponible; se muestra el aviso con la hora y el título del último commit.

### FR-003 — Aviso y acción del usuario

- La ventana de inicio muestra una barra discreta encima de las acciones:
  «Hay una versión nueva en GitHub» con los botones **Actualizar** y
  **Ahora no**.
- **Ayuda → Buscar actualizaciones** muestra en el panel Salida el resultado
  («Ya tienes la última versión» o «Nueva versión disponible: `<mensaje>`»).
- **Actualizar** pide confirmación y, si se acepta, inicia el proceso de
  descarga e instalación. **Ahora no** oculta el aviso hasta el siguiente
  arranque; `installed_commit` no cambia.

### FR-004 — Descarga del código de `main`

- El código se descarga al commit remoto en
  `%LOCALAPPDATA%\VisualCodeSharp\updates\<sha>\` usando `git`:
  `git clone --depth 1 --branch main https://github.com/leonardoburgosd/VisualCodeSharp.git`
  o descargando el ZIP del commit
  `https://github.com/leonardoburgosd/VisualCodeSharp/archive/<sha>.zip` si
  `git` no está disponible.
- Se comprueba que la descarga corresponde al `sha` detectado; si no, se
  descarta y se avisa.

### FR-005 — Compilación e instalación

- En la carpeta descargada se ejecuta `scripts\build.ps1 -Configuration Release`
  con el mismo `dotnet` y la misma configuración que usa el proyecto
  (`VCS_DOTNET`, `PATHS` de MSYS2, etc.).
- Los archivos generados (`visualcodesharp.exe`, `RoslynBridge.dll` y sus
  dependencias, y los scripts necesarios) se copian a la carpeta de instalación
  de la app (`directorio del .exe actual`, o `target\release` si se ejecuta
  desde el repositorio).
- Antes de copiar se guarda una copia de seguridad de la versión anterior en
  `%LOCALAPPDATA%\VisualCodeSharp\backup\<fecha>\`. Si la copia falla o el
  proceso se interrumpe, se restaura la copia de seguridad.
- Los datos del usuario (`%APPDATA%\VisualCodeSharp\recent.json` y
  `update.json`) no se tocan hasta que la instalación termina bien.
- El proceso de descarga y compilación se ejecuta con `runner.rs`, con
  streaming al panel Salida y botón **Cancelar**.

### FR-006 — Reinicio y confirmación

- Al terminar la instalación se escribe `installed_commit = <sha>` en
  `update.json` y se pide reiniciar la app: la ventana actual se cierra y se
  lanza de nuevo el ejecutable instalado.
- El reinicio se ofrece al final de la pantalla de actualización (FR-009) con
  **Reiniciar ahora** y **Más tarde**.
- Si el usuario cancela antes de reiniciar, la versión nueva queda instalada y
  se aplicará en el siguiente arranque; el aviso no vuelve a aparecer para ese
  `sha`.

### FR-009 — Pantalla de descarga y actualización

- Al confirmar **Actualizar**, la app cambia a una vista propia de
  actualización (`View::Update`), distinta de la ventana de inicio y del IDE,
  con su barra de título y fondo `#222222`.
- La pantalla muestra dos barras de progreso independientes:
  1. **Descargando actualización**: avanza con el porcentaje de descarga de
     `git` (`--progress`) y, si no hay porcentaje, con una animación estimada;
     llega al 100 % al empezar la compilación.
  2. **Instalando actualización**: permanece a la espera durante la descarga,
     avanza durante la compilación e instalación de archivos y llega al 100 %
     al terminar.
- Cada barra muestra texto de estado y porcentaje, y la pantalla indica el
  commit que se está instalando.
- Mientras la actualización está en curso hay un botón **Cancelar
  actualización**.
- Si la actualización falla o se cancela, la pantalla muestra el motivo y un
  botón **Volver al inicio**; la versión instalada no cambia.
- Al terminar correctamente, la misma pantalla muestra **Reiniciar ahora** y
  **Más tarde**.

### FR-010 — Cierre de proyectos durante la actualización

- Al pulsar **Actualizar** y confirmar, la app cierra la solución, los
  proyectos y los documentos abiertos (como «Cerrar solución») antes de
  entrar en la pantalla de actualización.
- Mientras la pantalla de actualización esté visible no hay ningún proyecto
  abierto y no se puede trabajar en el IDE; al reiniciar (o al volver a la
  ventana de inicio si se cancela o falla) no queda ningún proyecto cargado.
- Las rutas recientes se conservan.

### FR-007 — Errores y requisitos previos

- Si faltan `git`, `dotnet`, `cargo` o el compilador de C necesario, se indica
  en el panel Salida qué herramienta falta y cómo instalarla; la app sigue
  funcionando igual.
- Si la compilación falla, la app actual no cambia, se muestra el final del
  error en Salida y `installed_commit` no se modifica.
- Si hay una actualización en curso, los botones se deshabilitan y no se puede
  lanzar una segunda.

### FR-008 — Pruebas y documentación

- Pruebas unitarias para: comparación de `sha`, lectura/escritura de
  `update.json`, detección de actualización disponible y estado de error.
- El repositorio incluye en `README.md` cómo publicar cambios en `main` y cómo
  la app los detecta.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`: se usa `std::process::Command`,
  `serde_json` y `runner.rs` ya presentes.
- La comprobación de actualizaciones tarda menos de 1 s con red y nunca bloquea
  el hilo de UI; todo el proceso de descarga/compilación es en segundo plano.
- Los textos visibles están en español.
- El uso de red es solo de lectura sobre el repositorio público; no se envían
  credenciales ni datos del usuario.

## 6. Casos límite y manejo de errores

- Sin conexión o GitHub no responde: mensaje en Salida, sin aviso en la ventana
  de inicio.
- Límite de peticiones de la API de GitHub: se usa `git ls-remote` como
  alternativa.
- `main` no cambió respecto a `installed_commit`: no se muestra aviso.
- Ejecución desde el propio repositorio con cambios locales sin confirmar: no
  se sobrescribe el código fuente; solo se instala en la carpeta de salida.
- App instalada en una carpeta protegida (sin permisos de escritura): se avisa
  del error al copiar y se conserva la versión anterior.
- Commit nuevo en `main` que no compila: se conserva la versión actual y se
  muestra el error.
- Varias ventanas de la app abiertas: el archivo `update.json` se escribe de
  forma atómica (archivo temporal + renombrado).

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde, incluidas las pruebas de FR-008.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Con un commit nuevo en `main`, la ventana de inicio muestra el
  aviso de versión nueva y **Ayuda → Buscar actualizaciones** muestra el commit
  detectado.
- **AC-004:** Al pulsar **Actualizar** y confirmar, se cierra cualquier
  proyecto abierto, se muestra la pantalla propia de actualización con las dos
  barras de progreso, se descarga `main`, se compila, se instala la nueva
  versión, se conserva `recent.json` y la app se reinicia con las nuevas
  funciones.
- **AC-005:** Si se cancela o falla la compilación, la app actual sigue
  funcionando y `installed_commit` no cambia.
- **AC-006:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
