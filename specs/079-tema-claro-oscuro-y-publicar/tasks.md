# Tareas 079 — Tema claro/oscuro y publicación simple de la aplicación

- **Especificación:** `specs/079-tema-claro-oscuro-y-publicar/spec.md`
- **Plan:** `specs/079-tema-claro-oscuro-y-publicar/plan.md`

## Fase 1 — Preparación

- [ ] **T001** Auditar los colores literales (`Color32::from_rgb`) fuera
      de `theme.rs`/`highlight.rs` para pasarlos a la paleta.
- [ ] **T002** Revisar el patrón de persistencia de `chat::memory`
      (escritura atómica) y `platform::config_dir`.

## Fase 2 — Implementación

- [ ] **T003** `theme.rs`: `Theme`, `Palette`, `current()`, `set_theme()`
      y la paleta **Claro** (valores de FR-001) dejando el oscuro idéntico
      al actual.
- [ ] **T004** `settings.json` (`platform::settings_path`) con carga
      inicial y guardado atómico de la preferencia de tema.
- [ ] **T005** Menú **Herramientas → Tema → Oscuro/Claro** con marca de
      la opción activa, cambio al instante en toda la UI (incluida la
      ventana de inicio) y persistencia.
- [ ] **T006** `JobKind::Publish` en `runner.rs` con `dotnet publish
      -c Release <ruta>` sin ventana de consola.
- [ ] **T007** **Compilar → Publicar solución** (`Ctrl+Shift+P`) en
      `app.rs`: comprobación de proyecto de inicio, ejecución como
      trabajo, salida en **Salida** y cancelación con **Detener**.
- [ ] **T008** Resultado: extracción de la carpeta de salida (MSBuild +
      respaldo `bin/Release/<TFM>/publish`), mensaje en **Salida** y en
      la barra de estado; errores en la Lista de errores.

## Fase 3 — Pruebas y verificación

- [ ] **T009** Pruebas unitarias: `theme_from_str`, round-trip de
      `Settings`, argumentos de `Publish`, selección de carpeta de salida
      desde texto de ejemplo.
- [ ] **T010** `cargo check --workspace --all-targets` sin errores ni
      avisos; `cargo test --workspace` en verde;
      `scripts\build.ps1 -Configuration Debug` con código 0.
- [ ] **T011** Smoke de UI: tema claro en inicio e IDE, reinicio con
      persistencia, publicar `samples/HelloWorld`, abrir la carpeta y
      cancelar una publicación.
- [ ] **T012** Actualizar `README.md` (tema, publicación, atajo) y
      `specs/README.md`.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Pendiente |
| `cargo test --workspace` | Pendiente |
| `scripts\build.ps1 -Configuration Debug` | Pendiente |
| Smoke de UI / sidecar | Pendiente |
| Instaladores y paquetes de actualización de la versión de `Cargo.toml` | Pendiente |
