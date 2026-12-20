# Plan 050 — Icono de solución `.sln` de vscode-icons

## Enfoque técnico

Obtener el SVG de
`https://api.iconify.design/vscode-icons/file-type-sln.svg` (cuatro trazados
rellenos de colores). Convertirlos a polígonos con un script temporal en Node
(curvas C/c y arcos A/a muestreados y triangulación por orejas) y guardar los
triángulos normalizados por color en `sln_icon.rs`. En `icons.rs`, sustituir el
cuerpo de `draw_solution` por el pintado de esas mallas con egui.
