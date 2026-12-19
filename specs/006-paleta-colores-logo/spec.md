# Especificación 006 — Paleta de la app basada en los colores del logotipo

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** tema visual (`crates/app/src/theme.rs`, `crates/app/src/highlight.rs` y estilos de la UI)

## 1. Contexto y problema

La app usa hoy una interfaz gris oscura neutra (estilo Visual Studio 2026) con
acentos morados sueltos. El usuario quiere que la app use los colores de su
logotipo (`crates/app/assets/icon.png`), tomando el color oscuro del logo como
color principal. El logotipo está formado por morados (oscuro a claro), un azul
y un turquesa/verde menta en el centro.

## 2. Objetivos y no objetivos

### Objetivos

- Definir la paleta de la app a partir de los colores del logotipo.
- Usar el morado oscuro del logo (`#443479`) como color principal de la
  identidad: fondos, superficies seleccionadas, bordes y acentos oscuros.
- Aplicar la paleta a la ventana de inicio, el IDE, los paneles, diálogos, la
  barra de estado y el resaltado de sintaxis.
- Mantener la legibilidad (texto con contraste suficiente) y el significado de
  los colores semánticos (error, aviso, correcto, información).

### Fuera de alcance

- Tema claro, temas configurables por el usuario o selector de temas.
- Cambiar el logotipo, los iconos o las fuentes.
- Rediseño de la disposición de paneles o de la barra de título personalizada
  (spec 003).
- Cambiar las reglas de resaltado (qué token es qué); solo se ajustan colores.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que la app se vea coherente con su logotipo para
  reconocerla como Visual Studio Sharp.
- **US-2:** Como usuario quiero que el morado oscuro del logotipo sea el color
  principal para que la interfaz tenga identidad propia sin perder el aspecto
  oscuro de un IDE.
- **US-3:** Como usuario quiero que mensajes de error, avisos y diagnóstico sigan
  siendo fáciles de distinguir y leer sobre el nuevo fondo.

## 4. Requisitos funcionales

### FR-001 — Paleta de origen del logotipo

Los colores se toman de `crates/app/assets/icon.png` (extraídos de la imagen):

| Rol | Hex | Uso |
|---|---|---|
| Principal oscuro (base del logo) | `#443479` | Identidad principal: selección, superficies destacadas, bordes de foco |
| Oscuro secundario | `#513B95` | Selección fuerte, botones primarios, realce |
| Morado medio | `#6D4BD6` | Acento principal (controles activos, foco, enlaces de acción) |
| Morado claro | `#8B5CE8` | Hover de acento, resaltado de sintaxis (palabras clave/control) |
| Azul | `#61A4FF` | Información, enlaces, variables de sintaxis |
| Turquesa/menta | `#4EC9B0` | Tipos, estados correctos y acentos secundarios |

### FR-002 — Morado oscuro como color principal y fondos derivados

Los fondos de la app se derivan del principal oscuro `#443479` (misma familia
de tono, luminosidad baja) y sustituyen a los grises neutros actuales:

| Constante | Hex nuevo | Uso |
|---|---|---|
| `IDE_BG` / `EDITOR_BG` | `#1C1830` / `#1D1931` | Fondo del área de edición |
| `PANEL_BG` | `#221D3A` | Explorador, paneles laterales e inferior |
| `CHROME_BG` | `#201B37` | Barra de herramientas/marco |
| `TOOLBAR_BG` / `MENU_BG` | `#1E1934` / `#1E1934` | Barra de herramientas y menú |
| `STATUS_BG` | `#181428` | Barra de estado |
| `TAB_ACTIVE_BG` / `TAB_INACTIVE_BG` | `#262046` / `#1B1632` | Pestañas |
| `LAUNCH_BG` / `LAUNCH_BG_DEEP` | `#231D3D` / `#1A152F` | Ventana de inicio |
| `LAUNCH_BANNER` | `#1A152F` | Banner de actualizaciones |

### FR-003 — Superficies interactivas y bordes

| Constante | Hex nuevo | Uso |
|---|---|---|
| `SELECTED` | `#443479` | Fila/elemento seleccionado (principal oscuro) |
| `SELECTED_STRONG` | `#513B95` | Selección enfocada o activa |
| `HOVER` | `#352C5C` | Hover de listas, menús, botones y pestañas |
| `BORDER` | `#3E3468` | Bordes de paneles y controles |
| `BORDER_SOFT` | `#2E2752` | Separadores suaves |
| `LAUNCH_PANEL` | `#2A2348` | Tarjetas y paneles de inicio |
| `LAUNCH_PANEL_HOVER` | `#372E5E` | Hover de tarjetas |
| `LAUNCH_SEARCH` | `#2D2652` | Campo de búsqueda de inicio |
| `LAUNCH_BORDER` | `#41376E` | Bordes de inicio |
| `LAUNCH_BUTTON` / `LAUNCH_BUTTON_HOVER` | `#4B3F82` / `#5C4A9E` | Botones de inicio |
| `EDITOR_CURRENT_LINE` | `#272149` | Línea actual del editor |

### FR-004 — Texto y contraste

- Texto principal claro con tinte lila suave: `TEXT = #E8E4F5`,
  `TEXT_BRIGHT = #FAF8FF`, `TEXT_DIM = #B8B0D8`, `TEXT_FAINT = #8C84B0`.
