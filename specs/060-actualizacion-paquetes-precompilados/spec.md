# Especificación 060 — Actualización con paquetes precompilados por sistema operativo, integridad y versión

- **Estado:** Verificada
- **Fecha:** 2026-12-20
- **Ámbito:** actualización de la app (`crates/app/src/updater.rs`, `crates/app/src/app.rs`, `crates/app/src/launch.rs`, `crates/app/src/platform.rs`, `crates/app/src/runner.rs`), carpeta `updates/` en la raíz y scripts `scripts/publish-update.ps1` / `scripts/publish-update.sh`
- **Relación con otras especificaciones:** sustituye el método de descarga, compilación e instalación de la especificación 018 y la detección por commit de la especificación 058. La barra inferior «Nueva actualización» con el botón «Instalar» de 058 se mantiene.

## 1. Contexto y problema

Hoy la app detecta un commit nuevo en `main`, descarga el código fuente y lo compila en el equipo del usuario con `scripts/build.ps1` o `scripts/build.sh`. Ese método exige Rust (`cargo`), el SDK de .NET 10, un compilador de C y Git en el equipo destino, tarda minutos y falla si falta alguna herramienta. Un usuario que instaló el MSI o el paquete tar.gz normalmente no las tiene.

El usuario quiere que los binarios se compilen una sola vez y se guarden en una carpeta en la raíz del repositorio, uno por sistema operativo. La app descargará el paquete de su sistema, comprobará su integridad y lo instalará. Además, la actualización se identifica por versión y la interfaz de descarga e instalación muestra la versión en lugar del nombre del commit.

## 2. Objetivos y no objetivos

### Objetivos

- Guardar en `updates/` los paquetes binarios precompilados de la app y del sidecar Roslyn, separados por sistema operativo.
- Publicar junto a cada paquete un manifiesto con la versión, el nombre del paquete, su tamaño y su hash SHA-256.
- Detectar actualizaciones comparando la versión instalada (`CARGO_PKG_VERSION`) con la versión del manifiesto del sistema operativo.
- Descargar el paquete, comprobar su SHA-256 y extraerlo sin compilar ni pedir Rust/.NET SDK en el equipo destino.
- Instalar el ejecutable y el sidecar con copia de seguridad, conservando los datos del usuario.
- Mostrar la versión en la interfaz de actualización (confirmación, pantalla de descarga e instalación y Salida) en lugar del commit.
- Subir la versión del proyecto y documentar cómo publicar una versión nueva.

### Fuera de alcance

- Firmar los binarios, usar GitHub Releases, un servidor propio o canales beta/estables.
- Actualizar sin confirmación del usuario.
- Soportar macOS.
- Cambiar el protocolo JSON-RPC de Roslyn ni el resto de la interfaz.
- Sincronizar cambios locales del usuario hacia GitHub.

## 3. Historias de usuario

- **US-1:** Como autor de la app quiero compilar los paquetes de Windows y Linux una vez y guardarlos en `updates/` para que los usuarios no compilen nada.
- **US-2:** Como usuario quiero que la app descargue el paquete de mi sistema, compruebe que no está dañado y lo instale.
- **US-3:** Como usuario quiero ver el número de versión nuevo en el aviso de confirmación y en la pantalla de descarga e instalación, en lugar del commit.

## 4. Requisitos funcionales

### FR-001 — Carpeta `updates/` en la raíz del repositorio

- La raíz del repositorio contiene `updates/windows-x86_64/` y `updates/linux-x86_64/` (los sistemas soportados).
- Cada carpeta contiene los paquetes publicados y un archivo `manifest.json`.
- Paquete de Windows: `visualcodesharp-<versión>-windows-x86_64.zip` con `visualcodesharp.exe` y la carpeta `sidecar/` (RoslynBridge y sus dependencias win-x64).
- Paquete de Linux: `visualcodesharp-<versión>-linux-x86_64.tar.gz` con `visualcodesharp` y la carpeta `sidecar/` (RoslynBridge y sus dependencias linux-x64).
- El manifiesto tiene el formato:
  ```json
  {
    "version": "0.2.0",
    "commit": "<sha del repositorio>",
    "package": "visualcodesharp-0.2.0-windows-x86_64.zip",
    "sha256": "<64 caracteres hexadecimales>",
    "size": 12345678
  }
  ```
