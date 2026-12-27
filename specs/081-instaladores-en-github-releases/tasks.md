# Tareas 081 — Instaladores en GitHub Releases y fuera de Git

- **Especificación:** `specs/081-instaladores-en-github-releases/spec.md`
- **Plan:** `specs/081-instaladores-en-github-releases/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `installers/`, `.gitignore`, los scripts de empaquetado y
      publicación, y la documentación (`AGENTS.md`, `docs/sdd/`, `README.md`,
      `updates/README.md`).

## Fase 2 — Implementación

- [x] **T002** `scripts/publish-release.ps1`: publicar los instaladores de la
      versión en el release `v<versión>` con `gh` (crear o reutilizar, subir
      con `--clobber`, errores claros y URL final).
- [x] **T003** `scripts/publish-release.sh`: misma lógica en bash.
- [x] **T004** Sacar los binarios generados de `installers/` del índice de Git
      (`git rm --cached`) y añadir sus patrones a `.gitignore`.
- [x] **T005** Actualizar `AGENTS.md`, `docs/sdd/constitution.md`,
      `docs/sdd/README.md`, `updates/README.md`, `README.md` y
      `specs/README.md` con el flujo nuevo.

## Fase 3 — Pruebas y verificación

- [x] **T006** Comprobar sintaxis de los dos scripts y el error de una versión
      sin instaladores (código distinto de cero, sin tocar GitHub).
- [x] **T007** Comprobar `git ls-files installers` (sin `.msi`, `.run` ni
      tar.gz; con `VisualCodeSharp.wxs`, `icon.ico` e `install.sh`) y
      `.gitignore`.
- [x] **T008** `cargo check --workspace --all-targets` sin errores ni avisos;
      `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [x] **T009** Subir la versión de `Cargo.toml`/`Cargo.lock` a `0.27.0` y
      generar instaladores y paquetes de actualización de Windows y Linux con
      sus manifiestos.
- [x] **T010** Publicar el release `v0.27.0` con `scripts/publish-release`
      después de confirmar y subir los cambios y `updates/` a `main`, y
      actualizar el campo `commit` de los manifiestos con el commit de código
      de la versión.

## Corrección — La carpeta `installers/` deja de verse en el repositorio

- [x] **T011** Mover las fuentes de empaquetado a `packaging/windows/` y
      `packaging/linux/` (`git mv`) y eliminar la carpeta `installers/`.
- [x] **T012** Actualizar `scripts/package-windows.ps1`,
      `scripts/package-linux.sh`, `scripts/publish-release.ps1` y
      `scripts/publish-release.sh` para leer fuentes de `packaging/` y generar y
      publicar desde `build/installers/`; limpiar `.gitignore`.
- [x] **T013** Actualizar `README.md`, `AGENTS.md`, `docs/sdd/`,
      `updates/README.md` y esta especificación con las rutas nuevas.

## Verificación final

| Comprobación | Resultado |
|---|---|
| Sintaxis de `publish-release.sh` y `publish-release.ps1` | OK (`bash -n` y analizador de PowerShell sin errores) |
| Error de versión sin instaladores | OK: `publish-release.sh 0.0.0` y `publish-release.ps1 -Version 0.0.0` terminan con código 1 y mensaje en español, sin crear release |
| `git ls-files installers` y `.gitignore` | OK: `git ls-files installers` vacío y sin carpeta `installers/`; `git ls-files packaging` lista `packaging/linux/install.sh`, `packaging/windows/VisualCodeSharp.wxs` y `packaging/windows/icon.ico`; `build/` está ignorada por `.gitignore` |
| `cargo check --workspace --all-targets` | OK (sin errores ni avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 92 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (código 0) |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | OK (versión `0.27.0`, 2026-12-27): `build/installers/windows/VisualCodeSharp-0.27.0-x64.msi` (13455360 bytes), `build/installers/linux/VisualCodeSharp-0.27.0-linux-x86_64.run` (19357661 bytes), `build/installers/linux/visualcodesharp-0.27.0-linux-x86_64.tar.gz` (19359370 bytes); `updates/windows-x86_64/visualcodesharp-0.27.0-windows-x86_64.zip` + manifiesto (sha256 `ac3258fe1645d53224d2f8d8eeb7c0036b0e46d040f98e7a07252d5409866d6c`, verificado) y `updates/linux-x86_64/visualcodesharp-0.27.0-linux-x86_64.tar.gz` + manifiesto (sha256 `b0880bd4b326bb2c9f6972b9077c8310c645a0ac44dae74f1b2ac04ada84f0e3`, verificado). El campo `commit` de los manifiestos apunta a `2ecdb61` (commit de código de esta versión) |
| Release en GitHub con los instaladores | OK (T010): `scripts/publish-release.ps1` creó el release `v0.27.0` («Visual Code Sharp 0.27.0») en `https://github.com/leonardoburgosd/VisualCodeSharp/releases/tag/v0.27.0` y subió `VisualCodeSharp-0.27.0-x64.msi` (13455360 bytes), `VisualCodeSharp-0.27.0-linux-x86_64.run` (19357661 bytes) y `visualcodesharp-0.27.0-linux-x86_64.tar.gz` (19359370 bytes); `gh release view` confirmó los tres assets |
