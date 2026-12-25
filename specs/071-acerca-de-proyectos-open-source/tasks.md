# Tareas 071 — Diálogo «Acerca de Visual Code Sharp»

- **Especificación:** `specs/071-acerca-de-proyectos-open-source/spec.md`
- **Plan:** `specs/071-acerca-de-proyectos-open-source/plan.md`

## Fase 1 — Implementación

- [x] **T001** Crear `crates/app/src/about.rs` con el repositorio, el autor, su
  sitio, el catálogo de proyectos Open Source y las pruebas unitarias.
- [x] **T002** Añadir `Dialog::About`, abrir el modal desde
  `UiAction::ShowAbout` y cerrarlo con `Esc`, botón de cerrar, **Cerrar** o
  clic fuera.
- [x] **T003** Construir el contenido del diálogo con icono, versión, enlaces
  clicables y la lista de proyectos.
- [x] **T004** Añadir `link_button` con cursor de mano, tooltip y apertura
  externa mediante `open_external_url`.

## Fase 2 — Documentación y versión

- [x] **T005** Subir la versión a `0.17.0` y actualizar `README.md` y
  `specs/README.md`.

## Fase 3 — Verificación y entrega

- [x] **T006** `cargo check --workspace --all-targets` sin errores ni avisos.
- [x] **T007** `cargo test --workspace` en verde.
- [x] **T008** `scripts\build.ps1 -Configuration Debug` correcto.
- [x] **T009** Smoke de UI del diálogo Acerca de con captura.
- [x] **T010** Generar los instaladores y paquetes de actualización `0.17.0` de
  Windows y Linux y anotarlos.
- [x] **T011** Actualizar el estado de la especificación, hacer commit y subir a
  GitHub (`origin/main`).

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (0 errores, 0 avisos) |
| `cargo test --workspace` | Correcto (20 pruebas en `vcs-core`, 7 en `vcs-csharp` y 49 en la app, incluida `about::tests::about_links_match_author_and_repository`) |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke de UI | Correcto: **Ayuda → Acerca de Visual Code Sharp** abre el modal con icono, versión 0.17.0, repositorio, autor, sitio web y proyectos Open Source; cierra con `Esc`, **Cerrar** y clic fuera |
| Artefactos 0.17.0 | Windows: `installers/windows/VisualCodeSharp-0.17.0-x64.msi` y `updates/windows-x86_64/visualcodesharp-0.17.0-windows-x86_64.zip` (18 364 441 bytes, SHA-256 `f9239c72…29c56eb`). Linux: `installers/linux/visualcodesharp-0.17.0-linux-x86_64.tar.gz`, `installers/linux/VisualCodeSharp-0.17.0-linux-x86_64.run` y `updates/linux-x86_64/visualcodesharp-0.17.0-linux-x86_64.tar.gz` (19 728 933 bytes, SHA-256 `ac80949b…9062a430`), compilado en Docker con .NET 10; binario ELF x86-64 verificado |
| Push a GitHub | Correcto (`origin/main`) |
