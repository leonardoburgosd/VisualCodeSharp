# Especificación 059 — Colores diferenciados de sintaxis en el editor como Visual Studio 2026

- **Estado:** Verificada
- **Fecha:** 2026-12-20
- **Ámbito:** resaltado de sintaxis C# del editor
  (`crates/app/src/highlight.rs`, integración en `crates/app/src/app.rs` y
  `crates/app/src/editor.rs` si fuera necesario)
- **Relación con otras especificaciones:** corrige la aplicación efectiva de la
  paleta definida en la especificación 054
  (`054-paleta-sintaxis-visual-studio-2026`) y amplía la clasificación de
  identificadores para que se vea como Visual Studio 2026.

## 1. Contexto y problema

Al abrir el mismo archivo C# del mismo proyecto se observa una gran
uniformidad de color en Visual Code Sharp (imagen 1) frente a Visual Studio
2026 (imagen 2). En la captura actual casi todo el código aparece en el mismo
tono azul claro: palabras clave, espacios de nombres, tipos, variables,
propiedades y llamadas a métodos se ven muy parecidos. Solo las cadenas y
algunos signos destacan. En Visual Studio 2026 se distinguen claramente, entre
otros:

- palabras clave reservadas en azul;
- tipos y tipos predefinidos con su color propio;
- métodos, funciones y llamadas en otro color;
- variables y parámetros en azul claro;
- propiedades, campos y constantes en su tono correspondiente;
- cadenas, números, comentarios, operadores y puntuación con colores
  diferenciados.

La causa principal está en `crates/app/src/highlight.rs`:

1. La consulta de tree-sitter incluye `(identifier) @variable`, que captura
   **todos** los identificadores del código.
2. Aunque existen capturas más específicas (`@type`, `@function`, `@property`,
   `@module`, `@constant`, etc.) para el mismo texto, la resolución de capturas
   solapadas se basa en la longitud del rango y en el orden de captura, no en
   la especificidad de la categoría. El resultado efectivo es que el color
   genérico de variable tapa o sustituye a clasificaciones más concretas.
3. Faltan reglas contextuales para identificar correctamente tipos usados en
   expresiones (`WebApplication`, `Environment`), métodos encadenados
   (`.AddPresentation(...)`, `.UseCors(...)`), propiedades y miembros
   (`builder.Services`, `conf.WatchPageUsername`), segmentos de `using`,
   argumentos/parámetros, constructores, etc.

El usuario quiere que el editor muestre el mismo código con colores
diferenciados equivalentes a Visual Studio 2026 para reconocer de un vistazo
métodos, funciones, palabras reservadas, tipos, variables y demás elementos.

## 2. Objetivos y no objetivos

### Objetivos

- Corregir la prioridad de capturas para que una clasificación específica
  siempre prevalezca sobre la genérica `@variable`.
- Ampliar la clasificación de tokens C# para cubrir los casos de la imagen de
  referencia y construcciones habituales.
- Aplicar de forma efectiva la paleta de Visual Studio 2026 ya definida en la
  especificación 054, con colores claramente distinguibles entre categorías.
- Mantener el resaltado local e inmediato con tree-sitter, sin esperar a Roslyn
  ni bloquear el hilo de UI.
- No cambiar fondos, selección, cursor, números de línea ni diagnósticos.

### Fuera de alcance

- Cambiar el tema general de la interfaz o los fondos del editor.
- Implementar resaltado semántico completo basado en Roslyn en esta iteración,
  salvo que el plan lo justifique para los casos que tree-sitter no pueda
  distinguir.
- Añadir resaltado para lenguajes distintos de C# (Razor, XAML, JSON, etc.
  mantienen su comportamiento actual).
- Añadir dependencias nuevas en `Cargo.toml`.
- Cambiar el formato de texto, las fuentes o la disposición del editor.

## 3. Historias de usuario

- **US-1:** Como usuario quiero distinguir de inmediato palabras clave, tipos,
  métodos, variables y cadenas al leer código C# como en Visual Studio 2026.
- **US-2:** Como usuario quiero que un método llamado dentro de una cadena de
  llamadas (`builder.Services.AddControllers()`) se vea como método y no como
  variable o texto genérico.
- **US-3:** Como usuario quiero que la paleta se aplique de forma consistente
  en todo el archivo, sin que una regla genérica tape a una más específica.

