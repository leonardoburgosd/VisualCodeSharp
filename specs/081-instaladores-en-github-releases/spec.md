# Especificación 081 — Instaladores en GitHub Releases y fuera de Git

- **Estado:** Verificada
- **Fecha:** 2026-12-27
- **Ámbito:** `scripts/publish-release.ps1`, `scripts/publish-release.sh`,
  `.gitignore`, `packaging/`, `build/installers/`, `updates/README.md`,
  `README.md`, `AGENTS.md`, `docs/sdd/`
- **Relación con otras especificaciones:** complementa la publicación de
  paquetes precompilados (spec 060), el instalador MSI de Windows (spec 051) y
  el instalador ejecutable de Linux (spec 063).

## 1. Contexto y problema

Hasta ahora los instaladores (`.msi`, `.run` y el tar.gz de instalador) se
guardan en `installers/` dentro del repositorio Git. Cada versión añade unos
66 MB al historial y la carpeta ya pesa más de 1 GB. GitHub limita los archivos
normales del repositorio a 100 MB, mientras que los assets de un release
admiten hasta 2 GB y no cuentan para el tamaño del repositorio. Además, la app
no usa `installers/` para actualizarse: solo lee `updates/<plataforma>/` desde
`main`.

## 2. Objetivos y no objetivos

### Objetivos

- Publicar los instaladores de cada versión como assets de un GitHub Release
  con el tag `v<versión>`.
- Añadir al flujo de publicación un script `scripts/publish-release.ps1`
  (Windows) y `scripts/publish-release.sh` (Linux) que crea el release si no
  existe y sube o reemplaza los instaladores de la versión de `Cargo.toml`.
- Eliminar la carpeta `installers/` del repositorio: las fuentes de
  empaquetado (`VisualCodeSharp.wxs`, `icon.ico`, `install.sh`) se mueven a
  `packaging/` y los instaladores generados se guardan en `build/installers/`,
  dentro de `build/` (ignorada por Git).
- Los paquetes de actualización y sus manifiestos en `updates/` siguen en `main`
  para que la app se actualice igual que antes.

### Fuera de alcance

- Cambiar la lógica del actualizador de la app o descargar actualizaciones
  desde los assets del release.
- Publicar releases automáticamente con GitHub Actions u otro servidor de CI.
- Borrar el historial de Git ni reescribir commits anteriores: los instaladores
  de versiones pasadas siguen en el historial; a partir de esta versión dejan
  de añadirse.
- Publicar instaladores de macOS u otras arquitecturas.

## 3. Historias de usuario

- **US-1:** Como usuario quiero descargar el instalador de cada versión desde
  GitHub Releases, para tener una descarga oficial sin compilar.
- **US-2:** Como mantenedor quiero que el flujo de publicación suba los
  instaladores al release con un comando, para no repetir pasos manuales ni
  engordar el repositorio.
- **US-3:** Como mantenedor quiero que la carpeta de instaladores no aparezca
  en el repositorio y que los instaladores generados no se suban a Git por
  error.

## 4. Requisitos funcionales

### FR-001 — Script `scripts/publish-release`

- `scripts/publish-release.ps1` (Windows) y `scripts/publish-release.sh`
  (Linux) leen la versión de `Cargo.toml` o la reciben como primer argumento
  (`-Version` en PowerShell, argumento posicional en bash).
- El tag del release es `v<versión>` (por ejemplo `v0.27.0`), con título
  `Visual Code Sharp <versión>`.
- Recogen los instaladores de esa versión que existan en el equipo:
  - `build/installers/windows/VisualCodeSharp-<versión>-x64.msi`
  - `build/installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run`
  - `build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz`
- Si no existe ningún instalador de esa versión, el script termina con un
  mensaje claro y código de salida distinto de cero, sin tocar GitHub.
- Si el release `v<versión>` no existe, lo crea con notas en español que
  indican que los paquetes de actualización están en `updates/` de `main`. Si
  ya existe, lo reutiliza.
- Sube los instaladores encontrados como assets del release y reemplaza los
  assets con el mismo nombre (`--clobber`), de modo que el script se puede
  ejecutar de nuevo sin duplicar archivos.
- Al terminar muestra la URL del release y los assets subidos. No abre el
  navegador.
