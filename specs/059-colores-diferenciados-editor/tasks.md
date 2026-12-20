# Tareas 059 — Colores diferenciados de sintaxis en el editor como Visual Studio 2026

- **Especificación:** `specs/059-colores-diferenciados-editor/spec.md`
- **Plan:** `specs/059-colores-diferenciados-editor/plan.md`

## Fase 1 — Preparación

- [x] **T001** Revisar la consulta de tree-sitter y el algoritmo de solapado en
  `highlight.rs`.
- [x] **T002** Ampliar la consulta con patrones de propiedades, campos,
  invocaciones directas/genéricas, parámetros de tipo, atributos, espacios de
  nombres y receptor estático.

## Fase 2 — Implementación

- [x] **T003** Sustituir el orden de solapado por prioridad de categoría y
  longitud, con mejora para interpolaciones.
- [x] **T004** Ajustar `color_for_capture` y `priority_for_capture` a las
  categorías nuevas sin cambiar la paleta 054.
- [x] **T005** Añadir pruebas unitarias sobre un documento C# representativo.

## Fase 3 — Pruebas y verificación

- [x] **T006** Ejecutar `cargo check --workspace --all-targets`.
- [x] **T007** Ejecutar `cargo test --workspace`.
- [x] **T008** Ejecutar `scripts\build.ps1 -Configuration Debug`.
- [x] **T009** Smoke visual con un archivo C# de referencia.
- [x] **T010** Actualizar `README.md`, `specs/README.md`, estado de la
  especificación y anotar la verificación en este archivo.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo el aviso conocido de `rc.exe` ausente) |
| `cargo test --workspace` | Correcto; 24 pruebas de la app, incluidas las 3 de `highlight` |
| `scripts\build.ps1 -Configuration Debug` | Correcto (código 0) |
| Smoke visual | Correcto (ver notas) |

Notas de la verificación:

- Pruebas nuevas: `java_style_sample_has_distinct_colors` (documento C# con
  `using`, espacio de nombres de archivo, atributo, clase, constante,
  propiedad, método `async Task`, `WebApplication.CreateBuilder`,
  `builder.Services.AddControllers`, llamadas genéricas encadenadas,
  `UseCors`, `UseErrorHandlingMiddleware`, `UseHttpsRedirection`,
  `UseAuthorization`, `MapControllers`, `UseWatchDog`, lambda, cadena
  interpolada con variable y número, comentario que contiene `AddControllers`,
  operadores y puntuación) y `type_parameter_and_constructor_creation`
  (parámetro de tipo `T`, `new Box<int>(5)`, `System.Console.WriteLine`).
- Smoke visual con una copia temporal de `samples/HelloWorld` y un `Program.cs`
  con las construcciones de referencia: palabras clave en azul, `if`/`await`
  en lavanda, tipos y atributos en verde azulado (`Program`, `Task`,
  `WebApplication`, `WatchDog`, `int`), métodos y llamadas en amarillo
  (`CreateBuilder`, `AddControllers`, `AddInjectionApplication`,
  `UseCors`, `Run`, `GetEnvironmentVariable`, `ToString`), variables y
  parámetros en azul claro (`builder`, `conf`, `args`, `userName`, `app`),
  propiedades y constantes en neutro (`Services`, `Configuration`,
  `WatchPageUsername`, `WebHost`, `Max`, `Name`), espacios de nombres de
  `using` en neutro independiente del color de variable, cadena `"policy"` en
  naranja y comentario en verde. No cambiaron fondos, selección, cursor,
  diagnósticos ni el resto de la interfaz.