- `LAUNCH_TEXT = #F7F4FF`, `LAUNCH_DIM = #BDB6D8`,
  `LAUNCH_ACCENT = #C9B8FF`.
- `EDITOR_GUTTER_TEXT = #8A82AE`, `EDITOR_GUTTER_TEXT_ACTIVE = #D8D2F0`,
  `EDITOR_CARET = #D8D2F0`.
- El texto normal (`TEXT`, `TEXT_DIM`) debe tener una relación de contraste de al
  menos 4,5:1 frente a su fondo (`IDE_BG`, `PANEL_BG`, `EDITOR_BG`, `MENU_BG`,
  `LAUNCH_BG`). `TEXT_FAINT` se usa solo en elementos secundarios/deshabilitados.
- El texto del elemento seleccionado (`SELECTED #443479`) debe seguir siendo
  legible (contraste ≥ 4,5:1 con `TEXT`/`TEXT_BRIGHT`).

### FR-005 — Acentos y foco

- `ACCENT = #6D4BD6` (acento principal), hover/enfoque más claro `#8B5CE8` o
  `LAUNCH_ACCENT #C9B8FF` en la ventana de inicio.
- Foco del teclado y bordes activos usan el acento o el morado claro, sin
  depender solo del color para indicar estado (se conserva el cambio de fondo
  o subrayado existente).
- `INFO = #61A4FF`, `ACCENT_BLUE = #61A4FF`, `ACCENT_GREEN = #4EC9B0`,
  `SUCCESS = #6CCB5F` (se mantiene el verde de éxito existente para no confundir
  con tipos).

### FR-006 — Colores semánticos

- `ERROR = #F15B5B`, `WARNING = #E5B73B` y `SUCCESS = #6CCB5F` se mantienen
  (rojo, ámbar y verde) para que errores y avisos se distingan de la identidad
  morada.
- El fondo de error/aviso en listas y banners usa variantes oscuras de la
  familia del logo (`WARN_BANNER_BG = #3A2E55`, `WARN_BANNER_BORDER = #5C4A85`,
  `WARN_BANNER_TEXT = #EAD9A8`).
- El texto de errores y avisos mantiene contraste ≥ 4,5:1 sobre su fondo.

### FR-007 — Resaltado de sintaxis en el editor

- Se ajustan los colores de `crates/app/src/highlight.rs` para usar la paleta:
  - Palabras clave: `#8B5CE8`; control: `#A78BFA`.
  - Tipos: `#4EC9B0`; variables: `#61A4FF`; constantes: `#7FB8FF`.
  - Texto normal: `#E2DEF0`; operadores/puntuación: `#B3ACC9`.
  - Cadenas, números, comentarios y documentación conservan su familia actual
    (naranja/verde/amarillo) y se verifican sobre el nuevo fondo `#1D1931`.
- Ningún color de sintaxis baja de un contraste de 3:1 sobre `#1D1931`.

### FR-008 — Cobertura de la interfaz

- La paleta aplica a ambos modos: ventana de inicio (Introducción, tarjetas,
  banner, diálogos de crear/clonar) y ventana principal (menú, barra de
  herramientas, explorador, pestañas, editor, barra de estado, paneles
  inferiores y todos los diálogos y mensajes).
- No quedan colores grises neutros antiguos en superficies visibles de la UI
  (por ejemplo `#18181A`, `#1B1B1E`, `#1E1E22`, `#3A3546`), salvo en iconos o
  imágenes del sistema.
- El logotipo de la app y los iconos de color (archivo C#, carpeta, Git) no se
  modifican, salvo que se integren visualmente sin cambios de forma.

### FR-009 — Documentación

- `README.md` menciona la paleta basada en el logotipo.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas.
- Los colores se definen una sola vez en `theme.rs` como constantes; el resto
  de la UI debe usar esas constantes (no literales nuevos dispersos).
- Sin impacto medible en el rendimiento: son constantes de color.
- Accesibilidad: contraste comprobado de los pares texto/fondo mencionados.

## 6. Casos límite y manejo de errores

- Texto deshabilitado (`TEXT_FAINT`) sobre `HOVER` o `SELECTED`: se aclara si no
  llega a 3:1 o se usa solo para elementos no críticos.
- Log de Salida con colores por tipo de mensaje (`SUCCESS`, `ERROR`, `WARNING`,
  `INFO`, `TEXT_DIM`): todos legibles sobre el fondo del panel `#1D1930`.
- Selección de texto del editor (`EDITOR_SELECTION`): lavanda semitransparente
  sobre `#1D1931` que contraste con el texto sin tapar la sintaxis.
- Diálogo modal y fondo atenuado: el velo oscuro sigue diferenciando el diálogo
  del fondo.
- Errores y avisos no usan el morado de acento para no perder su significado.
- La ventana de inicio y el IDE mantienen el mismo aspecto de familia aunque
  usen constantes distintas (`LAUNCH_*` frente al resto).

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Smoke de UI con capturas de la ventana de inicio y de la ventana
  principal: fondos en la familia del morado oscuro del logo, selección con
  `#443479`, acentos `#6D4BD6`/`#8B5CE8`, texto legible, errores en rojo y avisos
  en ámbar claramente distinguibles.
- **AC-004:** Revisión de contraste de los pares principales (texto/fondo y
  texto sobre selección) con resultado ≥ 4,5:1; sintaxis ≥ 3:1 sobre el fondo
  del editor.
- **AC-005:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
