# Plan 023 — Quitar el estado de Roslyn de la barra de estado

## Enfoque técnico

En `show_status_bar` (`app.rs`) eliminar el bloque que pinta el círculo de color
de `sidecar_status`, su etiqueta y el separador previo a «C#».
