# Especificación 005 — Marca «Visual Studio Sharp», versión y icono en la ventana de inicio

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** ventana de inicio (`crates/app/src/launch.rs`, `app.rs`, recursos de `crates/app/assets`)

## 1. Contexto y problema

La cabecera de la página **Introducción** (ventana de inicio) muestra el
logotipo vectorial, el texto «Visual Studio 2026» y la etiqueta «Vista previa».
El usuario quiere que en esa pantalla la app se presente como **Visual Studio
Sharp**, muestre la versión de la compilación junto a la etiqueta de vista
previa (a la derecha) y use como icono a la izquierda la imagen
`crates/app/assets/icon.png` (la del icono de la aplicación de la especificación
004) en lugar del logotipo vectorial actual.

## 2. Objetivos y no objetivos

### Objetivos

- Mostrar «Visual Studio Sharp» como nombre en la cabecera de la ventana de inicio.
- Mostrar la versión de la compilación obtenida del propio paquete (por ejemplo
  `v0.1.0`) a la derecha, junto a «Vista previa».
- Mostrar a la izquierda de la cabecera el icono `icon.png` en lugar del
  logotipo vectorial dibujado actualmente.

### Fuera de alcance

- Renombrar la app en otras pantallas: barra de título de la ventana, menú
  «Acerca de», barra de estado, ayuda, diálogo de Git, `README.md` y
  documentación general conservan su texto actual.
- Cambiar los textos de las tarjetas de acciones, la lista de recientes o el
  banner de actualizaciones.
- Rediseñar el logotipo o generar un icono nuevo.
- Cambiar el logotipo vectorial de la barra de menús del IDE.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que la ventana de inicio muestre el nombre real
  del proyecto («Visual Studio Sharp») para distinguirlo de Visual Studio 2026.
- **US-2:** Como usuario quiero ver la versión de la compilación junto a
  «Vista previa» para saber qué build estoy usando.
- **US-3:** Como usuario quiero ver el mismo icono de la app a la izquierda del
  nombre en la ventana de inicio.

## 4. Requisitos funcionales

### FR-001 — Icono PNG a la izquierda de la cabecera

- En la cabecera de la ventana de inicio, el hueco izquierdo de 28×28 px muestra
  la imagen `crates/app/assets/icon.png` (la misma incrustada en el binario por
  la especificación 004), respetando su transparencia.
- El logotipo vectorial (`theme::draw_vs_logo`) deja de dibujarse en esa
  cabecera.
- La textura se crea una sola vez por contexto de egui y se reutiliza en cada
  repintado; no se vuelve a decodificar el PNG cada frame.
- Si el PNG no se pudiera decodificar, la cabecera sigue mostrándose sin icono
  (texto y versión correctos, sin pánico).

### FR-002 — Nombre «Visual Studio Sharp»

- Donde la cabecera mostraba «Visual Studio 2026» ahora muestra exactamente
  «Visual Studio Sharp».
- El estilo se conserva: fuente seminegrita de 15 px y color `LAUNCH_TEXT`.
- El cambio afecta solo a la cabecera de la ventana de inicio; el resto de la
  app no cambia de nombre.

### FR-003 — Versión de la compilación

- A la derecha del nombre, junto a la etiqueta «Vista previa», se muestra la
  versión de la compilación con el formato `v<mayor>.<menor>.<parche>` (por
  ejemplo `v0.1.0`).
- El valor se toma en tiempo de compilación del paquete
  (`CARGO_PKG_VERSION`, definido en `Cargo.toml`), sin cadenas duplicadas a mano.
- La versión se muestra al lado derecho de la etiqueta «Vista previa» o
  inmediatamente después de «Visual Studio Sharp», siempre antes del bloque de
  «Opciones»/«Iniciar sesión»; nunca se superpone a ellos.
- Estilo: texto pequeño (10–11 px) y color atenuado (`LAUNCH_DIM`), sin fondo.

### FR-004 — Disposición y estados

- Orden en la cabecera, de izquierda a derecha: icono PNG (28×28), nombre
  «Visual Studio Sharp», etiqueta «Vista previa» y versión `vX.Y.Z`.
- El bloque derecho existente («Iniciar sesión» y «Opciones») se mantiene igual
  y alineado a la derecha.
- Con ventanas estrechas, el bloque derecho sigue visible y el nombre/versión se
  mantienen legibles sin solaparse con él.
- El resto de la ventana de inicio (recientes, acciones, banner) no cambia de
  comportamiento.

### FR-005 — Documentación

- `README.md` refleja que la ventana de inicio muestra «Visual Studio Sharp» con
  su versión y el icono de la app.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas: se usa `eframe::icon_data::from_png_bytes` y las
  texturas de egui ya disponibles.
- No se añade trabajo de entrada/salida por frame: la decodificación del PNG y
  la carga de textura ocurren una vez.
- Todos los textos visibles están en español o son el nombre propio del producto.

## 6. Casos límite y manejo de errores

- PNG ausente o corrupto: la cabecera se dibuja sin icono; no hay pánico.
- Cambio de escala DPI o tamaño de ventana: la textura se escala al rectángulo
  de 28×28 px manteniendo la proporción.
- Ventana muy estrecha: el nombre y la versión no se superponen con «Iniciar
  sesión»/«Opciones».
- Versión con sufijos (por ejemplo `0.2.0-beta.1`): se muestra tal cual con el
  prefijo `v`.
- Cambiar la versión en `Cargo.toml` y recompilar actualiza el texto sin tocar
  código.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Smoke de UI con la ventana de inicio: la cabecera muestra a la
  izquierda el icono PNG, el texto «Visual Studio Sharp», la etiqueta «Vista
  previa» y la versión de la compilación (`v0.1.0`); no aparece «Visual Studio
  2026» en esa cabecera; «Iniciar sesión» y «Opciones» siguen alineados a la
  derecha.
- **AC-004:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
