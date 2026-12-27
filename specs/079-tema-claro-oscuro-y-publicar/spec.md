# Especificación 079 — Tema claro/oscuro y publicación simple de la aplicación

- **Estado:** Implementada (pendiente de smoke de UI)
- **Fecha:** 2026-12-26
- **Ámbito:** `crates/app/src/{theme.rs,app.rs,platform.rs}`, `README.md`, `specs/README.md`
- **Relación con otras especificaciones:** implementa lo decidido con el usuario en la comparación con la documentación de Visual Studio («temas configurables» acotado a oscuro/claro y «publicar la aplicación» acotado a `dotnet publish` simple); el menú **Opciones del entorno** quedó fuera de alcance.

## 1. Contexto y problema

La documentación de Visual Studio describe la personalización del IDE
(cambio del tema de color desde Herramientas → Opciones) y el cierre del
flujo con «publicar la aplicación». Visual Code Sharp tiene una paleta fija
(tema oscuro morado de las specs 006/022) y solo permite compilar y
ejecutar: no hay forma de cambiar a un tema claro ni de generar la
publicación (`dotnet publish`) desde la interfaz.

## 2. Objetivos y no objetivos

### Objetivos

- **Tema:** alternar entre **Oscuro** (el actual, por defecto) y
  **Claro** desde **Herramientas → Tema**, aplicándose al instante y
  persistiéndose en la configuración de la app.
- **Publicar:** **Compilar → Publicar solución** ejecuta
  `dotnet publish -c Release` en segundo plano con salida en **Salida** y
  muestra la carpeta de salida al terminar.

### Fuera de alcance

- Más temas (Azul, Cool Breeze…) y el diálogo **Opciones del entorno**
  (decisión del usuario: quedan fuera).
- Importar/exportar/restablecer configuraciones.
- Perfiles de publicación, carpetas autocontenidas configurables,
  despliegue por FTP/Web Deploy/publicación en la nube.
- Cambiar la paleta de resaltado de sintaxis por tema (se mantiene la
  paleta de colores del editor ya existente; el tema claro recolorea
  fondos, paneles, texto y borde del editor sin tocar los colores de
  sintaxis ya diferenciados, que se mantienen legibles).

## 3. Historias de usuario

- **US-1:** Como usuario quiero cambiar a un tema claro para trabajar en
  entornos con mucha luz, sin reiniciar la app.
- **US-2:** Como usuario quiero que mi elección de tema persista al
  cerrar y abrir la app.
- **US-3:** Como usuario quiero publicar la solución con un comando para
  obtener el resultado listo para desplegar.

## 4. Requisitos funcionales

### FR-001 — Tema claro/oscuro

- **Herramientas → Tema** ofrece **Oscuro** y **Claro** con marca de la
  opción activa (check/radio).
- **Oscuro** = paleta actual sin cambios (`#1C1C1C` IDE, `#222222`
  paneles, `#181818` campos, morado `#443479`).
- **Claro** = variante clara de la misma estructura: fondo `#F5F5F7`,
  paneles `#FFFFFF`, campos `#FFFFFF` con borde `#D0D0D5`, barra de estado
  `#ECECEF`, texto principal `#1B1B1F`, texto atenuado `#5A5A63`, acento
  morado oscurecido `#443479` (legible sobre blanco), resaltado de
  selección `#D9D2FF`, bordes `#C8C8CF`. Los colores de sintaxis del
  editor se mantienen.
- El cambio se aplica **al instante** en toda la UI (ventana principal,
  ventana de inicio, diálogos, menús, explorador, editor, chat) sin
  reiniciar.
- La preferencia se guarda en la carpeta de configuración de la app
  (mismo archivo/clave que el resto de ajustes) y se lee al arrancar; si
  no existe, se usa Oscuro.
- El icono de la aplicación y las marcas no cambian (son imágenes).

### FR-002 — Publicar solución

