# Plan técnico 004 — Icono de la aplicación desde `icon.png`

- **Especificación:** `specs/004-icono-aplicacion/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se extrae el logotipo de la imagen aportada (una tira de 744×26 con el menú) y
se guarda como PNG transparente 256×256 en `crates/app/assets/icon.png`. En
`main.rs` se decodifica con `eframe::icon_data::from_png_bytes` y se asigna a la
ventana con `ViewportBuilder::with_icon`, sin nuevas dependencias.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Extraer y ampliar el logotipo a 256×256 con transparencia | Usar la tira completa 744×26 | La tira incluye texto de menú; el icono debe ser solo el logotipo cuadrado |
| `eframe::icon_data::from_png_bytes` con `include_bytes!` | Añadir `image`/`png` como dependencia directa y decodificar en tiempo de ejecución | eframe ya expone el decodificador PNG y la función pública, sin dependencias nuevas |
| `with_icon` en `ViewportBuilder` | Llamada Win32 manual a `WM_SETICON` | API oficial de eframe/egui, portable y síncrona con la creación de la ventana |
| Tolerar error de decodificación con `if let Ok(icon)` | `unwrap()` | La app no debe fallar por un recurso dañado |

## 3. Cambios por componente

### `crates/app/assets`
- `icon.png`: logotipo recortado, 256×256, fondo transparente.

### `crates/app/src/main.rs`
- `const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");`
- Decodificar con `eframe::icon_data::from_png_bytes(APP_ICON_PNG)` y aplicar
  `.with_icon(icon)` si la decodificación es correcta.

### Documentación
- `README.md` y `specs/README.md`.

## 4. Contratos e interfaces

No hay cambios en JSON-RPC ni en otros crates. Uso:

```rust
let viewport = eframe::egui::ViewportBuilder::default()
    .with_title("Visual Studio 2026 — VisualCodeSharp")
    .with_inner_size([1500.0, 940.0])
    .with_min_inner_size([1024.0, 640.0])
    .with_app_id("VisualCodeSharp");
let viewport = match eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
    Ok(icon) => viewport.with_icon(icon),
    Err(_) => viewport,
};
```

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| La imagen origen es pequeña (≈14×16 px) y al ampliarla puede verse suave | Ampliación bicúbica de alta calidad y prueba visual en barra de tareas; a tamaños de 16–32 px se ve nítida |
| El borde del logotipo conserva restos del fondo oscuro | Convertir a transparencia con umbral de diferencia y previsualizar sobre fondo oscuro |
| El icono del `.exe` no cambia | Es un recurso PE distinto; se documenta como fuera de alcance y se puede añadir después con un `.ico` y un script de recursos |

## 6. Estrategia de pruebas y verificación

- Compilación y pruebas: `cargo check --workspace --all-targets`,
  `cargo test --workspace`.
- Build: `scripts\build.ps1 -Configuration Debug`.
- Revisión visual del PNG generado y arranque de la app para comprobar el icono
  en la ventana/barra de tareas.
- Documentación: `README.md`, `specs/README.md`, `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/004-icono-aplicacion/tasks.md`
