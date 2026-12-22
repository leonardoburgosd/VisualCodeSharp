# Plan técnico 008 — Simplificación de la ventana de inicio

- **Especificación:** `specs/008-simplificar-inicio-sin-cuenta-ni-banner/spec.md`
- **Estado:** Verificada

## 1. Resumen del enfoque

Se recorta la ventana de inicio a su contenido útil. En `top_bar` se elimina el
bloque derecho completo (`right_to_left`) con el avatar, «Iniciar sesión» y el
engranaje de opciones, dejando la cabecera con el icono, el nombre, «Vista
previa» y la versión. En `show` se elimina el `TopBottomPanel` inferior y la
función `banner`, junto con el estado `banner_visible` y la constante de tema
que solo usaba ese panel.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Eliminar todo el bloque derecho de `top_bar` | Ocultar solo «Iniciar sesión» o dejar el engranaje | El usuario pidió eliminar el contenido de esa zona; la app no tiene backend de cuenta ni panel de opciones |
| Eliminar el panel inferior y la función `banner` | Mantenerlos con `banner_visible = false` | Evita código y estado muerto, y garantiza que el banner no reaparezca |
| Quitar `LaunchState::banner_visible` | Dejarlo sin usar | No se persiste ni se usa en otra vista; su eliminación simplifica el estado |
| Quitar la constante `theme::LAUNCH_BANNER` | Dejarla para uso futuro | Solo la usaba el banner eliminado |
| Mantener `Icon::User`/`Icon::Settings` en la biblioteca de iconos | Eliminarlos también | Son glifos genéricos reutilizables; el cambio visual se limita a la ventana de inicio |

## 3. Cambios por componente

### `crates/app/src/launch.rs`
- En `top_bar`, eliminar el bloque `ui.with_layout(Layout::right_to_left(...))`
  con avatar, «Iniciar sesión» y engranaje.
- En `show`, eliminar el `TopBottomPanel::bottom("vcs_launch_update_banner")` y
  su comentario.
- Eliminar la función `banner`.
- Eliminar el campo `banner_visible` de `LaunchState` y su valor en `Default`.
- Comprobar que no quedan imports sin usar.

### `crates/app/src/theme.rs`
- Eliminar `LAUNCH_BANNER` si ya no tiene referencias.

### Documentación
- `specs/README.md`: añadir la iteración 008.
- `specs/008-simplificar-inicio-sin-cuenta-ni-banner/tasks.md`: marcar tareas y
  anotar la verificación.

## 4. Contratos e interfaces

No cambian JSON-RPC, `vcs-core`, `vcs-csharp` ni las acciones `LaunchAction`.
`LaunchState` pierde el campo público `banner_visible`; el resto de campos y
métodos se mantienen.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| Eliminar accidentalmente los recientes o las acciones laterales | El cambio se limita al bloque derecho de `top_bar` y al panel inferior; smoke de la ventana completa |
| Dejar imports o constantes sin usar | `cargo check` sin avisos y búsqueda de referencias |
| La ventana mínima queda con huecos o contenido cortado | Probar 1024×640 y 1500×940 tras el cambio |
| Afectar al IDE por compartir helpers | No se tocan `app.rs`, la barra de título ni el editor; smoke del IDE tras abrir un reciente |

## 6. Estrategia de pruebas y verificación

- **Compilación:** `cargo check --workspace --all-targets`.
- **Pruebas:** `cargo test --workspace`.
- **Build completo:** `scripts\build.ps1 -Configuration Debug`.
- **Smoke de UI:** ventana de inicio a 1500×940 y 1024×640; comprobar ausencia de
  «Iniciar sesión», engranaje, avatar y banner; comprobar icono, nombre,
  «Vista previa», versión, recientes y acciones; abrir un reciente y comprobar
  que el IDE sigue funcionando.
- **Documentación:** actualizar `specs/README.md` y `tasks.md`.

## 7. Documentación a actualizar

- `specs/README.md`
- `specs/008-simplificar-inicio-sin-cuenta-ni-banner/tasks.md`
