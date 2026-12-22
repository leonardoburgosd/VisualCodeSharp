# Especificación 071 — Diálogo «Acerca de Visual Code Sharp» con autor, repositorio y proyectos Open Source

- **Estado:** Verificada
- **Fecha:** 2026-12-22
- **Ámbito:** `crates/app/src/about.rs`, `crates/app/src/app.rs`, `crates/app/src/main.rs`, `README.md` y artefactos de la versión `0.17.0`
- **Relación con otras especificaciones:** completa la acción **Ayuda → Acerca de Visual Code Sharp** de la spec 056 sin cambiar el menú Ayuda ni el resto del IDE.

## 1. Contexto y problema

Al pulsar **Ayuda → Acerca de Visual Code Sharp**, la app solo escribe una línea
en el panel Salida y cambia el estado a «Visual Code Sharp». No muestra ninguna
ventana con la información del proyecto: ni el repositorio de GitHub donde se
desarrolla, ni el autor, ni otros proyectos Open Source.

El usuario quiere que esa acción abra una pequeña ventana con:

- el repositorio de GitHub desde donde se implementa la app;
- su nombre, **Leonardo Burgos Diaz**, enlazado a
  `https://www.leonardoburgos.site`;
- una lista de otros proyectos Open Source, empezando por **aliceQL**, enlazado
  a `https://github.com/leonardoburgosd/aliceql`.

## 2. Objetivos y no objetivos

### Objetivos

- Abrir un diálogo modal pequeño y limpio al pulsar **Ayuda → Acerca de Visual
  Code Sharp**, con el estilo visual del IDE.
- Mostrar nombre, versión instalada y descripción breve de la app.
- Mostrar el repositorio de GitHub como enlace externo clicable.
- Mostrar el nombre **Leonardo Burgos Diaz** y su sitio
  `https://www.leonardoburgos.site` como enlaces externos clicables.
- Mostrar una lista de otros proyectos Open Source con su nombre, descripción
  breve y enlace clicable; aliceQL debe apuntar a
  `https://github.com/leonardoburgosd/aliceql`.
- Cerrar el diálogo con el botón de cerrar, **Cerrar**, `Esc` o haciendo clic
  fuera de la ventana, sin modificar el documento ni el workspace.

### Fuera de alcance

- Consultar GitHub en vivo para listar proyectos; la lista se mantiene en el
  código para no depender de la red.
- Añadir autenticación, formularios de contacto o un centro de actualizaciones.
- Cambiar el resto de elementos del menú Ayuda o de los diálogos del IDE.
- Añadir dependencias nuevas: se reutiliza `open_external_url` y
  `platform::open_url_command`.

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver desde el IDE el repositorio oficial de
  Visual Code Sharp y abrirlo en el navegador con un clic.
- **US-2:** Como usuario quiero conocer al autor y visitar su sitio web.
- **US-3:** Como usuario quiero descubrir otros proyectos Open Source del autor,
  como aliceQL, y abrirlos en el navegador.

## 4. Requisitos funcionales

### FR-001 — Apertura del diálogo

- La acción `UiAction::ShowAbout` abre un diálogo modal (`Dialog::About`) en
  lugar de limitarse a registrar un mensaje en Salida.
- No cambia la pestaña ni la visibilidad del panel inferior.
- `Esc` cierra el diálogo.

### FR-002 — Contenido del diálogo

- Cabecera con icono de información, título «Acerca de Visual Code Sharp» y botón
  de cierre.
- Icono de la app, nombre «Visual Code Sharp», versión instalada
  (`CARGO_PKG_VERSION`) y texto «IDE ligero para C# y .NET (Rust + egui +
  Roslyn)».
- Sección «Repositorio en GitHub» con el enlace
  `https://github.com/leonardoburgosd/VisualCodeSharp`.
- Sección «Autor» con el enlace **Leonardo Burgos Diaz** apuntando a
  `https://www.leonardoburgos.site`; se muestra también la URL del sitio.
- Sección «Otros proyectos Open Source» con una lista de proyectos; cada uno
  muestra nombre, descripción breve y enlace clicable. La lista incluye:
  - **aliceQL** — Data Weaver · Database Studio (Tauri 2 + React + Rust) —
    `https://github.com/leonardoburgosd/aliceql`.
  - **Auth0rize** — Proveedor de identidades y SSO Open Source —
    `https://github.com/leonardoburgosd/auth0rize.api`.
  - **Antara** — Plataforma de música —
    `https://github.com/leonardoburgosd/antara`.
  - **Akamika** — Plataforma de educación —
    `https://github.com/leonardoburgosd/akamika`.
- Todos los enlaces usan el comando externo de la plataforma
  (`open_external_url`) y muestran cursor de mano y tooltip con la URL.

### FR-003 — Datos en un módulo propio

- `crates/app/src/about.rs` centraliza el nombre de la app, la descripción, la
  URL del repositorio, el autor, su sitio y el catálogo de proyectos Open
  Source.
- La URL del repositorio coincide con `updater::REPO_URL` sin el sufijo `.git`.
- El catálogo es fácil de ampliar añadiendo entradas a `PROJECTS`.

### FR-004 — Pruebas

- Prueba unitaria que comprueba que el repositorio coincide con el de
  actualizaciones, que el autor y su URL son los indicados, que aliceQL apunta
  a `https://github.com/leonardoburgosd/aliceql` y que todos los enlaces del
  catálogo usan `https://` y tienen nombre y descripción.

### FR-005 — Documentación, versión y artefactos

- `README.md` menciona el diálogo Acerca de y la versión `0.17.0`.
- `specs/README.md` incluye esta especificación.
- La versión del espacio de trabajo sube a `0.17.0`.
- Se generan los instaladores y paquetes de actualización `0.17.0` de Windows y
  Linux, y se suben los cambios a GitHub.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- Sin peticiones de red al abrir el diálogo.
- Textos en español y estilo coherente con el resto de modales (`dialog_frame`,
  `dialog_header`, `primary_button`/`secondary_button`).
- Compilación sin errores ni avisos y pruebas en verde.

## 6. Casos límite y manejo de errores

- **Sin navegador o comando externo falla:** el fallo al lanzar el proceso se
  ignora (igual que en el resto de enlaces externos) y el diálogo sigue
  funcionando.
- **Falta la textura del icono:** el diálogo se muestra sin icono.
- **Ventana pequeña:** el ancho del diálogo se adapta al espacio disponible sin
  salirse de la pantalla.
- **Abrir el diálogo dos veces:** se reutiliza el mismo modal; no se acumulan
  ventanas.

## 7. Criterios de aceptación de la iteración

- **AC-001:** **Ayuda → Acerca de Visual Code Sharp** abre un diálogo modal
  pequeño con el repositorio de GitHub, el autor **Leonardo Burgos Diaz**
  (enlace a `https://www.leonardoburgos.site`) y la lista de proyectos Open
  Source con aliceQL (`https://github.com/leonardoburgosd/aliceql`).
- **AC-002:** Todos los enlaces son clicables y abren la URL correspondiente con
  el comando externo de la plataforma.
- **AC-003:** El diálogo se cierra con el botón de cerrar, **Cerrar**, `Esc` o
  clic fuera, sin afectar al documento ni al workspace.
- **AC-004:** Existe una prueba unitaria del catálogo y de las URLs indicadas.
- **AC-005:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-006:** Se genera un smoke de UI que confirma visualmente el diálogo.
- **AC-007:** Se generan los artefactos `0.17.0` de Windows y Linux, se actualiza
  la documentación y la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
