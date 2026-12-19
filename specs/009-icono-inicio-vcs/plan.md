# Plan 009 — Logotipo «VCS» en la cabecera de la ventana de inicio

## Enfoque técnico

1. Copiar el canal alfa de `icon.png` (raíz) a un recurso nuevo
   `crates/app/assets/launch_logo.png` con el trazo en `#F2EEFF` para que se
   lea sobre el fondo morado de la ventana de inicio.
2. Incrustar el recurso en `main.rs` como `LAUNCH_LOGO_PNG`.
3. Cargar la textura una sola vez en `App::new` (`vcs_launch_logo`) y pasarla a
   `launch::show` en lugar del icono de la app.
4. En `top_bar`, dibujar la textura con 28 px de alto y ancho proporcional a su
   tamaño en píxeles.

## Riesgos

- El trazo original es casi del mismo tono que el fondo: se resuelve con el
  tinte claro del recurso.
- Imagen ancha en un hueco antes cuadrado: se calcula el ancho a partir de la
  proporción de la textura.
