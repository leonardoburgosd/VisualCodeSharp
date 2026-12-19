# Especificación 003 — Barra de título personalizada con controles de ventana en la fila del menú

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** ventana de la app (`crates/app`: `main.rs`, `app.rs`, `icons.rs`, `theme.rs`)

## 1. Contexto y problema

La ventana de VisualCodeSharp usa la barra de título nativa de Windows, que
ocupa una franja propia encima del menú y muestra los botones Minimizar,
Maximizar y Cerrar con el estilo del sistema. Eso añade altura en la parte
superior y se aleja de la apariencia de Visual Studio 2026, donde los controles
de ventana comparten la misma fila que la barra de menús, alineados a la derecha.

## 2. Objetivos y no objetivos

### Objetivos

- Eliminar la barra de título nativa (y sus botones Minimizar, Maximizar y Cerrar).
- Dibujar los controles Minimizar, Maximizar/Restaurar y Cerrar en la misma fila
  y a la misma altura que la barra de menús, alineados al lado derecho.
- Mantener la ventana arrastrable, maximizable/restaurable y redimensionable.

### Fuera de alcance

- Cambiar los menús, la barra de herramientas o la barra de estado.
- Menús de Instantáneas (Snap Layouts) al pasar el ratón por Maximizar.
- Esquinas redondeadas, sombras o temas de color de los controles del sistema.
- Mover el logo o los menús; la disposición del menú no cambia.

## 3. Historias de usuario

- **US-1:** Como usuario quiero que la ventana no tenga la barra de título de
  Windows para ganar espacio vertical y parecerme más a Visual Studio 2026.
- **US-2:** Como usuario quiero Minimizar, Maximizar/Restaurar y Cerrar a la
  derecha de la fila de menús, con la misma altura que los menús, para disponer
  de los controles de siempre sin una barra extra.
- **US-3:** Como usuario quiero arrastrar la ventana desde la fila de menús y
  ajustar su tamaño desde los bordes como en cualquier ventana de Windows.

## 4. Requisitos funcionales

### FR-001 — Sin barra de título nativa

- La ventana se crea sin decoraciones del sistema (`with_decorations(false)`).
- No se muestra la barra de título nativa con sus botones Minimizar, Maximizar
  y Cerrar.
- El título «Visual Studio 2026 — VisualCodeSharp» se conserva para la barra de
  tareas y la lista de ventanas.
- El comportamiento aplica a todas las vistas de la app (ventana de inicio e IDE).

### FR-002 — Controles Minimizar, Maximizar/Restaurar y Cerrar en la fila del menú

- En la misma franja superior que los menús (altura 26 px) hay tres botones en
  el extremo derecho, en este orden de izquierda a derecha: Minimizar,
  Maximizar/Restaurar y Cerrar.
- Los botones tienen la misma altura que la fila del menú y un ancho uniforme
  (aprox. 44–46 px), sin separarlos del borde derecho.
- Iconos con Segoe Fluent Icons: Minimizar (`E921`), Maximizar (`E922`),
  Restaurar (`E923`) y Cerrar (`E8BB`), en color claro sobre el fondo del menú.
- Al pasar el ratón se muestra un fondo de resaltado; en Cerrar el resaltado es
  rojo con el icono blanco, como en Windows/Visual Studio.
- Cada botón muestra una ayuda emergente en español: «Minimizar», «Maximizar»,
  «Restaurar» o «Cerrar».
- Los botones no roban espacio a los menús: si la ventana es demasiado estrecha,
  los menús se recortan antes que mover o superponer los controles.

### FR-003 — Acciones de los controles

- **Minimizar:** minimiza la ventana (`ViewportCommand::Minimized(true)`).
- **Maximizar/Restaurar:** alterna entre maximizada y tamaño normal
  (`ViewportCommand::Maximized(true/false)`). El icono y la ayuda cambian según
  el estado real de la ventana (`maximized`): Maximizar cuando está normal,
  Restaurar cuando está maximizada.
- **Cerrar:** sigue el mismo camino que «Archivo > Salir» y `Alt+F4`, incluida
  la confirmación de cambios sin guardar si el flujo actual la muestra.
- Los botones responden al clic normal; doble clic en un botón no debe activar
  otra acción.

### FR-004 — Arrastrar la ventana y doble clic en la fila del menú

- Pulsar y arrastrar en una zona vacía de la fila del menú (incluido el espacio
  entre los menús y los controles) mueve la ventana (`ViewportCommand::StartDrag`).
- Doble clic en una zona vacía de la fila del menú alterna maximizar/restaurar.
- Arrastrar o hacer clic sobre un menú, el logo, un botón de control o cualquier
  otro widget de la fila no inicia el arrastre de la ventana.
- Mientras la ventana está maximizada, arrastrar la fila del menú solo inicia el
  movimiento cuando el sistema lo permita; como mínimo, el doble clic restaura.
- Se conservan los atajos de sistema: `Alt+F4`, `Win+↑/↓/←/→` y el clic en el
  icono de la barra de tareas.

### FR-005 — Ventana redimensionable desde los bordes

- Con la barra nativa eliminada, la ventana sigue permitiendo cambiar el tamaño
  arrastrando los bordes y las esquinas.
- Se respetan los tamaños mínimo y actual de la ventana (1024×640 mínimo;
  1500×940 al abrir).

### FR-006 — Documentación

- `README.md` menciona la barra de título personalizada en la sección de ventana
  principal.
- `specs/README.md` incluye esta iteración.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- Todo el texto y las ayudas están en español.
- El dibujo de los botones reutiliza `theme` e `icons` (vectorial o Segoe Fluent
  Icons); no se añaden recursos pesados.
- La lógica de los controles no bloquea el hilo de UI ni añade peticiones al
  sidecar.

## 6. Casos límite y manejo de errores

- Ventana estrecha: los controles derechos siguen visibles y los menús se
  recortan o desplazan; no hay solapamiento con «Ayuda».
- Ventana maximizada en un monitor: el icono muestra Restaurar y el clic vuelve
  al tamaño y posición anteriores.
- Ventana maximizada y restaurada varias veces: el icono y la ayuda siempre
  reflejan el estado actual.
- Clic en Cerrar con el diálogo de confirmación abierto: no se lanza dos veces
  el cierre.
- Arrastrar desde el borde de un menú abierto no mueve la ventana.
- El menú desplegable abierto se cierra antes de mover o maximizar.

## 7. Criterios de aceptación de la iteración

- **AC-001:** Compilar y ejecutar: `cargo check --workspace --all-targets` sin
  errores ni avisos y `cargo test --workspace` en verde.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Smoke de UI con ventana real: no aparece la barra de título nativa;
  Minimizar, Maximizar/Restaurar y Cerrar aparecen alineados a la derecha en la
  fila del menú con su altura; cada botón realiza su acción; el icono cambia
  entre Maximizar y Restaurar; arrastrar desde una zona vacía mueve la ventana;
  doble clic maximiza/restaura; la ventana se redimensiona desde los bordes.
- **AC-004:** `README.md`, `specs/README.md` y `tasks.md` están actualizados y
  la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
