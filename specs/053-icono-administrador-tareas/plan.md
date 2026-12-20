# Plan 053 — Logo de la app en el Administrador de tareas

## Enfoque técnico

Generar `crates/app/assets/icon.ico` multi-tamaño (PNG comprimido dentro del
ICO) a partir de `icon.png`. Crear `crates/app/assets/icon.rc` con
`1 ICON "icon.ico"` y un `build.rs` en `crates/app` que, solo en Windows,
compile el `.rc` con `windres -O coff` (GNU) o `rc.exe` (MSVC) y pase el
objeto/resultado al enlazador con `cargo:rustc-link-arg`. Buscar las
herramientas en `PATH`, en `C:\msys64\mingw64\bin` y `ucrt64\bin`. El icono de
ventana de eframe se mantiene.
