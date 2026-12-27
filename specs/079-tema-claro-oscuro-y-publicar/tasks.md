# Tareas 079 — Tema claro/oscuro y publicación simple de la aplicación

- **Especificación:** `specs/079-tema-claro-oscuro-y-publicar/spec.md`
- **Plan:** `specs/079-tema-claro-oscuro-y-publicar/plan.md`

## Fase 1 — Preparación

- [x] **T001** Auditar los colores literales (`Color32::from_rgb`) fuera
      de `theme.rs`/`highlight.rs` para pasarlos a la paleta.
- [x] **T002** Revisar el patrón de persistencia de `chat::memory`
      (escritura atómica) y `platform::config_dir`.

## Fase 2 — Implementación

- [x] **T003** `theme.rs`: `Theme`, `Palette`, `current()`, `set_theme()`
      y la paleta **Claro** (valores de FR-001) dejando el oscuro idéntico
      al actual.
- [x] **T004** `settings.json` (`platform::settings_path`) con carga
      inicial y guardado atómico de la preferencia de tema.
- [x] **T005** Menú **Herramientas → Tema → Oscuro/Claro** con marca de
      la opción activa, cambio al instante en toda la UI (incluida la
      ventana de inicio) y persistencia.
- [x] **T006** `JobKind::Publish` en `runner.rs` con `dotnet publish
      -c Release <ruta>` sin ventana de consola.
- [x] **T007** **Compilar → Publicar solución** (`Ctrl+Shift+P`) en
      `app.rs`: comprobación de proyecto de inicio, ejecución como
      trabajo, salida en **Salida** y cancelación con **Detener**.
- [x] **T008** Resultado: extracción de la carpeta de salida (MSBuild +
      respaldo `bin/Release/<TFM>/publish`), mensaje en **Salida** y en
      la barra de estado; errores en la Lista de errores.

## Fase 3 — Pruebas y verificación

- [x] **T009** Pruebas unitarias: `theme_from_str`, round-trip de
      `Settings`, argumentos de `Publish`, selección de carpeta de salida
      desde texto de ejemplo.
- [x] **T010** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T011** Smoke de UI: tema claro en inicio e IDE, reinicio con
      persistencia, publicar `samples/HelloWorld`, abrir la carpeta y
      cancelar una publicación.
- [x] **T012** Actualizar `README.md` (tema, publicación, atajo) y
      `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | OK (sin errores ni avisos) |
| `cargo test --workspace` | OK (20 `vcs-core` + 7 `vcs-csharp` + 90 `visualcodesharp`, 0 fallos) |
| `scripts\build.ps1 -Configuration Debug` | OK (código 0) |
| Smoke de UI / sidecar | Pendiente (T011): smoke manual de UI |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | OK (versión `0.25.0`, 2026-12-27): `installers/windows/VisualCodeSharp-0.25.0-x64.msi` (13455360 bytes), `updates/windows-x86_64/visualcodesharp-0.25.0-windows-x86_64.zip` + manifiesto (sha256 `e2b5e092adfb62e442dc2b013a8ef7c5dd25cd173a2336f8c91e241b6e5ad4ea`); `installers/linux/visualcodesharp-0.25.0-linux-x86_64.tar.gz`, `installers/linux/VisualCodeSharp-0.25.0-linux-x86_64.run`, `updates/linux-x86_64/visualcodesharp-0.25.0-linux-x86_64.tar.gz` + manifiesto (sha256 `aec8415ac017a992bab10cb36c9c42ee807b66eb3f86b3afe58593ac1a2e7db3`). SHA-256 de ambos paquetes verificado contra su manifiesto; el tar.gz Linux contiene `visualcodesharp` y `sidecar/`. El campo `commit` de los manifiestos apunta a `8b0b595` (HEAD antes de commitear la spec 079) |
