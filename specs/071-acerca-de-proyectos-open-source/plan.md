# Plan técnico 071 — Diálogo «Acerca de Visual Code Sharp»

- **Especificación:** `specs/071-acerca-de-proyectos-open-source/spec.md`

## Enfoque

### 1. Módulo `about.rs`

Nuevo módulo `crates/app/src/about.rs` con los datos estáticos:

- `APP_NAME`, `APP_TAGLINE`, `REPOSITORY_URL`, `AUTHOR_NAME`, `AUTHOR_URL`.
- `OpenSourceProject { name, description, url }` y `PROJECTS` con aliceQL,
  Auth0rize, Antara y Akamika.
- Prueba unitaria de coherencia de URLs y presencia de aliceQL.

Se registra con `mod about;` en `main.rs`.

### 2. Diálogo modal en `app.rs`

- Añadir `Dialog::About` y su rama en `show_dialogs`.
- `UiAction::ShowAbout` pasa a asignar `self.dialog = Dialog::About` y deja de
  forzar la pestaña Salida.
- `show_about_dialog(&mut self, ctx)` usa `egui::Modal` con `dialog_frame()` y
  `dialog_header(ui, Icon::Info, ...)`, igual que el resto de diálogos.
- Contenido: icono de la app + nombre/versión/descripción, secciones
  «Repositorio en GitHub», «Autor» y «Otros proyectos Open Source».
- Helper `link_button(ui, text, url)`: etiqueta subrayada en color de enlace,
  cursor de mano, tooltip con la URL y llamada a `open_external_url(url)` al
  hacer clic.
- Cierre con `Esc`, botón de cerrar, botón **Cerrar** o clic en el fondo.

### 3. Ajustes de presentación

- Ancho del modal `480.0` como máximo, limitado al ancho disponible de la
  ventana para no salirse en tamaños pequeños.
- Se reutiliza `theme::INFO` para los enlaces y `theme::TEXT_DIM` para las
  descripciones.

### 4. Versión y artefactos

- Subir `Cargo.toml` y `Cargo.lock` a `0.17.0`.
- Ejecutar `cargo check --workspace --all-targets`, `cargo test --workspace` y
  `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: abrir el IDE, pulsar **Ayuda → Acerca de Visual Code Sharp** y
  capturar el diálogo; comprobar textos y enlaces visibles.
- Generar artefactos de Windows (`scripts\package-windows.ps1` y
  `scripts\publish-update.ps1`) y Linux (`scripts\package-linux.sh` y
  `scripts\publish-update.sh` en un entorno Linux/Docker con .NET 10).
- Actualizar `README.md`, `specs/README.md`, `tasks.md` y la documentación de
  versiones.
- Hacer commit y `git push` a `origin/main`.

## Archivos afectados

- `crates/app/src/about.rs` (nuevo)
- `crates/app/src/main.rs` (`mod about;`)
- `crates/app/src/app.rs` (`Dialog::About`, `show_about_dialog`, `link_button`,
  `UiAction::ShowAbout`)
- `Cargo.toml`, `Cargo.lock` (versión)
- `README.md`, `specs/README.md`, `specs/071-acerca-de-proyectos-open-source/`
- `installers/`, `updates/` (artefactos 0.17.0)

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Que el diálogo se recorte en ventanas pequeñas | Ancho limitado a `ui.available_width()` y texto con ajuste |
| Enlaces que abren una URL incorrecta | Constantes centralizadas y prueba unitaria de URLs |
| Afectar el documento/workspace al abrir el modal | El diálogo es no modal para el contenido subyacente (solo cubre con backdrop) y no toca `docs` ni `workspace` |
| Olvidar la versión Linux de los artefactos | Compilar en contenedor Ubuntu con .NET 10 y verificar que el binario sea ELF x86-64 |
