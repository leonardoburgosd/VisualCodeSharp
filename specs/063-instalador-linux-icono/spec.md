# Especificación 063 — Instalador ejecutable de Linux e icono en el escritorio

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/main.rs`, `crates/app/src/desktop.rs` (nuevo), `scripts/package-linux.sh`, `installers/linux/install.sh`, `README.md`
- **Relación con otras especificaciones:** amplía el empaquetado Linux de las especificaciones 051 y 060. No cambia la actualización entre versiones.

## 1. Contexto y problema

En Linux el usuario descarga `visualcodesharp-<versión>-linux-x86_64.tar.gz`, lo
descomprime y ejecuta `bin/visualcodesharp`. La ventana aparece en la barra
inferior con el icono genérico «W» del escritorio (Wayland/KDE) y no queda
ningún lanzador en el menú de aplicaciones. En Windows el MSI instala con doble
clic, crea accesos directos y muestra el icono propio.

Causas:

- La app usa `app_id` `VisualCodeSharp`, pero el lanzador instalado se llama
  `visualcodesharp.desktop` y declara `StartupWMClass=VisualCodeSharp`. Wayland
  asocia la ventana a su icono por `app_id` igual al nombre del `.desktop`; al
  no coincidir (o no existir el lanzador), el compositor muestra el icono genérico.
- El paquete solo trae `install.sh`; no hay un archivo que se pueda ejecutar con
  doble clic para instalar.

## 2. Objetivos y no objetivos

### Objetivos

- Que el binario ejecutado sin instalar cree su lanzador y su icono en el
  escritorio del usuario (`$XDG_DATA_HOME` o `~/.local/share`) para que la
  ventana muestre el icono propio y aparezca en el menú de aplicaciones.
- Que la ventana use `app_id` `visualcodesharp`, igual al nombre del `.desktop`.
- Ofrecer un instalador ejecutable con doble clic
  `VisualCodeSharp-<versión>-linux-x86_64.run` que instale por usuario en
  `~/.local` (o `--prefix`), sin contraseña y sin dependencias extra.
- Mantener el `tar.gz` y `install.sh` existentes.

### Fuera de alcance

- Paquetes nativos por distribución (`.deb`, `.rpm`, `pkg.tar.zst`).
- Instalación del runtime .NET 10 automática.
- AppImage o Flatpak.

## 3. Requisitos funcionales

### FR-001 — Identificador de ventana y lanzador

- La app llama a `ViewportBuilder::with_app_id("visualcodesharp")`.
- Todos los lanzadores `.desktop` (los de `install.sh` y `package-linux.sh`)
  usan `StartupWMClass=visualcodesharp`, `Icon=visualcodesharp`,
  `StartupNotify=true` y `Exec=<ruta> %F`.

### FR-002 — Integración automática al abrir la app

- Al iniciar en Linux, la app escribe en `$XDG_DATA_HOME/applications/visualcodesharp.desktop`
  un lanzador con `Exec=<ruta del ejecutable actual> %F` y copia el icono
  incrustado en `$XDG_DATA_HOME/icons/hicolor/256x256/apps/visualcodesharp.png`.
- Solo escribe si el archivo falta o su contenido cambió; después ejecuta
  `update-desktop-database` y `gtk-update-icon-cache` si existen, sin mostrar
  errores si fallan.
- Si no se puede obtener el ejecutable o escribir, la app sigue funcionando.

### FR-003 — Instalador ejecutable con doble clic

- `scripts/package-linux.sh` genera además
  `installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run`, un script bash
  ejecutable con el paquete comprimido incrustado.
- Al ejecutarlo (doble clic o `./VisualCodeSharp-<versión>-linux-x86_64.run`),
  extrae el paquete en una carpeta temporal, ejecuta `install.sh` con los
  argumentos recibidos (`--prefix`, etc.) y borra la carpeta temporal.
- El resultado instala el binario, el sidecar, el lanzador en el menú de
  aplicaciones y el icono de la barra de tareas.

### FR-004 — Pruebas y documentación

- Pruebas unitarias en `crates/app/src/desktop.rs` del contenido del lanzador,
  de las comillas de `Exec`, de las rutas XDG y de la escritura idempotente.
- `README.md` explica el `.run` como instalación con doble clic y la integración
  automática; `LEEME.txt` del tar se actualiza.

## 4. Criterios de aceptación

- **AC-001:** `cargo test --workspace` pasa con las pruebas de `desktop.rs`.
- **AC-002:** `installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run` existe, es ejecutable y al ejecutarlo con `--prefix <carpeta temporal>` instala `bin/visualcodesharp`, `lib/visualcodesharp/sidecar`, `share/applications/visualcodesharp.desktop` con `StartupWMClass=visualcodesharp` y el icono.
- **AC-003:** Al abrir la app en Linux, el lanzador y el icono quedan en `~/.local/share` con la ruta real del ejecutable.
- **AC-004:** Los artefactos `0.5.0` se generan y se anotan en `tasks.md`; `README.md` y `specs/README.md` están actualizados.
