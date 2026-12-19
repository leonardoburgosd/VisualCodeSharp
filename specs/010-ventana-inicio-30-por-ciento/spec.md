# Especificación 010 — Ventana de inicio un 30 % más pequeña por defecto

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/main.rs`, `crates/app/src/app.rs`

## 1. Contexto y problema

La app arranca en la ventana de inicio con 1500×940 px, el mismo tamaño que usa
el IDE. El usuario quiere que la primera pantalla sea por defecto un 30 % más
pequeña.

## 2. Objetivos y no objetivos

### Objetivos

- Abrir la ventana de inicio con un 30 % menos de ancho y alto: 1050×658 px
  (70 % de 1500×940).
- Al entrar al IDE, restaurar el tamaño por defecto de 1500×940 px.
- Al volver a la ventana de inicio, aplicar de nuevo el tamaño reducido.

### Fuera de alcance

- Cambiar el tamaño mínimo de ventana (1024×640).
- Cambiar la escala de textos o controles.
- Recordar tamaños personalizados del usuario.

## 3. Requisitos funcionales

- **FR-001:** La app arranca con la ventana a 1050×658 px.
- **FR-002:** Al cambiar de vista (inicio ↔ IDE), la ventana se redimensiona al
  tamaño por defecto de la nueva vista: 1050×658 en inicio y 1500×940 en el IDE.
- **FR-003:** Si la ventana está maximizada, no se redimensiona.
- **FR-004:** El tamaño mínimo sigue siendo 1024×640 y la ventana se puede
  redimensionar a mano mientras siga en la misma vista.

## 4. Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` y `README.md` están actualizados.
