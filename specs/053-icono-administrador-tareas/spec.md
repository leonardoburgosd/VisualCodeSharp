# Especificación 053 — Logo de la app en el Administrador de tareas

- **Estado:** Verificada
- **Fecha:** 2026-12-19
- **Ámbito:** `crates/app/build.rs`, `crates/app/assets/icon.ico`, `crates/app/assets/icon.rc`

## Contexto y requisitos

El Administrador de tareas de Windows mostraba el icono genérico de
aplicación para `visualcodesharp.exe` y para la ventana «Visual Studio
2026 — VisualCodeSharp», porque el ejecutable no tenía un recurso de icono
incrustado (solo se pasaba el icono a la ventana en tiempo de ejecución).

- **FR-001:** El ejecutable de Windows incrusta como recurso el logotipo de la
  app (`1 ICON`), para que el Administrador de tareas, el Explorador, la barra
  de tareas y Alt+Tab muestren el logo en lugar del icono genérico.
- **FR-002:** El recurso se compila en `build.rs` con `windres` en destinos
  GNU y con `rc.exe` en destinos MSVC; si la herramienta no existe, la
  compilación continúa con un aviso y el resto de la app no se rompe.
- **FR-003:** `crates/app/assets/icon.ico` contiene el logotipo actual
  (`icon.png`) en tamaños 16, 24, 32, 48, 64, 128 y 256 px con transparencia.
- **FR-004:** No se añaden dependencias nuevas; los demás sistemas operativos
  no cambian y conservan el icono de ventana que ya se pasa con `with_icon`.

## Criterios de aceptación

- **AC-001:** `cargo check --workspace --all-targets` y `cargo test --workspace`
  terminan sin errores.
- **AC-002:** El ejecutable compilado contiene el recurso de icono y Windows
  puede extraerlo con `ExtractAssociatedIcon`.
- **AC-003:** `specs/README.md` está actualizado.
