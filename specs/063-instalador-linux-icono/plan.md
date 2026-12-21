# Plan técnico 063 — Instalador ejecutable de Linux e icono en el escritorio

- **Especificación:** `specs/063-instalador-linux-icono/spec.md`
- **Estado:** Verificada

## 1. Enfoque

- **Icono en Wayland/KDE:** el compositor asocia la ventana con el `.desktop`
  por `app_id`. Se cambia `with_app_id("VisualCodeSharp")` a
  `with_app_id("visualcodesharp")` y los lanzadores usan
  `StartupWMClass=visualcodesharp`.
- **Integración automática:** módulo nuevo `crates/app/src/desktop.rs` con
  funciones puras (`desktop_entry`, `quote_exec`, `data_home`) y
  `write_integration` (idempotente) y `ensure_integration`, llamada desde
  `main.rs` solo en Linux.
- **Instalador `.run`:** `package-linux.sh` arma una cabecera bash con el
  marcador `__VCS_PAYLOAD__`, le concatena un `tar.gz` con `install.sh`,
  `bin/`, `lib/` y `share/` en la raíz, y le da permiso de ejecución. La
  cabecera calcula la línea del marcador con `awk`, extrae con `tail | tar` a
  una carpeta temporal y ejecuta `install.sh`.

## 2. Decisiones

| Decisión | Alternativa | Motivo |
|---|---|---|
| Script `.run` con tar incrustado | AppImage, `.pkg.tar.zst` | Funciona en cualquier distribución (incluida Garuda) sin dependencias y sin permisos de administrador |
| Escribir el `.desktop` al abrir la app | Solo instalarlo con `install.sh` | Corrige el icono aunque el usuario ejecute el binario descomprimido |
| `app_id` en minúsculas | Renombrar el `.desktop` a `VisualCodeSharp.desktop` | El nombre actual ya está documentado y `visualcodesharp` sigue la convención de app-id de escritorio |

## 3. Cambios

- `crates/app/src/desktop.rs`: integración con el escritorio y 4 pruebas.
- `crates/app/src/main.rs`: `mod desktop`, llamada en Linux y `with_app_id`.
- `scripts/package-linux.sh`: lanzador actualizado, `LEEME.txt`, `.run`.
- `installers/linux/install.sh`: `StartupWMClass=visualcodesharp` y mensajes.
- `README.md`, `specs/README.md`, versión `0.5.0` y artefactos.