## 4. Requisitos funcionales

### FR-001 — Prioridad determinista de capturas

- Cada captura de tree-sitter se asigna a una categoría de sintaxis con una
  prioridad de especificidad explícita.
- Las categorías específicas (`keyword`, `type`, `function`, `constructor`,
  `property`, `constant`, `namespace`, `attribute`, `string`, `comment`,
  `number`, etc.) deben prevalecer sobre la categoría genérica `variable`
  cuando ambas cubran el mismo texto.
- La resolución de colores solapados no debe depender del orden de iteración
  de la consulta ni de la longitud del texto: a igual rango gana la categoría
  más específica; si dos capturas específicas compiten, se usa un orden de
  prioridad documentado y determinista.
- Las capturas interiores siguen prevaleciendo sobre las exteriores cuando
  corresponden a una categoría más específica (por ejemplo, un escape dentro
  de una cadena o una palabra clave dentro de una construcción mayor).
- `@variable` actúa únicamente como color de respaldo para identificadores que
  no hayan sido clasificados en otra categoría.
- Deben existir pruebas unitarias que procesen código C# real y comprueben el
  color final de cada token, no solo la función `color_for_capture`.

### FR-002 — Palabras clave y tipos predefinidos

- Las palabras clave reservadas (`using`, `var`, `public`, `class`,
  `namespace`, `static`, `async`, `new`, `this`, `base`, `typeof`, `as`, `is`,
  `out`, `ref`, `in`, `params`, etc.) se muestran en azul `#569CD6`.
- Las palabras clave de flujo de control (`if`, `else`, `for`, `foreach`,
  `while`, `do`, `switch`, `case`, `default`, `break`, `continue`, `return`,
  `try`, `catch`, `finally`, `throw`, `goto`, `yield`, `await`, `when`, `lock`)
  se muestran en lavanda `#D8A0DF`, coherente con la especificación 054.
- Los tipos predefinidos (`string`, `int`, `bool`, `double`, `var` como tipo
  implícito, etc.) y los literales `true`, `false`, `null` se muestran en azul
  `#569CD6`.
- Los modificadores y palabras clave contextuales no deben caer en el color de
  variable.

### FR-003 — Tipos, espacios de nombres y atributos

- Los nombres de tipos de usuario en declaraciones (`class`, `struct`,
  `interface`, `record`, `enum`, `delegate`), tipos de parámetros, tipos de
  retorno, bases, argumentos de tipo genérico, conversiones (`as`, `is`,
  casts), `typeof`, creación de objetos con `new` y nombres de constructores se
  muestran en verde azulado `#4EC9B0`.
- Los identificadores que representan tipos en expresiones de acceso estático
  (por ejemplo `WebApplication` en `WebApplication.CreateBuilder`,
  `Environment` en `Environment.GetEnvironmentVariable`) deben clasificarse
  como tipo cuando la sintaxis o el contexto lo permitan, y no como variable.
- Los segmentos de una directiva `using` y los nombres de espacios de nombres o
  módulos se muestran con el color de espacio de nombres de la paleta
  (`#DCDCDC` o el tono neutro definido en la especificación 054), nunca con el
  color de variable.
- Los atributos se muestran en verde azulado `#4EC9B0`.
- Los parámetros de tipo genérico se muestran en verde azulado `#4EC9B0`.

### FR-004 — Métodos, funciones y llamadas

- Las declaraciones de métodos, funciones locales y constructores, así como
  los nombres de invocaciones directas y de miembro, se muestran en amarillo
  `#DCDCAA`.
- Se incluyen expresiones encadenadas y llamadas sobre resultado de otra
  llamada, como:
  - `builder.Services.AddControllers()`;
  - `builder.Services.AddInjectionApplication(configuration, builder.WebHost)`;
  - `.AddPresentation(configuration)`, `.AddInjectionInfrastructure(...)`,
    `.AddInjectionPCloudService(...)`, `.AddInjectionGoogleService(...)`;
  - `app.UseCors(...)`, `app.UseErrorHandlingMiddleware()`,
    `app.UseHttpsRedirection()`, `app.UseAuthorization()`,
    `app.MapControllers()`, `app.UseWatchDog(...)`, `app.Run()`;
  - `configuration["watchDog:userName"]!.ToString()`;
  - `Environment.GetEnvironmentVariable(...)`.
