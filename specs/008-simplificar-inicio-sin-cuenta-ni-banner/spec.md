# Especificación 008 — Simplificación de la ventana de inicio: sin bloque de cuenta ni banner de actualizaciones

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** ventana de inicio (`crates/app/src/launch.rs`, `theme.rs`) y documentación

## 1. Contexto y problema

La cabecera de la ventana de inicio muestra un engranaje de «Opciones», el texto
«Iniciar sesión» y un avatar de usuario, pero la app no tiene backend de cuentas
ni un panel de opciones asociado. Además, en la parte inferior se muestra un
banner estático de «Actualización de noviembre de 2026» con un botón «Ver
novedades» que enlaza a notas de Visual Studio ajenas a esta app. Ambos bloques
añaden ruido visual y prometen funciones que no existen.

El usuario ha pedido eliminar el contenido de esas dos zonas de la ventana de
inicio.

## 2. Objetivos y no objetivos

### Objetivos

- Eliminar de la cabecera el engranaje de «Opciones», el texto «Iniciar sesión»
  y el avatar.
- Eliminar por completo el banner inferior de actualizaciones: icono, título,
  descripción, botón «Ver novedades» y botón de cierre.
- Mantener el icono de la app, «Visual Studio Sharp», «Vista previa», la versión,
  la búsqueda, los recientes, las acciones laterales y los diálogos.
- Retirar el estado, la función y los estilos que queden sin uso.

### Fuera de alcance

- Añadir autenticación, cuentas, opciones o un centro de novedades real.
- Cambiar la barra de título personalizada de la spec 003 ni la barra de menús
  del IDE.
- Cambiar la paleta, la disposición general o los atajos de la ventana de inicio.
- Añadir dependencias.

## 3. Historias de usuario

- **US-1:** Como usuario quiero una cabecera limpia en la ventana de inicio, sin
  una opción de inicio de sesión ni un engranaje que no hacen nada.
- **US-2:** Como usuario quiero que la ventana de inicio no muestre un banner de
  actualizaciones estático que no corresponde con esta app.

## 4. Requisitos funcionales

### FR-001 — Sin bloque de cuenta ni opciones en la cabecera

- La cabecera de la ventana de inicio deja de mostrar el engranaje, el texto
  «Iniciar sesión» y el círculo del avatar.
- No queda un espacio reservado a la derecha por ese bloque; el icono, el nombre,
  la etiqueta «Vista previa» y la versión siguen alineados a la izquierda.
- No se muestran tooltips de «Opciones» ni de «Configuración» en esa zona.

### FR-002 — Sin banner de actualizaciones

- La ventana de inicio no muestra el panel inferior de actualizaciones ni ninguno
  de sus elementos: bombilla, «Actualización de noviembre de 2026», descripción,
  «Ver novedades» o botón de cierre.
- El contenido principal ocupa el espacio que dejaba el banner, sin huecos
  vacíos reservados.
- No se abre ningún enlace de notas de versión desde la ventana de inicio.

### FR-003 — Limpieza de estado y estilos

- Se elimina `LaunchState::banner_visible` y su inicialización.
- Se elimina la función `banner` y el `TopBottomPanel` asociado.
- Se elimina la constante de tema que solo usaba el banner.
- No quedan avisos de código muerto ni imports sin usar.

### FR-004 — Documentación

- `specs/README.md` incluye esta iteración.
- `tasks.md` anota la verificación y la especificación queda como `Verificada`.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- Sin cambios en JSON-RPC, `vcs-core` ni `vcs-csharp`.
- Sin trabajo adicional por frame: al contrario, se elimina el panel inferior.
- El resto de la ventana de inicio conserva su comportamiento y textos en
  español.

## 6. Casos límite y manejo de errores

- Ventana en tamaño mínimo 1024×640: la cabecera sin bloque derecho y el
  contenido sin banner siguen siendo legibles y utilizables.
- Ventana maximizada o redimensionada: no reaparecen el bloque ni el banner.
- Abrir/cerrar los diálogos de crear proyecto o clonar: no depende del banner ni
  del bloque eliminado.
- No hay estado persistido del banner, por lo que no hace falta migración.

## 7. Criterios de aceptación de la iteración

- **AC-001:** `cargo check --workspace --all-targets` sin errores ni avisos y
  `cargo test --workspace` en verde.
- **AC-002:** `scripts\build.ps1 -Configuration Debug` termina con código 0.
- **AC-003:** Smoke de UI con la ventana de inicio real: no aparecen
  «Iniciar sesión», el engranaje, el avatar ni el banner de actualizaciones;
  siguen visibles el icono, «Visual Studio Sharp», «Vista previa», la versión,
  los recientes y las acciones; el IDE no cambia.
- **AC-004:** `specs/README.md` y `tasks.md` están actualizados y la
  especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