- **Compilar → Publicar solución** (también desde la barra de
  herramientas si hay espacio, o `Ctrl+Shift+P` como atajo documentado)
  ejecuta `dotnet publish -c Release` sobre la solución/proyecto de
  inicio como trabajo en segundo plano con etiqueta «Publicar», salida en
  **Salida** y posibilidad de cancelar (`Stop`), igual que compilar.
- Al terminar con éxito muestra en **Salida** y en la barra de estado la
  carpeta de salida (`bin/Release/<TFM>/publish` del proyecto de inicio o
  la indicada por MSBuild) y ofrece **Abrir carpeta** con el botón
  existente de la fila de resultado (o mensaje con la ruta copiable).
- Los errores de publicación se muestran como errores de compilación en
  la **Lista de errores** y en **Salida**.
- Si no hay proyecto de inicio se avisa en la barra de estado.

### FR-003 — Documentación, versión y artefactos

- `README.md`: menciona el tema claro/oscuro (Herramientas → Tema) y la
  publicación (menú Compilar), y añade `Ctrl+Shift+P` a la tabla de
  atajos si se implementa.
- `specs/README.md` incluye esta especificación.
- Al verificar: subir la versión de `Cargo.toml` y generar instaladores y
  paquetes de actualización de Windows y Linux.

## 5. Requisitos no funcionales

- Sin dependencias nuevas; sin llamadas a red (publicación local).
- Los textos siguen en español y UTF-8 sin BOM; la app no bloquea la UI
  al publicar (constitución §4).
- La paleta clara se define como constantes paralelas en `theme.rs`,
  sin duplicar lógica de pintado (los componentes leen de `theme`).
- `cargo check`/`cargo test` en verde.

## 6. Casos límite y manejo de errores

- **Archivo de configuración ausente o corrupto:** se usa Oscuro y se
  regenera el archivo en el siguiente guardado.
- **Publicación con errores:** el trabajo termina con fallo; se muestran
  los errores y no se ofrece la carpeta.
- **Cambio de tema con ventana de inicio abierta:** ambos viewports se
  repintan con la nueva paleta en el mismo frame.
- **`dotnet publish` largo:** se puede cancelar con **Detener** sin
  dejar trabajos huérfanos.
- **Proyecto sin TFM o multi-TFM:** se publica con la configuración por
  defecto de MSBuild y se informa la ruta que devuelva la salida.

## 7. Criterios de aceptación de la iteración

- **AC-001:** **Herramientas → Tema** alterna Oscuro/Claro con la marca
  correcta; el cambio se ve al instante en toda la UI.
- **AC-002:** La preferencia persiste entre sesiones (reabrir la app
  mantiene el tema elegido); sin archivo → Oscuro.
- **AC-003:** El tema claro usa la paleta definida en FR-001 y el editor
  mantiene los colores de sintaxis legibles.
- **AC-004:** **Compilar → Publicar solución** ejecuta
  `dotnet publish -c Release` en segundo plano con salida en **Salida**,
  cancelación con **Detener** y resultado en Lista de errores si falla.
- **AC-005:** Al publicar con éxito se informa la carpeta de salida en
  **Salida** y en la barra de estado.
- **AC-006:** Sin proyecto de inicio, publicar avisa en la barra de
  estado y no lanza ningún trabajo.
- **AC-007:** `cargo check --workspace --all-targets` sin errores ni
  avisos, `cargo test --workspace` en verde y `scripts\build.ps1
  -Configuration Debug` con código 0.
- **AC-008:** Smoke de UI: cambiar de tema en la ventana de inicio y en
  el IDE, reiniciar para verificar persistencia, publicar
  `samples/HelloWorld` y abrir la carpeta de salida.
- **AC-009:** Documentación actualizada, artefactos de la versión
  generados y especificación marcada `Verificada`.

## 8. Preguntas abiertas

- Ninguna. Alcance fijado con el usuario: tema **solo oscuro/claro**;
  **Opciones del entorno** fuera; publicación **simple** sin perfiles.