- Las llamadas a métodos deben reconocerse aunque el receptor sea una variable,
  una propiedad, una llamada previa o un tipo estático.
- Los nombres de constructores en `new Tipo(...)` se muestran como tipo
  (`#4EC9B0`), sin quedar tapados por el color de función ni de variable.

### FR-005 — Variables, parámetros, propiedades, campos y constantes

- Las variables locales, parámetros, campos locales de bucle y parámetros de
  lambda (`args`, `builder`, `configuration`, `app`, `userName`, `password`,
  `conf`) se muestran en azul claro `#9CDCFE`.
- Las propiedades, campos y constantes usan los colores de la especificación
  054 (`#DCDCDC` para propiedades/campos/constantes, salvo que el plan ajuste
  un tono para mejorar la diferenciación sin salir de la paleta de Visual
  Studio 2026).
- Los miembros de enum, miembros de objeto (`conf.WatchPageUsername`,
  `conf.WatchPagePassword`, `conf.Blacklist`) y accesos a propiedades
  (`builder.Configuration`, `builder.Services`, `builder.WebHost`,
  `app.Environment`) deben recibir una categoría específica y no confundirse
  con variables locales.
- Los parámetros de método (`args`, `configuration`, `userName`, `password`)
  y parámetros de lambda (`conf`) se distinguen como parámetros cuando la
  categoría esté disponible.

### FR-006 — Cadenas, números, comentarios, operadores y puntuación

- Las cadenas (incluidas cadenas interpoladas, verbatim y raw) se muestran en
  naranja `#D69D85`; los escapes en `#D7BA7D`.
- Los caracteres y literales numéricos se muestran en verde claro `#B5CEA8`.
- Los comentarios de línea y bloque se muestran en verde `#57A64A` y
  prevalecen sobre cualquier captura interna.
- Operadores (`=`, `=>`, `==`, `!=`, `??`, etc.) y puntuación
  (`(`, `)`, `{`, `}`, `[`, `]`, `;`, `.`, `,`) se muestran en gris claro
  `#D4D4D4`, diferenciados del texto base `#DCDCDC` cuando corresponda.
- Los literales de cadena, los comentarios y los números no deben teñirse con
  colores de identificador aunque contengan texto que parezca un identificador.

### FR-007 — Cobertura y consistencia en C#

- La mejora debe aplicarse a todo el archivo C# y a los casos habituales:
  directivas `using`, espacios de nombres con ámbito de archivo o bloque,
  clases/estructuras/interfaces/records, métodos y funciones locales,
  propiedades, campos, constantes, enum, genéricos, lambdas, expresiones
  encadenadas, cadenas interpoladas, comentarios y código incompleto mientras
  se escribe.
- El color final debe ser determinista para un mismo texto y no cambiar entre
  repintados, aperturas del archivo o ediciones no relacionadas.
- La caché de resaltado (`highlight_key`) debe invalidarse y recalcularse
  correctamente al abrir, cambiar de pestaña o editar, manteniendo el
  rendimiento actual sin bloquear la UI.
- El texto base sin clasificar usa `#DCDCDC` y no debe quedar teñido con el
  color de variable por defecto.

### FR-008 — Integración con el editor y pruebas

- El editor debe consumir los rangos de color corregidos sin cambios de
  comportamiento en cursor, selección, resaltado de línea actual, guías de
  sangría, diagnósticos, autocompletado ni scroll.
- Añadir pruebas unitarias que construyan un documento con un fragmento C#
  representativo (similar al de las imágenes) y verifiquen que:
  - las palabras clave, tipos, métodos, variables, propiedades, cadenas,
    números y comentarios tienen colores distintos y esperados;
  - `AddControllers`, `CreateBuilder`, `UseCors`, `Run`, etc. reciben color de
    función;
  - `WebApplication`, `Environment`, `WatchDog` y tipos declarados reciben
    color de tipo;
  - `builder`, `configuration`, `app`, `userName`, `password` reciben color de
    variable/parámetro;
  - `@variable` no sobrescribe ninguna de las categorías anteriores.
