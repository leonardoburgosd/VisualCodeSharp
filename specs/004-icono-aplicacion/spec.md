# Especificación 004 — Icono de la aplicación desde `icon.png`

- **Estado:** Verificada (build.ps1 bloqueado por una instancia abierta de la app; build Rust equivalente correcto)
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app` (`main.rs`, recursos de imagen)

## 1. Contexto y problema

La ventana de VisualCodeSharp usa el icono genérico del sistema en la barra de
tareas y en la barra de título. El usuario aporta una imagen (`icon.png`, el
logotipo de Visual Studio) y quiere que sea el icono del programa.

## 2. Objetivos y no objetivos

### Objetivos

- Usar la imagen aportada como icono de la ventana y de la barra de tareas.
- Guardar la imagen en el repositorio como recurso de la app, sin depender del
  archivo adjunto del chat.

### Fuera de alcance

- Cambiar el logotipo vectorial del menú o de la ventana de inicio.
- Icono del archivo `.exe` en el Explorador de Windows (requiere un recurso
  `.ico` y herramientas de compilación adicionales).
- Iconos de la barra de tareas personalizada de la especificación 003.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que la ventana y la barra de tareas muestren el
  logotipo de Visual Studio para reconocer la app de un vistazo.

## 4. Requisitos funcionales

### FR-001 — Recurso de icono en el repositorio

- La imagen aportada se guarda como `crates/app/assets/icon.png` (PNG con
  transparencia, 256×256, recortada al logotipo sin texto de menú).
- Se versiona en el repositorio y se incrusta en el binario en tiempo de
  compilación (`include_bytes!`).

### FR-002 — Icono de ventana y barra de tareas

- Al crear la ventana, se pasa el icono a eframe
  (`ViewportBuilder::with_icon`) decodificado desde el PNG incrustado.
- El icono aparece en la barra de tareas de Windows y en los lugares donde el
  sistema usa el icono de la ventana (por ejemplo, Alt+Tab).
- Si la decodificación del PNG fallara, la app debe seguir arrancando sin icono
  personalizado (no debe entrar en pánico).

### FR-003 — Documentación

- `README.md` menciona el icono de la aplicación.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas: se usa `eframe::icon_data::from_png_bytes`, ya
  disponible en eframe.
- El recurso es pequeño (PNG de pocos KB).

## 6. Casos límite y manejo de errores

- PNG ausente o corrupto: `from_png_bytes` devuelve error; la ventana se crea
  igualmente sin icono.
- Imagen aportada con fondo oscuro o texto de menú: se recorta al logotipo y el
  fondo se vuelve transparente.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Al arrancar la app compilada, la ventana y la barra de tareas
  muestran el icono del logotipo de `crates/app/assets/icon.png`.
- **AC-004:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
