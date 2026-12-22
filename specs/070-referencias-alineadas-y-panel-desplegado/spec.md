# Especificación 070 — Lentes alineadas con su declaración y panel de referencias desplegado

- **Estado:** Verificada
- **Fecha:** 2026-12-22
- **Ámbito:** `crates/app/src/editor.rs`, `crates/app/src/app.rs`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** corrige dos detalles de la spec 061 (CodeLens y panel de referencias) sin cambiar el protocolo con Roslyn ni el resto del editor.

## 1. Contexto y problema

En el editor, todas las lentes de referencias («N referencias») se dibujan en la
misma columna izquierda del texto. La lente de una declaración sin sangría queda
alineada con su línea, pero las lentes de declaraciones con sangría (campos,
propiedades y métodos dentro de una clase) no quedan a la altura de su línea y
parecen pertenecer a otra declaración.

Además, al hacer clic en una lente, el panel de referencias podía abrirse con el
grupo de archivos plegado, de modo que solo se veía la cabecera y la línea de la
declaración, en lugar de la lista de líneas donde aparece el símbolo.

## 2. Objetivos y no objetivos

### Objetivos

- Alinear el texto de cada lente con la columna de inicio del texto de su
  declaración (respetando la sangría de espacios y tabuladores).
- Abrir el panel de referencias con todos los grupos de archivos desplegados,
  mostrando las referencias de cada archivo.

### Fuera de alcance

- Cambiar el formato de las lentes, los textos o el protocolo de Roslyn.
- Cambiar el anclaje del panel, el plegado manual de los grupos ni
  «Contraer todo»/«Expandir todo».

## 3. Requisitos funcionales

- **FR-001:** Cada lente se dibuja en la misma columna que el primer carácter no
  blanco de su línea de declaración. Los espacios cuentan una columna y cada
  tabulador cuenta `TAB_WIDTH` (4) columnas, igual que las guías de sangría.
- **FR-002:** Las lentes de declaraciones sin sangría siguen en la primera
  columna del texto. El clic, el subrayado al pasar el ratón y la fila visual de
  la lente no cambian.
- **FR-003:** Al abrir el panel de referencias, todos los grupos empiezan
  desplegados. El usuario puede plegar un grupo con su flecha o todos con
  «Contraer todo»; «Expandir todo» los vuelve a desplegar.

## 4. Requisitos no funcionales

- Sin dependencias nuevas.
- Pruebas unitarias del cálculo de columnas de sangría con espacios, tabuladores
  y mezcla de ambos.

## 5. Criterios de aceptación

- **AC-001:** Una lente de un campo o método con sangría de 4 espacios se dibuja
  4 columnas a la derecha del inicio del área de texto; una de una clase sin
  sangría se queda en la primera columna.
- **AC-002:** Al pulsar una lente con referencias, el panel muestra los grupos
  desplegados con sus líneas de referencia, como en la imagen de referencia.
- **AC-003:** `cargo check --workspace --all-targets` y
  `cargo test -p visualcodesharp` pasan.