- Verificar visualmente el mismo archivo del proyecto en la app y comparar con
  la imagen de Visual Studio 2026.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`; se mantiene tree-sitter y la
  infraestructura actual.
- El resaltado sigue siendo local e inmediato al editar; no debe esperar
  respuesta de Roslyn ni introducir bloqueos perceptibles.
- La paleta y las reglas quedan documentadas en comentarios del módulo de
  resaltado y alineadas con la especificación 054.
- Los textos visibles y la documentación están en español.
- Los archivos fuente se mantienen en UTF-8 sin BOM y con finales de línea
  consistentes.

## 6. Casos límite y manejo de errores

- **Captura genérica y específica sobre el mismo token:** prevalece la
  específica independientemente del orden de la consulta.
- **Tokens dentro de cadenas, comentarios o literales:** no se recolorean como
  identificadores, palabras clave o funciones.
- **Llamadas encadenadas con saltos de línea** (como `.AddPresentation(...)`
  en varias líneas): todas las llamadas reciben color de método.
- **Receptores estáticos y de instancia:** `WebApplication.CreateBuilder` y
  `builder.Build` deben distinguir tipo y método; si tree-sitter no puede
  determinarlo con certeza, se aplica una regla contextual documentada y
  coherente.
- **Interpolación de cadenas:** el texto de la cadena conserva su color y las
  expresiones internas se resaltan sin romper el resto de la línea.
- **Código incompleto o con errores de sintaxis:** tree-sitter sigue
  produciendo un árbol parcial; no se deben perder los colores ya calculados ni
  provocar pánicos.
- **Archivos muy grandes:** el cálculo de capturas y la resolución de
  prioridades mantienen un coste razonable y no bloquean el hilo de UI.
- **Cambio de archivo o tema:** no quedan colores obsoletos de la caché de
  resaltado.

## 7. Criterios de aceptación de la iteración

- **AC-001:** En el archivo de referencia se distinguen visualmente palabras
  clave, tipos, métodos/funciones, variables/parámetros, propiedades,
  cadenas, números, comentarios y puntuación, con la paleta de Visual Studio
  2026 de la especificación 054.
- **AC-002:** `AddControllers`, `CreateBuilder`, `AddInjectionApplication`,
  `AddPresentation`, `AddInjectionInfrastructure`, `AddInjectionPCloudService`,
  `AddInjectionGoogleService`, `UseCors`, `UseErrorHandlingMiddleware`,
  `UseHttpsRedirection`, `UseAuthorization`, `MapControllers`, `UseWatchDog`,
  `Run`, `GetEnvironmentVariable` y `ToString` se muestran como métodos
  (`#DCDCAA`), no como variables.
- **AC-003:** `WebApplication`, `Environment`, `WatchDog`, los tipos
  declarados y los tipos de parámetros/retorno se muestran como tipos
  (`#4EC9B0`), no como variables.
- **AC-004:** `using`, `var`, `if`, `string`, `return`, etc. se muestran con
  los colores de palabra clave/tipo predefinido definidos en la
  especificación 054; `builder`, `configuration`, `app`, `userName`,
  `password` y `conf` se muestran como variables/parámetros (`#9CDCFE`).
- **AC-005:** Las cadenas, números, comentarios, operadores y puntuación
  conservan sus colores diferenciados y no son tapados por capturas genéricas.
- **AC-006:** Las pruebas unitarias nuevas de resaltado pasan, y
  `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-007:** Se verificó visualmente en la app con el archivo de referencia y
  no se alteraron fondos, selección, cursor, diagnósticos ni el resto de la
  interfaz.
- **AC-008:** `README.md`, `specs/README.md` y las tareas están actualizados y
  la especificación queda como `Verificada` tras anotar la verificación.

## 8. Preguntas abiertas

- Confirmar si basta con la mejora de clasificación con tree-sitter y reglas
  contextuales (sin cambios en Roslyn) o si se desea además una capa de tokens
  semánticos de Roslyn para distinguir con total exactitud propiedades,
  campos y miembros de objeto. Propuesta inicial: resolver la uniformidad y
  las categorías principales con tree-sitter y dejar la capa semántica de
  Roslyn fuera de esta iteración salvo que la verificación visual lo requiera.
- Confirmar el color de los espacios de nombres en `using`: la especificación
  054 los define neutros (`#DCDCDC`), mientras que en la imagen de Visual
  Studio 2026 se aprecian tonos verdosos/azulados. Propuesta inicial:
  mantener la paleta de la especificación 054 y asegurar que no se confundan
  con variables.
