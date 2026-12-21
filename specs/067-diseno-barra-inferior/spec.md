# Especificación 067 — Nuevo diseño de la barra inferior

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/app.rs`
- **Relación con otras especificaciones:** cambia la barra de estado y el panel inferior de la spec 002.

## 1. Contexto y problema

Al abrir un proyecto, la barra inferior muestra textos largos como «Abriendo
Auth0rize…», indicadores de trabajos como «● Auditoría de paquetes NuGet» y, a
la derecha, «Ln, Col | Debug | C#». El usuario quiere una barra como la de la
imagen de referencia:

- A la izquierda, el icono de la app y «Listo» cuando terminan todas las
  comprobaciones en segundo plano (apertura, Git, auditoría de vulnerabilidades,
  Roslyn y .NET).
- A la derecha, solo las acciones de Git: la rama actual (`main`) si el
  proyecto tiene Git integrado, o «Agregar al control de código fuente» y
  «Seleccionar repositorio» con sus iconos y flechas si no lo tiene.
- Las pestañas «Lista de errores» y «Salida» directamente sobre la barra de
  estado; «Lista de errores» muestra u oculta el panel de lista de errores.

## 2. Objetivos

- Mostrar «Listo» con el icono de la app a la izquierda cuando no hay trabajos
  en segundo plano.
- Conservar la rama de Git en la barra cuando el proyecto es un repositorio.
- Mostrar las acciones de Git con iconos y flechas cuando no hay repositorio.
- Plegar el panel inferior a una fila de pestañas «Lista de errores» y «Salida»;
  un clic en la pestaña activa lo oculta y un clic en la plegada lo abre.

### Fuera de alcance

- Cambiar el contenido de la Lista de errores o de Salida.
- Añadir nuevas acciones de Git.
- Cambiar la barra de estado de la ventana de inicio.

## 3. Requisitos funcionales

### FR-001 — Barra de estado

- La barra tiene 26 px de alto, fondo oscuro, el icono de la app (15 px) y el
  texto a la izquierda.
- Mientras hay trabajos activos (`workspace_loading`, peticiones pendientes al
  sidecar, trabajos del runner como Git o auditoría, comprobación de .NET o
  arranque del sidecar) se muestra el texto de estado y los indicadores de
  trabajo con su botón de cancelar.
- Cuando no hay trabajos activos se muestra «Listo».
- A la derecha, si el proyecto es un repositorio Git, se muestra el icono de
  Git y la rama (con `*` si hay cambios). Si no lo es, se muestran los enlaces
  «Seleccionar repositorio» (icono de Git y flecha abajo) y «Agregar al control
  de código fuente» (flecha arriba y flecha arriba pequeña).
- Ya no se muestran `Ln, Col`, la configuración ni el lenguaje en la barra.

### FR-002 — Pestañas inferiores

- Las pestañas «Lista de errores» y «Salida» se dibujan en una fila de 24 px
  justo encima de la barra de estado cuando el panel está plegado, y en la
  cabecera del panel cuando está abierto.
- La pestaña activa lleva un subrayado del color de acento.
- Clic en «Lista de errores»: si el panel está abierto en esa pestaña se
  oculta; en otro caso se abre en esa pestaña.
- Clic en «Salida» funciona igual con la pestaña de salida.
- Los atajos `Ctrl+Shift+E` y `Ctrl+Shift+U` mantienen el mismo comportamiento
  de alternar.

## 4. Criterios de aceptación

- **AC-001:** Sin trabajos en segundo plano la barra dice «Listo» con el icono a la izquierda.
- **AC-002:** Con Git integrado se ve la rama (`main`); sin Git se ven los dos enlaces de Git.
- **AC-003:** Plegar y desplegar el panel con las pestañas funciona y «Lista de errores» alterna su panel.
- **AC-004:** `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp` pasan.
- **AC-005:** Los artefactos `0.10.0` se generan y se anotan en `tasks.md`.
