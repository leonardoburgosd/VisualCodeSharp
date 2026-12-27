# Plan técnico 081 — Instaladores en GitHub Releases y fuera de Git

- **Especificación:** `specs/081-instaladores-en-github-releases/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

Se añaden dos scripts de publicación que envuelven `gh` (GitHub CLI) y
trabajan igual en Windows y Linux: leen la versión, recogen los instaladores
generados para esa versión y crean o reutilizan el release `v<versión>` con
`gh release create` y `gh release upload --clobber`.

La carpeta `installers/` se elimina del repositorio: las fuentes de
empaquetado se mueven a `packaging/` y los instaladores generados pasan a
`build/installers/`, dentro de `build/` (ignorada por Git). `updates/` no
cambia y sigue siendo la fuente de las actualizaciones automáticas.

No se toca código Rust ni el sidecar.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Usar `gh` desde scripts de publicación | Llamadas HTTP con `curl` y un token | `gh` gestiona la autenticación local, los assets y la idempotencia; no añade dependencias al proyecto y ya está instalado en el equipo del mantenedor |
| Tag `v<versión>` | Tag sin `v` | Convención habitual de GitHub Releases y lectura clara en la página de descargas |
| Subir solo los instaladores al release | Subir también los paquetes de actualización | La app lee `updates/` desde `main`; duplicar los paquetes en releases no aporta nada y duplica el almacenamiento |
| `--clobber` al subir | Fallar si el asset existe | El script se puede repetir tras regenerar un instalador |
| Fuentes en `packaging/` y salidas en `build/installers/` | Mantener `installers/` ignorada o con solo fuentes | La carpeta `installers/` deja de verse en el repositorio; `build/` ya está ignorada y los instaladores solo van al release |
| Script PowerShell y script bash separados | Un solo script | Mantiene la convención del proyecto (`package-*` y `publish-update.*` tienen una versión por sistema) |

## 3. Cambios por componente

### `scripts/publish-release.ps1` (nuevo)

- Parámetro `-Version` opcional; por defecto lee la versión de `Cargo.toml`.
- Busca `gh` en el `PATH` y en la ruta de instalación de GitHub CLI.
- Comprueba `gh auth status`; si falla, indica `gh auth login`.
- Recoge los tres instaladores candidatos que existan.
- Si no hay ninguno, lanza un error en español.
- Crea el release `v<versión>` si `gh release view` falla; si existe, lo
  reutiliza.
- Ejecuta `gh release upload <tag> <archivos...> --clobber`.
- Muestra la URL del release y la lista de assets.

### `scripts/publish-release.sh` (nuevo)

- Misma lógica en bash: `version` opcional como primer argumento; `gh` en el
  `PATH`; `gh auth status`; `gh release view`/`create`/`upload --clobber`;
  muestra la URL con `gh release view <tag> --json url --jq .url`.

### `.gitignore`

- `build/` ya ignora los instaladores generados en `build/installers/`; se
  retiran los patrones específicos de `installers/`.

### `packaging/` (índice de Git)

- `git mv` de `installers/windows/VisualCodeSharp.wxs`,
  `installers/windows/icon.ico` e `installers/linux/install.sh` a
  `packaging/windows/` y `packaging/linux/`.
- Se elimina la carpeta `installers/` y sus binarios locales.

### Documentación

- `AGENTS.md`: sección «Artefactos de entrega» con el paso
  `scripts/publish-release` y la nota de que los instaladores no van a Git.
- `docs/sdd/constitution.md`: principio 7 con el destino de cada artefacto.
- `docs/sdd/README.md`: paso 7 con `publish-release` después de subir
  `updates/` a `main`.
- `updates/README.md`: paso 5 con `publish-release` y la URL de descargas.
- `README.md`: instaladores desde Releases, estructura actualizada y flujo de
  publicación.
- `specs/README.md`: fila 081.

## 4. Contratos e interfaces

```text
scripts/publish-release.ps1 [-Version X.Y.Z]
scripts/publish-release.sh [X.Y.Z]

Tag:   v<versión>
Título: Visual Code Sharp <versión>
Assets: basename de cada instalador existente de la versión
```

No hay cambios en JSON-RPC ni en tipos Rust/C#.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| `gh` no autenticado en otro equipo | El script comprueba `gh auth status` y muestra `gh auth login` |
| Release creado sin assets por un error de subida | El script sube con `--clobber` después de crear; si falla la subida, se puede repetir sin crear otro release |
| Assets duplicados al repetir | `gh release upload --clobber` reemplaza por nombre |
| Instaladores de versiones antiguas fuera del repositorio | Siguen en el historial de Git; los nuevos releases los tendrán como assets |
| El tar.gz de Linux se confunde con el paquete de actualización | El script lee solo `build/installers/linux/`, nunca `updates/` |
| Rutas antiguas en scripts o documentación | Se actualizan `package-*`, `publish-release.*`, `README.md`, `AGENTS.md`, `docs/sdd/` y `updates/README.md`, y se comprueba con búsquedas de `installers/` |

## 6. Estrategia de pruebas y verificación

- Sintaxis: `bash -n scripts/publish-release.sh` y parseo de
  `scripts/publish-release.ps1` con el analizador de PowerShell.
- Error esperado: ejecutar ambos scripts con una versión sin instaladores y
  comprobar el mensaje y el código distinto de cero, sin crear release.
- Git: `git ls-files installers` vacío y sin carpeta `installers/`; fuentes en
  `packaging/`; `build/installers/` ignorada por `.gitignore`.
- Calidad: `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Artefactos: versión `0.27.0`, MSI, `.run`, tar.gz, paquetes de actualización
  y manifiestos de Windows y Linux.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `AGENTS.md`
- `docs/sdd/constitution.md`
- `docs/sdd/README.md`
- `updates/README.md`
- `specs/081-instaladores-en-github-releases/tasks.md`