- La URL del manifiesto del sistema operativo actual es
  `https://raw.githubusercontent.com/leonardoburgosd/VisualCodeSharp/main/updates/<plataforma>/manifest.json`.

### FR-002 — Detección de actualización por versión

- La app obtiene su versión instalada de `CARGO_PKG_VERSION` (incrustada en el ejecutable).
- Una actualización está disponible solo si la versión del manifiesto es mayor (comparación numérica `mayor.menor.parche`) que la instalada.
- Si la versión del manifiesto es igual o menor, o la comprobación falla (sin red, sin archivo, manifiesto inválido), no se muestra el aviso; en la comprobación manual se registra el motivo en Salida.
- Si el `curl` de la API de manifiesto falla, se intenta descargar el manifiesto con un clon disperso de Git (`git clone --depth 1 --filter=blob:none --sparse --branch main`) de la carpeta `updates/<plataforma>`, para que el flujo funcione también con un repositorio privado con credenciales de Git.
- Un manifiesto es válido solo si `version` tiene tres números, `sha256` es hexadecimal de 64 caracteres y `package` es un nombre de archivo simple (sin separadores de ruta ni `..`).

### FR-003 — Descarga e integridad del paquete

- Al confirmar la instalación, la app descarga el paquete en
  `%LOCALAPPDATA%\VisualCodeSharp\updates\<versión>\` (Linux: `$XDG_DATA_HOME/VisualCodeSharp/updates/<versión>/`) desde la URL base del manifiesto.
- Si `curl` no está disponible o la descarga falla, se usa un clon disperso de Git de `updates/<plataforma>` como alternativa.
- Antes de instalar se calcula el SHA-256 del archivo descargado y se compara con `sha256` del manifiesto. Si no coincide, se borra el paquete, se conserva la versión instalada y se muestra el error.
- Si el manifiesto incluye `size` y el archivo descargado no tiene ese tamaño, se trata como verificación fallida.
- La comprobación de integridad no depende de herramientas externas de hash: se calcula en la app.

### FR-004 — Extracción e instalación sin compilar

- El paquete se extrae en `updates/<versión>/package/` con `tar -xf` (bsdtar en Windows).
- La app copia `visualcodesharp(.exe)` y la carpeta `sidecar/` del paquete a la carpeta de instalación actual.
- Antes de copiar se guarda una copia de seguridad de la versión anterior en
  `%LOCALAPPDATA%\VisualCodeSharp\backup\<fecha>\`; si una copia falla, se restaura.
- No se ejecuta `cargo`, `dotnet build`, `powershell` ni ningún script de compilación en el equipo del usuario.
- Los datos del usuario (`recent.json`) no se tocan. Al terminar bien se guarda la fecha de comprobación y la versión instalada en `update.json`.
- El reinicio se ofrece igual que antes con **Reiniciar ahora** y **Más tarde**.

### FR-005 — Interfaz con número de versión

- El aviso de la barra inferior mantiene el texto «Nueva actualización» y el botón «Instalar» de la especificación 058.
- El diálogo de confirmación indica la versión nueva («versión X.Y.Z») y explica que se descargará el paquete, se comprobará su integridad y se instalarán los binarios nuevos.
- La pantalla de descarga e instalación muestra la versión que se instala, no el nombre ni el SHA del commit.
- Los mensajes de Salida de comprobación, descarga, verificación, instalación y error usan la versión nueva o la instalada («Nueva versión disponible: vX.Y.Z», «Ya tienes la última versión (vX.Y.Z)»).
- El formato de versión visible usa el prefijo «v» donde la app ya lo usa (por ejemplo, la cabecera de la ventana de inicio) y «versión X.Y.Z» en los textos descriptivos.

### FR-006 — Scripts de publicación y versión

- `scripts/publish-update.ps1` compila la app en Release, publica el sidecar `win-x64`, crea el ZIP del paquete, calcula su SHA-256, genera `updates/windows-x86_64/manifest.json` y conserva los demás archivos de esa carpeta.
- `scripts/publish-update.sh` hace lo equivalente en Linux (`linux-x64`, `.tar.gz`).
- Ambos scripts leen la versión de `Cargo.toml`, incrustan el commit en el ejecutable con `VCS_BUILD_COMMIT`, crean las carpetas de `updates/` si faltan y usan UTF-8 sin BOM.
- La versión del espacio de trabajo sube a `0.2.0` en `Cargo.toml` y `Cargo.lock` como parte de esta iteración.
- `updates/README.md` explica qué contiene cada carpeta y cómo publicar una versión nueva.

### FR-007 — Pruebas y documentación

- Pruebas unitarias para: cálculo SHA-256 (vectores conocidos), permiso de archivo, validación de integridad (hash y tamaño), lectura y validación de manifiesto, comparación de versiones, nombre de plataforma y URL de manifiesto.
- `README.md` y `specs/README.md` describen el nuevo flujo y esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`: SHA-256 se implementa en `updater.rs`; se reutilizan `curl`, `tar`, `git`, `serde_json` y `runner.rs`.
- La comprobación se ejecuta en segundo plano y nunca bloquea la interfaz.
- Los procesos externos se lanzan con `runner.rs` (sin consola visible y con cancelación).
- Los textos visibles están en español.
- Los archivos fuente y scripts están en UTF-8 sin BOM; los scripts `.sh` usan finales de línea LF.

