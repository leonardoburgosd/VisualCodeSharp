# Plan 020 — Icono de la barra de tareas con el logotipo «VCS»

## Enfoque técnico

Generar `crates/app/assets/icon.png` con `System.Drawing`: lienzo transparente
de 256×256, `launch_logo.png` (mismo canal alfa de `icon.png` con trazo
`#F2EEFF`) escalado con interpolación bicúbica de alta calidad a 236 px de
ancho y centrado. No hace falta cambiar código: `main.rs` ya incrusta ese
archivo en el icono de la ventana y de la barra de tareas.
