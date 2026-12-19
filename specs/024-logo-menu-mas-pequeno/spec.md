# Especificación 024 — Logotipo «VCS» más pequeño con margen en la barra de menús

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/src/app.rs`

## Contexto y requisitos

En la barra de menús del IDE, el logotipo «VCS» mide 18 px de alto y queda
demasiado junto al borde y al menú «Archivo». El usuario pidió hacerlo un 40 %
más pequeño y dejar espacio a izquierda y derecha.

- **FR-001:** El logotipo se dibuja con 11 px de alto (≈60 % de 18 px, un 40 %
  más pequeño) y ancho proporcional (≈35 px).
- **FR-002:** El hueco reservado añade 8 px de margen a cada lado del logotipo,
  de modo que hay 8 px entre el borde de la ventana y el logotipo, y 8 px entre
  el logotipo y el menú «Archivo».
- **FR-003:** El resto de la barra de menús y del IDE no cambia.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** `specs/README.md` está actualizado.
