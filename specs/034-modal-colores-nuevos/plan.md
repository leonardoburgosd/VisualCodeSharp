# Plan 034 — Colores nuevos en los modales de inicio

## Enfoque técnico

Añadir a `theme.rs` las constantes `MODAL_BG`, `MODAL_FIELD_BG`,
`MODAL_HOVER_BG`, `MODAL_SELECTED_BG`, `MODAL_BORDER`, `MODAL_BUTTON_BG`,
`MODAL_TEXT` y `MODAL_TEXT_DIM`. En `launch.rs`, sustituir en
`show_create_dialog`, `show_clone_dialog` y `field_label` los colores
`LAUNCH_PANEL`, `LAUNCH_SEARCH`, `LAUNCH_PANEL_HOVER`, `LAUNCH_BORDER`,
`LAUNCH_BUTTON`, `LAUNCH_TEXT` y `LAUNCH_DIM` por las constantes nuevas; el
`ComboBox` de plataforma se envuelve en un `ui.scope` con relleno inactivo
`MODAL_FIELD_BG` y borde `MODAL_BORDER`.
