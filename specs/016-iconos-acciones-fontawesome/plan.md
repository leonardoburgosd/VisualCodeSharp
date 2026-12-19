# Plan 016 — Iconos de un solo color de Font Awesome en las acciones de inicio

## Enfoque técnico

1. Descargar `fa-solid-900.ttf` y su `LICENSE.txt` de Font Awesome Free 6.7.2
   a `crates/app/assets/fonts/` y registrarlos en `theme::configure` como
   familia `fa-solid` con `include_bytes!` (sin dependencias nuevas).
2. Añadir el enum `FaIcon` y la función `icons::paint_fa` en `icons.rs`.
3. En `launch.rs`, cambiar el tipo de icono de las cinco acciones de
   `actions_panel` a `FaIcon` y pintarlos con `theme::LAUNCH_ACCENT`.

## Riesgos

- La fuente añade unos 426 KB al binario; se incrusta una sola vez.
- Si un glifo faltara, egui no muestra nada para ese icono: se usan glifos de
  Font Awesome Free Solid verificados.
