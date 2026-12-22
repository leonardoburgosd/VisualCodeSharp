# Especificación 068 — Icono oscuro del estado vacío del editor

- **Estado:** Verificada
- **Fecha:** 2026-12-22
- **Ámbito:** `crates/app/assets/empty_logo.png`, `crates/app/src/app.rs`, `crates/app/src/main.rs`, `README.md`
- **Relación con otras especificaciones:** complementa la 064 (icono nuevo) solo en el estado vacío del editor; no cambia el icono de la ventana, la barra de tareas, el instalador ni la cabecera de la ventana de inicio.

## 1. Contexto y problema

Cuando el IDE no tiene archivos abiertos, el estado vacío dibujaba `icon.png` con
un tinte casi negro (`#151515` sobre `#1D1D1D`). El cuadro y las cintas quedaban
casi invisibles. El usuario quiere que ese icono se vea como un cuadro negro
redondeado con las cintas grises claras, según la imagen aportada. Después, el
usuario pidió que el color destaque menos: primero se atenuó un 25 % (alfa 191),
pero seguía viéndose igual, así que pidió reducirle hasta un 50 % (alfa 128) y
luego un 20 % más, hasta quedar al 30 % de opacidad (alfa 77).

## 2. Objetivos y no objetivos

### Objetivos

- Mostrar en el estado vacío del editor la variante oscura del icono: cuadro negro
  redondeado con cintas gris claro y esquinas transparentes.
- Atenuar el logo del estado vacío un 70 % (opacidad del 30 %, alfa 77) para
  que el color sea más sutil y no destaque tanto.
- Mantener el icono claro (`icon.png`, `launch_logo.png`, `icon.ico`) en el resto
  de la aplicación.

### Fuera de alcance

- Cambiar la paleta de colores de la interfaz.
- Cambiar el icono de la ventana, la barra de tareas, el instalador o la
  cabecera de la ventana de inicio.

## 3. Requisitos funcionales

### FR-001 — Variante oscura del icono

- `crates/app/assets/empty_logo.png` es un PNG RGBA de 256×256 con el recorte del
  cuadro negro `(181,181)–(843,843)` de la imagen aportada, escalado sin deformar
  y con las esquinas transparentes.

### FR-002 — Estado vacío del editor

- `crates/app/src/main.rs` incrusta `empty_logo.png` en `EMPTY_LOGO_PNG`.
- El estado vacío del editor dibuja `empty_logo` a 384 px como máximo, ajustado
  al espacio disponible.
- El tinte de dibujo es blanco con alfa 77 (30 % de opacidad): el logo se ve
  atenuado un 70 % sobre el fondo del editor y las cintas resultan más sutiles.

### FR-003 — Documentación

- `README.md` describe el icono oscuro del estado vacío atenuado un 70 % y la
  versión `0.15.0`.
- El índice `specs/README.md` incluye esta especificación.

## 4. Criterios de aceptación

- **AC-001:** `crates/app/assets/empty_logo.png` es 256×256 RGBA, con cuadro negro, cintas grises y esquinas transparentes.
- **AC-002:** El estado vacío del editor muestra `empty_logo` con tinte blanco de alfa 77 (70 % más atenuado).
- **AC-003:** `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp` pasan.
- **AC-004:** Los artefactos `0.15.0` de Windows y Linux se generan y se anotan en `tasks.md`.