## 6. Casos límite y manejo de errores

- **Sin conexión o manifiesto inexistente:** no se muestra aviso; la comprobación manual lo registra en Salida.
- **Manifiesto corrupto o con versión/hash inválidos:** se ignora como si no hubiera actualización.
- **Misma versión o versión anterior en el manifiesto:** no se ofrece actualización.
- **Paquete dañado o manipulado:** el SHA-256 no coincide; se borra el paquete y se conserva la versión actual.
- **El servidor cambia mientras se actualiza:** el flujo usa el manifiesto ya leído y el paquete se valida contra su SHA-256.
- **Falta `curl`:** se usa el clon disperso de Git; si también falla, se muestra el error y se conserva la versión actual.
- **Falta `tar` o falla la extracción:** se conserva la versión actual y se muestra el error.
- **Carpeta de instalación sin permisos:** falla la copia, se restaura la copia de seguridad y se muestra el error.
- **Sistema operativo sin paquete (por ejemplo macOS):** no hay plataforma de actualización y la comprobación no muestra aviso.
- **Actualización cancelada en cualquier fase:** la versión instalada no cambia.

## 7. Criterios de aceptación de la iteración

- **AC-001:** La carpeta `updates/` contiene la estructura por sistema operativo y el paquete de Windows generado por `scripts/publish-update.ps1` con su `manifest.json` (versión, commit, paquete, tamaño y SHA-256).
- **AC-002:** La app comprueba la versión del manifiesto de su sistema, muestra la barra «Nueva actualización» solo si es mayor y **Ayuda → Buscar actualizaciones** informa de la versión en Salida.
- **AC-003:** Pulsar «Instalar» descarga el paquete, verifica SHA-256 y tamaño, extrae e instala sin ejecutar `cargo`, `dotnet build` ni scripts de compilación; un paquete con hash incorrecto se rechaza conservando la versión actual.
- **AC-004:** La confirmación y la pantalla de descarga e instalación muestran «versión X.Y.Z» y ningún texto de esas pantallas muestra el nombre del commit.
- **AC-005:** Existen pruebas unitarias de SHA-256, integridad, manifiesto y comparación de versiones.
- **AC-006:** `cargo check --workspace --all-targets` sin errores ni avisos, `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-007:** `README.md`, `updates/README.md`, `specs/README.md`, estado de la especificación y `tasks.md` están actualizados; la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
