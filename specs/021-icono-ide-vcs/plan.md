# Plan 021 — Logotipo «VCS» en la barra de menús del IDE

## Enfoque técnico

En `show_menu_bar` (`app.rs`), calcular el ancho del hueco del logotipo a partir
de la proporción de `self.launch_logo` con 18 px de alto y pintar la imagen con
`ui.painter().image(...)`. Si no hay textura, se conserva `Icon::VSLogo`.
