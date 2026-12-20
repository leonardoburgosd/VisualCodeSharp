# Especificación 030 — Cargar todos los proyectos de un archivo .sln

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/solution.rs`

## Contexto y requisitos

Al abrir una solución `.sln` con varios proyectos (por ejemplo
`AntaraSoft.sln`, que contiene AntaraSoft.Domain, Application, Infrastructure,
Api y UnitTests), el Explorador de soluciones solo mostraba un proyecto
(AntaraSoft.Api). El parser tomaba el campo de nombre del proyecto en lugar de
la ruta del `.csproj`, así que no encontraba los archivos y caía en la
búsqueda recursiva que devuelve solo el primero.

- **FR-001:** En cada línea `Project(...)` de un `.sln` se toma la ruta del
  `.csproj` (tercer campo entre comillas), no el nombre del proyecto.
- **FR-002:** Se ignoran carpetas de solución y entradas que no terminen en
  `.csproj`; se admite BOM UTF-8 al inicio del archivo y rutas con `\` o `/`.
- **FR-003:** Se cargan todos los proyectos presentes en el `.sln`, sin
  duplicados, manteniendo el orden del archivo.
- **FR-004:** Si un `.csproj` referenciado no existe, se omite sin afectar a
  los demás.

## Criterios de aceptación

- **AC-001:** Una prueba unitaria con un `.sln` tipo AntaraSoft (carpeta de
  solución + varios proyectos) extrae todas las rutas `.csproj`.
- **AC-002:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-003:** `specs/README.md` está actualizado.
