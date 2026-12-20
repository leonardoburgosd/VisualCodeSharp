# Plan 036 — Pantalla vacía del IDE con solo el icono

## Enfoque técnico

Cargar `crate::APP_ICON_PNG` como textura `vcs_app_icon` en `App::new` y
guardarla en el campo `app_icon`. Sustituir el cuerpo de `show_empty_state`
por el pintado de esa textura centrada en `ui.max_rect()` con lado 96 px
(ajustado al espacio disponible) y respaldo `Icon::VSLogo` vectorial. El
código anterior se conserva renombrado como `show_empty_state_legacy` con
`#[allow(dead_code)]` para no romper referencias ni generar avisos.
