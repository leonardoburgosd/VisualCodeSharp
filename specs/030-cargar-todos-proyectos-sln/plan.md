# Plan 030 — Cargar todos los proyectos de un archivo .sln

## Enfoque técnico

Separar la extracción de entradas en `sln_csproj_entries(text)` y usar
`quoted.get(2)` (ruta) en lugar de `quoted[1]` (nombre). Quitar el BOM inicial
con `strip_prefix('\u{feff}')`. `parse_sln` une cada ruta relativa a la raíz de
la solución, normaliza separadores y comprueba que el archivo exista. Añadir
una prueba unitaria con un `.sln` con carpeta de solución y tres proyectos.
