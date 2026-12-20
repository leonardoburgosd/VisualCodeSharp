# Especificación 054 — Paleta de sintaxis estilo Visual Studio 2026

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/highlight.rs`

## Contexto y requisitos

La paleta del editor usaba morado para las palabras clave (`#8B5CE8`) y
lavanda para las de control (`#A78BFA`), lejos del tema oscuro de Visual
Studio 2026. El usuario pidió revisar la paleta usada para las palabras clave
del código.

- **FR-001:** Las palabras clave normales (`using`, `public`, `class`,
  `namespace`, `static`, `async`, `var`, `new`, `using`, etc.) usan el azul de
  Visual Studio `#569CD6`.
- **FR-002:** Las palabras clave de flujo de control (`if`, `else`, `for`,
  `foreach`, `while`, `do`, `switch`, `case`, `default`, `break`, `continue`,
  `return`, `try`, `catch`, `finally`, `throw`, `goto`, `yield`, `await`,
  `when`, `lock`) usan el lavanda `#D8A0DF` del tema oscuro de Visual Studio;
  antes no se distinguían porque la consulta de tree-sitter las marca todas
  como `@keyword`.
- **FR-003:** Los tipos predefinidos (`string`, `int`, `bool`, `double`…,
  capture `type.builtin`) y los literales `true`, `false`, `null`
  (`constant.builtin`) usan el azul `#569CD6`, como en Visual Studio; los tipos
  de usuario siguen en verde azulado `#4EC9B0`.
- **FR-004:** El resto de la paleta se alinea con Visual Studio 2026: texto
  `#DCDCDC`, cadenas `#D69D85`, comentarios `#57A64A`, números `#B5CEA8`,
  funciones y métodos `#DCDCAA`, variables y parámetros `#9CDCFE`, propiedades,
  campos, constantes y espacios de nombres `#DCDCDC`, operadores y puntuación
  `#D4D4D4`, escapes `#D7BA7D` (capture `string.escape`, antes no se aplicaba),
  atributos en verde azulado.
- **FR-005:** No se cambian los fondos, el resaltado de diagnósticos ni el
  resto de la interfaz.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
