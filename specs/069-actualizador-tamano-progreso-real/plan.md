# Plan técnico 069 — Actualizador con tamaño y progreso real

- **Especificación:** `specs/069-actualizador-tamano-progreso-real/spec.md`

## Enfoque

### 1. Progreso real sin dependencias nuevas

`curl` escribe el paquete directamente en
`updates_root()/updates/<versión>/<paquete>` y la app conoce el tamaño total por
`UpdateManifest.size`. En lugar de parsear la salida de `curl`, se consulta el
tamaño real del archivo en disco mientras la actualización está en curso:

- `updater::package_path(version, package)` centraliza la ruta del paquete.
- `updater::download_progress(path, total)` (o equivalente en `updater.rs`)
  devuelve `Option<u64>` con los bytes escritos acotados al total.
- `App::update_download_bytes()` obtiene `(descargado, total)` solo cuando hay
  manifiesto con `size` y la fase es de descarga directa.
- `show_update_screen` solicita `ctx.request_repaint_after(Duration::from_millis(100))`
  mientras `self.updating` para refrescar la barra aunque no haya eventos del
  runner.

Ventaja: no se añaden dependencias, no se cambia el protocolo del runner y el
progreso es exacto incluso si la descarga se pausa o es lenta. `curl` se mantiene
con `-fsSL` (sin medidor de progreso ruidoso).

### 2. Fases de la pantalla de actualización

Se reemplaza la animación por tiempo de `update_progress`:

| Fase | Barra de descarga | Barra de instalación |
|---|---|---|
| 1 (curl directo) con `size` | bytes/total real | 0 %, «Pendiente de la descarga» |
| 1 sin `size` | avance indeterminado | 0 %, «Pendiente de la descarga» |
| 2–3 (Git) | avance indeterminado | 0 %, «Pendiente de la descarga» |
| 4 (extracción/instalación) | 100 % | avance indeterminado, sin % |
| Terminada | 100 % | 100 %, «Instalación completada» |

Para el avance indeterminado se reutiliza la animación suave existente, pero sin
mostrar porcentaje. Se elimina el tope `.min(0.95)` cuando el tamaño es conocido.

### 3. Formato de tamaño

En `updater.rs`:

- `format_size(bytes: u64) -> String`: elige B, KB, MB o GB y formatea con coma
  decimal (`15,3 MB`).
- Pruebas unitarias de B, KB, MB y GB.

Se muestra en:

- `launch.rs`: `UpdateNotice` gana `size: Option<String>` y la barra inferior
  pinta «Nueva actualización · 15,3 MB».
- `app.rs`: diálogo de confirmación y subtítulo de la pantalla de actualización.

### 4. Detección periódica y sin caché

En `app.rs`:

- Constante `UPDATE_CHECK_INTERVAL = Duration::from_secs(600)` y
  `UPDATE_CHECK_MIN_GAP = Duration::from_secs(60)`.
- Campos `update_check_next: Instant` y `window_focused: bool`.
- En `start_update_check` se actualiza `update_check_next` en cada intento.
- En `eframe::App::update`:
  - si `Instant::now() >= self.update_check_next` y no hay trabajo en curso ni
    actualización activa, se lanza una comprobación automática;
  - si la ventana pasa de no enfocada a enfocada y no se intentó otra en los
    últimos 60 s, se lanza una comprobación automática.
- La URL del manifiesto para `curl` añade `?v=<unix>` y la cabecera
  `-H "Cache-Control: no-cache"`.
- La comprobación manual y el respaldo con Git no cambian.

### 5. Cancelación

En el manejador de cancelación de `show_update_screen` o en
`finish_update_fetch` con `cancelled`, tras detener el proceso se elimina la
carpeta `update_version_dir(version)` para no dejar paquetes parciales. No se
toca la instalación actual.

### 6. Versión y artefactos

- Subir `Cargo.toml`/`Cargo.lock` a `0.12.0`.
- Ejecutar `cargo check --workspace --all-targets`, `cargo test --workspace` y
  `scripts\build.ps1 -Configuration Debug`.
- Ejecutar `scripts\package-windows.ps1` y `scripts\publish-update.ps1`.
- Para Linux, ejecutar `scripts\package-linux.sh` y `scripts\publish-update.sh`
  en un entorno Linux (Docker/WSL si está disponible); si no lo está, anotarlo en
  `tasks.md` como en la spec 060 y no marcar la spec como verificada hasta
  completar los artefactos.
- Smoke de UI: abrir la app con un manifiesto de prueba que ofrezca una versión
  mayor, comprobar tamaño en la barra inferior, confirmación y pantalla de
  actualización, y observar el progreso real durante una descarga local.

## Archivos afectados

- `crates/app/src/updater.rs`: `format_size`, ruta del paquete y pruebas.
- `crates/app/src/app.rs`: progreso real, textos, comprobación periódica,
  cancelación y pruebas.
- `crates/app/src/launch.rs`: tamaño en `UpdateNotice` y en la barra inferior.
- `README.md`, `updates/README.md`, `specs/README.md`, `Cargo.toml`,
  `Cargo.lock`.

## Riesgos

- **Tamaño del archivo en Windows:** `std::fs::metadata` puede tardar en
  reflejar el último bloque escrito; el margen de 100 ms y la verificación final
  lo cubren.
- **Caché de GitHub:** el parámetro `v` cambia la URL y evita la caché; si el
  servidor la ignorara, la comprobación periódica sigue corrigiendo el estado.
- **Comprobaciones demasiado frecuentes:** se limitan con el intervalo de 10
  minutos y la separación mínima de 60 s para el foco.
