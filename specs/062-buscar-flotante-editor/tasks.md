# Tareas 062 — Buscador flotante del editor estilo VS Code

- **Especificación:** `specs/062-buscar-flotante-editor/spec.md`
- **Plan:** `specs/062-buscar-flotante-editor/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar `app.rs` (flujo `Dialog::Find`, `open_find_dialog`, `find_next`, `replace_next`, `replace_all`, atajos), `editor.rs` (dibujo de resaltados y `RowMap`), `theme.rs` y `Cargo.lock` (comprobar si `regex` ya está en el árbol).
- [x] **T002** Aprobar `spec.md`, `plan.md` y `tasks.md` de la iteración 062.
- [x] **T003** Añadir `Document::find_all` en `crates/core` con pruebas unitarias.

## Fase 2 — Lógica de búsqueda

- [x] **T004** Crear `crates/app/src/find.rs` con `FindOptions`, `FindWidget`, `FindScope`, `FindAction`, `FileMatches` y el estado de resultados.
- [x] **T005** Implementar coincidencias con mayúsculas, palabra completa y expresión regular (con validación y mensaje de error).
- [x] **T006** Implementar recuento «N de M», siguiente/anterior con salto circular y reemplazo con `AB` y `$1`.
- [x] **T007** Añadir pruebas unitarias de la lógica pura en `find.rs`.

## Fase 3 — Widget y editor

- [x] **T008** Dibujar el widget flotante en la esquina superior derecha del editor con `egui::Area` (fila de búsqueda, fila de reemplazo plegable, opciones `Aa`/`ab`/`.*`/`AB`, selector de ámbito y botón `×`).
- [x] **T009** Implementar el foco y la captura de teclado (`Ctrl+F`, `Ctrl+H`, `Enter`, `Shift+Enter`, `F3`, `Shift+F3`, `Esc`).
- [x] **T010** Pintar los resaltados de coincidencias en el editor respetando las filas visuales de las lentes.
- [x] **T011** Conectar las acciones de navegación, reemplazo y reemplazo total con el estado y la barra de estado.
- [x] **T012** Quitar el diálogo modal `Dialog::Find` (`show_find_dialog`) y pasar `Editar → Buscar...` y **Editar → Reemplazar...** al widget.

## Fase 4 — Búsqueda en la solución

- [x] **T013** Implementar la búsqueda en los archivos de la solución o carpeta en un hilo de trabajo con generación y límites de 2000 archivos y 5000 coincidencias.
- [x] **T014** Mostrar los resultados agrupados por archivo y abrir el archivo en la coincidencia al hacer clic.
- [x] **T015** Deshabilitar las acciones de reemplazo cuando el ámbito es la solución o carpeta.

## Fase 5 — Pruebas y documentación

- [x] **T016** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T017** Ejecutar `cargo test --workspace`.
- [x] **T018** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [ ] **T019** Smoke visual del widget (abrir, escribir, resaltados, navegar, reemplazar, cambiar de ámbito, abrir resultado y cerrar con `Esc`). No ejecutado: requiere interacción manual.
- [x] **T020** Actualizar `README.md`, la tabla de atajos, `specs/README.md` y el estado de la especificación.
- [x] **T021** Generar instaladores y paquetes precompilados de actualización con la versión de `Cargo.toml` y anotar la verificación.

- [x] **T022** Corregir el anclaje del widget: el editor expone la zona visible en pantalla (no el rectángulo del contenido que se desplaza) para que el buscador no se mueva al hacer scroll (versión 0.6.0).
- [x] **T023** Regenerar instaladores y paquetes de actualización con la versión 0.6.0.

## Corrección 0.6.0 — widget fijo al hacer scroll

El buscador se movía hacia arriba al hacer scroll porque `editor.rs` devolvía en `editor_rect` el rectángulo del contenido del `ScrollArea`, que se desplaza con el scroll. Ahora se devuelve el rectángulo visible del editor en coordenadas de pantalla (`viewport` del `ScrollArea` sumado al origen del contenido). El panel de resultados de la solución y la lista de resultados también usan esa posición fija.

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe` y avisos de `dead_code` en Linux) |
| `cargo test -p visualcodesharp` | Correcto: 44 pruebas |
| Artefactos de entrega | Ver tabla siguiente |

### Artefactos 0.6.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.6.0-x64.msi` | 13 094 912 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.6.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `32aec518cdeff496ae4aa930cf61e1eda2f92f37c5d09a8b6cf206cb32236bbf`) | 15 286 242 bytes |
| Linux | `installers/linux/visualcodesharp-0.6.0-linux-x86_64.tar.gz` y `VisualCodeSharp-0.6.0-linux-x86_64.run` | 18 920 577 y 18 922 565 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.6.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `306e13f3572a669184dbc4e3ac13bb61f41da7cd2b890fe73f642c725d76c939`) | 19 742 521 bytes |

Los manifiestos llevan el commit `89a12d0c2d99c44fd433873dce7ce9e53edd68df` (el `HEAD` anterior al cambio de versión). El `.run` de Linux se probó con `bash ... --prefix <temp>`: instala binario, sidecar, icono y lanzador. La app con el arreglo no se ejecutó en pantalla: el scroll del widget queda pendiente de comprobar por el usuario.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe`) |
| `cargo test --workspace` | Correcto: 20 pruebas en core, 7 en csharp y 40 en app (incluye 12 de `find.rs`) |
| `scripts\build.ps1 -Configuration Debug` | Correcto: código 0 |
| Smoke visual | No ejecutado: requiere interacción manual |
| Artefactos de entrega | Correcto: MSI, tar.gz de Linux, ZIP y tar.gz de actualización con manifiestos 0.4.0 |

## Artefactos 0.4.0

La versión se subió a 0.4.0 para que la actualización se muestre en instalaciones 0.3.0 (el aviso solo aparece si la versión del manifiesto es mayor que la instalada).

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.4.0-x64.msi` | 13 090 816 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.4.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `be9a6fbaf3c6274a995a648a6792b692737f7260e2f37636fb9f160189738dca`) | 15 286 248 bytes |
| Linux | `installers/linux/visualcodesharp-0.4.0-linux-x86_64.tar.gz` | 18 921 794 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.4.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `600fe7d83ec1cb6d7193cf978f39293a8cdf1f1e98caa4ed481b94226a470409`) | 19 743 613 bytes |

Los manifiestos llevan el commit `40ba9c98c95ddea8e708f578ced7c6d80225a881` (el `HEAD` anterior al cambio de versión).
