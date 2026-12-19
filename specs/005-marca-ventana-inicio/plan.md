# Plan técnico 005 — Marca «Visual Studio Sharp», versión y icono en la ventana de inicio

- **Especificación:** `specs/005-marca-ventana-inicio/spec.md`
- **Estado:** Borrador

## 1. Resumen del enfoque

Se carga `crates/app/assets/icon.png` una vez al crear la app como textura de
egui y se pasa a `launch::show` para dibujarla en el hueco del icono de la
cabecera. En `launch.rs` se cambia el texto «Visual Studio 2026» por «Visual
Studio Sharp» y se añade la versión `env!("CARGO_PKG_VERSION")` con prefijo `v`
junto a la etiqueta «Vista previa».

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Cargar el icono como `egui::TextureHandle` en `App::new` y pasarlo a `launch::show` | Decodificar/dibujar en cada frame o con `ctx.load_texture` dentro de `top_bar` | Una sola carga por contexto; evita decodificar y subir la textura en cada repintado |
| Reutilizar `APP_ICON_PNG` / `eframe::icon_data::from_png_bytes` | Añadir `image` como dependencia directa | Ya incrustado por la especificación 004; sin dependencias nuevas |
| `const APP_VERSION: &str = env!("CARGO_PKG_VERSION")` | Leer `Cargo.toml` en ejecución o literal fijo | Valor en tiempo de compilación, sin E/S ni texto duplicado |
| Dibujar la textura con `ui.painter().image(...)` en el rectángulo 28×28 | `egui::Image` en un `horizontal` | Encaja en el hueco ya reservado por `allocate_exact_size` y respeta la transparencia |
| Texto «Visual Studio Sharp» solo en `top_bar` de `launch.rs` | Reemplazo global de «Visual Studio 2026» | La especificación limita el cambio a la ventana de inicio |

## 3. Cambios por componente

### `crates/app/src/main.rs` / recurso
- Exponer la constante del PNG incrustado para reutilizarla (por ejemplo mover
  `APP_ICON_PNG` a un módulo compartido o duplicar `include_bytes!` en
  `launch.rs`).
- Documentar que el mismo recurso se usa como icono de ventana y de la cabecera
  de inicio.

### `crates/app/src/app.rs`
- Crear la textura del icono en `App::new` (si la decodificación es correcta) y
  guardarla en un campo `app_icon: Option<egui::TextureHandle>`.
- Pasar la textura (o `Option<&TextureHandle>`) a `launch::show`.

### `crates/app/src/launch.rs`
- Cambiar la firma de `show` para recibir el icono.
- En `top_bar`:
  - Sustituir `theme::draw_vs_logo(...)` por la textura en el rectángulo
    28×28 cuando exista.
  - Cambiar el texto a «Visual Studio Sharp».
  - Mantener la etiqueta «Vista previa» y añadir a su derecha
    `RichText::new(format!("v{APP_VERSION}")).size(10.5).color(theme::LAUNCH_DIM)`.
- Revisar que el bloque derecho (`right_to_left`) no choque con la versión.

### Documentación
- `README.md`: mencionar «Visual Studio Sharp» y la versión en la ventana de inicio.
- `specs/README.md`: añadir la iteración 005.

## 4. Contratos e interfaces

No hay cambios en JSON-RPC ni en `vcs-core`/`vcs-csharp`.

```rust
// app.rs
app_icon: Option<egui::TextureHandle>,

// launch.rs
pub fn show(
    ctx: &egui::Context,
    state: &mut LaunchState,
    recents: &mut Recents,
    app_icon: Option<&egui::TextureHandle>,
) -> Option<LaunchAction>;
```

Versión mostrada: `format!("v{}", env!("CARGO_PKG_VERSION"))`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| La textura de egui se destruye o falla si el contexto no está listo al construir `App` | `App::new` recibe el contexto de `CreationContext`; si falla la decodificación se guarda `None` y no hay pánico |
| Solapamiento del nombre/versión con «Iniciar sesión» y «Opciones» en ventanas estrechas | Probar en 1024×640 (tamaño mínimo); la versión es corta y el bloque derecho tiene prioridad |
| Texto de versión fijo y desincronizado con `Cargo.toml` | Usar `env!("CARGO_PKG_VERSION")`, que Cargo actualiza al recompilar |
| El icono se ve borroso en 28 px | La textura de 256×256 se reduce con el filtrado lineal de egui; revisar captura y, si hace falta, generar mipmaps o usar 32 px |

## 6. Estrategia de pruebas y verificación

- Compilación y pruebas: `cargo check --workspace --all-targets`,
  `cargo test --workspace`.
- Build: `scripts\build.ps1 -Configuration Debug`.
- Smoke de UI: captura de la ventana de inicio y comprobación de icono, nombre,
  «Vista previa», versión `v0.1.0` y bloque derecho.
- Documentación: `README.md`, `specs/README.md`, `tasks.md`.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/005-marca-ventana-inicio/tasks.md`
