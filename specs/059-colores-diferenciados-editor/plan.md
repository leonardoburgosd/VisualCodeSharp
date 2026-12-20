# Plan técnico 059 — Colores diferenciados de sintaxis en el editor como Visual Studio 2026

- **Especificación:** `specs/059-colores-diferenciados-editor/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

- Se mantiene tree-sitter y la paleta de la especificación 054 (sin
  dependencias nuevas). La corrección se centra en `crates/app/src/highlight.rs`:
  1. **Prioridad explícita por categoría**: cada captura recibe una prioridad
     numérica (comentario 100, escape 96, cadena 90, número 88, operador 86,
     puntuación 84, palabra clave 78, tipo 72/76, función 68, propiedad/campo 64,
     constante 62, espacio de nombres 60, parámetro 50, variable 10). La
     resolución solapada ordena por prioridad ascendente y, dentro de la misma
     prioridad, de mayor a menor longitud; así lo específico siempre tapa a
     `@variable` y lo interior a lo exterior, sin depender del orden de la
     consulta.
  2. **Consulta ampliada**: se concatenan patrones propios a
     `HIGHLIGHTS_QUERY` para declaraciones de propiedades/campos, invocaciones
     directas y genéricas, nombres de miembro como `@property`, parámetros de
     tipo `@type.parameter`, atributos cualificados, espacios de nombres en
     `using`/`namespace` y un `@type.heuristic` para el receptor estático de un
     acceso a miembro.
  3. **Heurística documentada para receptores estáticos**: un identificador que
     es receptor de `member_access_expression` y empieza por mayúscula se
     colorea como tipo (`WebApplication`, `Environment`, `Console`). El caso de
     minúscula (`builder`, `conf`, `app`) sigue siendo variable. Es la regla de
     reserva cuando tree-sitter no conoce el símbolo.
  4. **Interpolación**: las capturas internas a un nodo `interpolation` reciben
     prioridad 93 para que la expresión interpolada se resalte por encima del
     color de la cadena, conservando el color de cadena en el texto.
- **Constructor en `new Tipo(...)`**: lo captura `(_ type: (identifier) @type)`
  de la consulta base con prioridad de tipo, por encima de variable o función.
- **Pruebas**: se añaden pruebas que construyen un `Document` con un fragmento
  C# representativo y comprueban el color final de tokens concretos (palabras
  clave, tipos, métodos encadenados, variables, propiedades, cadenas con
  interpolación, números, comentarios, operadores y espacios de nombres).

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Prioridad numérica por captura + orden estable | Confiar en el orden de la consulta | Determinista e independiente del orden y la longitud |
| Patrones extra concatenados a la consulta estándar | Sustituir la consulta completa | Se conserva la cobertura del lenguaje y se añade lo que falta |
| `@type.heuristic` por mayúscula inicial en receptores | Capa semántica de Roslyn | Resuelve los casos de la spec sin bloquear la UI ni tocar el sidecar |
| `@property` para todo nombre de miembro no invocado | Distinguir propiedades, campos y métodos con Roslyn | Evita el color de variable genérico y cumple la paleta 054 |
| Prioridad 93 dentro de `interpolation` | No resaltar expresiones interpoladas | Mantiene texto de cadena y expresiones internas diferenciadas |
| Sin cambios en `editor.rs` ni en `app.rs` | Tocar el renderizado | El contrato `HighlightState`/`HighlightRun` no cambia |

## 3. Cambios por componente

### `crates/app/src/highlight.rs`
- `Highlighter::new` compila `HIGHLIGHTS_QUERY` más `EXTRA_QUERY`.
- `priority_for_capture` y `color_for_capture` cubren las nuevas categorías
  (`type.parameter`, `type.heuristic`, `property.definition`).
- `highlight` guarda `(start, end, priority, order, color)`, aplica la mejora de
  interpolación y ordena por prioridad y longitud antes de `overlay`.
- Pruebas unitarias del documento C# completo y de las sutilezas (variable
  dentro de cadena interpolada, comentario que contiene texto de código).

### Sin cambios
- `crates/app/src/editor.rs`, `crates/app/src/app.rs`, `vcs-core`, `RoslynBridge`
  y dependencias.

## 4. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Un identificador en mayúscula que no es tipo se coloree como tipo | Solo aplica al receptor directo de un acceso a miembro; es la regla de reserva documentada |
| Un miembro de acceso no invocado (`conf.Campo`) tome color de propiedad | Es el comportamiento deseado (paleta 054 usa el mismo gris para propiedades, campos y constantes) |
| La cadena interpolada tape la expresión | Prioridad 93 para capturas dentro de `interpolation` |
| Regresiones de rendimiento | El coste es lineal: una prioridad numérica por captura y el mismo `overlay` |

## 5. Estrategia de pruebas y verificación

- Pruebas unitarias en `highlight.rs` con documento C# representativo.
- `cargo check --workspace --all-targets`, `cargo test --workspace`.
- `scripts\build.ps1 -Configuration Debug`.
- Smoke visual: abrir en la app un archivo C# con las construcciones de la spec
  y comprobar colores diferenciados.

## 6. Documentación a actualizar

- `README.md` (descripción del resaltado)
- `specs/README.md`
- `specs/059-colores-diferenciados-editor/spec.md`
- `specs/059-colores-diferenciados-editor/tasks.md`
