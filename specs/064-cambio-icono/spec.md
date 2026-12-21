# Especificación 064 — Nuevo icono de la aplicación en todas sus variantes

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `icon.png`, `crates/app/assets/icon.png`, `crates/app/assets/icon.ico`, `crates/app/assets/launch_logo.png`, `installers/windows/icon.ico`, `crates/app/src/main.rs`, `README.md`
- **Relación con otras especificaciones:** sustituye las imágenes de las especificaciones 004, 009, 020, 021, 053 y 063 sin cambiar su funcionamiento.

## 1. Contexto y problema

El usuario aporta un icono nuevo: un cuadro blanco redondeado con cintas de colores
dentro (morado, verde agua, azul claro y amarillo). El icono anterior era el
logotipo «VCS». La imagen aportada tiene un fondo transparente alrededor del
cuadro, pero el icono debe usar solo el cuadro blanco y su contenido, con los
límites ajustados a ese cuadro.

## 2. Objetivos y no objetivos

### Objetivos

- Recortar la imagen al cuadro blanco redondeado (sin fondo sobrante ni sombra).
- Aplicar el icono nuevo en todos los lugares donde se usa el icono o el logotipo
  de la app: icono de la ventana y barra de tareas, icono incrustado del
  ejecutable de Windows, Administrador de tareas, instalador MSI, icono de Linux,
  cabecera de la ventana de inicio y barra de menús del IDE.

### Fuera de alcance

- Cambiar la paleta de colores de la interfaz.
- Cambiar los iconos de acciones, archivos y carpetas.
- Mantener el logotipo «VCS» anterior en algún lugar.

## 3. Requisitos funcionales

### FR-001 — Recorte al cuadro blanco

- El cuadro blanco de la imagen original va de `(181, 181)` a `(842, 843)`.
- `crates/app/assets/icon.png` es un PNG RGBA de 256×256 que contiene solo ese
  cuadro, sin deformar y con las esquinas redondeadas transparentes.
- `icon.png` de la raíz es el mismo recorte a 512×512.

### FR-002 — Variantes del icono

- `crates/app/assets/launch_logo.png` pasa a ser el icono nuevo (256×256), para
  la cabecera de la ventana de inicio y la barra de menús del IDE.
- `crates/app/assets/icon.ico` contiene el icono nuevo en 16, 24, 32, 48, 64, 128
  y 256 px con marcos PNG y transparencia.
- `installers/windows/icon.ico` es una copia de `crates/app/assets/icon.ico`.

### FR-003 — Documentación

- `README.md` describe el icono nuevo y la versión `0.7.0`.
- El índice `specs/README.md` incluye esta especificación.

## 4. Criterios de aceptación

- **AC-001:** `crates/app/assets/icon.png` y `crates/app/assets/launch_logo.png` son 256×256 y muestran solo el cuadro blanco con las cintas; las esquinas son transparentes.
- **AC-002:** `crates/app/assets/icon.ico` y `installers/windows/icon.ico` contienen los 7 tamaños del icono nuevo.
- **AC-003:** `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp` pasan.
- **AC-004:** Los artefactos `0.7.0` de Windows y Linux se generan y se anotan en `tasks.md`.
