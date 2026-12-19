# Plan 024 — Logotipo «VCS» más pequeño con margen en la barra de menús

## Enfoque técnico

En `show_menu_bar` (`app.rs`): `logo_h` pasa de 18.0 a 11.0; se reserva un
rectángulo de `logo_w + 16` px de ancho (8 px de margen por lado) y la imagen se
pinta centrada dentro, con `logo_w` proporcional a la textura.