- Usa `gh` (GitHub CLI) como única herramienta externa; no añade
  dependencias al proyecto. Si `gh` falta o no está autenticado, termina con
  un mensaje claro que indica `gh auth login` y código distinto de cero.
- El script funciona desde Windows o Linux: cada sistema puede ejecutar el
  suyo después de generar sus instaladores y subir solo los que existan en ese
  equipo.

### FR-002 — Instaladores fuera del repositorio

- No existe la carpeta `installers/` en el repositorio ni en disco.
- Las fuentes de empaquetado se mueven a `packaging/`:
  `packaging/windows/VisualCodeSharp.wxs`, `packaging/windows/icon.ico` y
  `packaging/linux/install.sh`.
- `scripts/package-windows.ps1` y `scripts/package-linux.sh` generan los
  instaladores en `build/installers/windows/` y `build/installers/linux/`,
  dentro de `build/` (ya ignorada por `.gitignore`).
- `scripts/publish-release.ps1` y `scripts/publish-release.sh` buscan los
  instaladores en `build/installers/`.

### FR-003 — Paquetes de actualización

- `scripts/publish-update.ps1` y `scripts/publish-update.sh` no cambian y
  siguen generando `updates/<plataforma>/manifest.json` y el paquete de
  actualización, que se confirma y se sube a `main`.
- `specs/README` y la documentación reflejan que `updates/` sigue en Git, que
  los instaladores se generan en `build/installers/` y que `installers/` ya no
  existe en el repositorio.

### FR-004 — Documentación y flujo SDD

- `AGENTS.md`, `docs/sdd/constitution.md`, `docs/sdd/README.md`,
  `updates/README.md` y `README.md` describen el flujo nuevo: generar
  instaladores, subir paquetes de actualización a `main`, ejecutar
  `scripts/publish-release` y no versionar los instaladores.
- `README.md` indica la URL de descargas
  (`https://github.com/leonardoburgosd/VisualCodeSharp/releases`).
- `specs/README.md` incluye esta especificación.
- Al implementar y verificar: subir la versión de `Cargo.toml` y generar los
  instaladores y paquetes de actualización de Windows y Linux.

## 5. Requisitos no funcionales

- Textos en español y UTF-8 sin BOM.
- Sin dependencias nuevas en Rust, .NET o Node.
- Los scripts son idempotentes: repetir la publicación no crea releases ni
  assets duplicados.
- Los scripts no borran assets de otras versiones ni archivos locales.

## 6. Casos límite y manejo de errores

- **Solo hay instaladores de una plataforma:** el script sube los que existan y
  no falla por la plataforma ausente.
- **El release ya existe:** se reutiliza y se reemplazan los assets con el
  mismo nombre.
- **`gh` no instalado o sin sesión:** mensaje claro y código distinto de cero.
- **Versión sin instaladores generados:** mensaje claro y código distinto de
  cero; no se crea un release vacío.
- **Ejecución desde un directorio distinto de la raíz:** los scripts calculan
  la raíz a partir de su propia ruta.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `scripts/publish-release.ps1 -Version 0.0.0` y
  `scripts/publish-release.sh 0.0.0` fallan con un mensaje en español porque
  no hay instaladores de esa versión y no crean ningún release.
- **AC-002:** Con los instaladores de la versión generados, el script crea el
  release `v<versión>` si no existe y sube los instaladores como assets;
  repetirlo no duplica assets.
- **AC-003:** `git ls-files installers` está vacío y la carpeta `installers/`
  no existe; `git ls-files packaging` lista `VisualCodeSharp.wxs`, `icon.ico` e
  `install.sh`; `build/` está ignorada por `.gitignore`.
- **AC-004:** `scripts/publish-release.sh` y `scripts/publish-release.ps1`
  pasan la comprobación de sintaxis (`bash -n` y parseo de PowerShell).
- **AC-005:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  con código 0.
- **AC-006:** Documentación actualizada (`README.md`, `specs/README.md`,
  `AGENTS.md`, `docs/sdd/`, `updates/README.md`) y artefactos de la versión de
  `Cargo.toml` generados.

## 8. Preguntas abiertas

- Ninguna. Se elige tag `v<versión>` y se suben solo los instaladores a
  Releases; los paquetes de actualización permanecen en `updates/` de `main`.
