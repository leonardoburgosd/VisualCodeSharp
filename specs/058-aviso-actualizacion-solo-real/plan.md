# Plan técnico 058 — Aviso de actualización solo cuando existe una nueva versión y barra inferior «Nueva actualización»

- **Especificación:** `specs/058-aviso-actualizacion-solo-real/spec.md`
- **Estado:** Aprobado

## 1. Resumen del enfoque

- `crates/app/build.rs` obtiene el SHA del commit de Git y lo incrusta con
  `cargo:rustc-env=VCS_BUILD_COMMIT`. Se puede sobrescribir con la variable de
  entorno `VCS_BUILD_COMMIT` (útil para el empaquetado MSI). Solo se aceptan
  SHA hexadecimales de 40 o 64 caracteres; si no hay ninguno, no se define la
  variable y la app usa el comportamiento de reserva.
- `crates/app/src/updater.rs` gana funciones puras y testeables:
  - `valid_sha(Option<&str>) -> Option<&str>`;
  - `resolve_installed_commit(embedded, stored) -> Option<String>` con la
    prioridad commit incrustado → `installed_commit` de `update.json` → desconocida;
  - `embedded_commit()` lee `option_env!("VCS_BUILD_COMMIT")`;
  - `effective_installed(&UpdateState)` combina las anteriores.
  - `update_available(installed, remote)` devuelve `false` si la versión es
    desconocida (la referencia se guarda en `apply_update_check`).
- `crates/app/src/app.rs::apply_update_check` usa la versión efectiva:
  - si es desconocida, guarda el SHA remoto como `installed_commit` de
    referencia, registra el aviso en Salida si la comprobación es manual y no
    muestra aviso;
  - si existe, muestra la actualización solo cuando el SHA remoto difiere;
  - se elimina la lógica que ocultaba el aviso con `skipped_sha` (`skipped_sha`
    se conserva en `update.json` por compatibilidad de lectura).
  - Se elimina `LaunchAction::UpdateLater`.
- `crates/app/src/launch.rs`:
  - `UpdateNotice` queda con `busy: bool`;
  - el aviso desaparece de `actions_panel` y se dibuja una barra inferior de
    ancho completo con `Frame` de superficie de inicio, borde de acento, texto
    «Nueva actualización» (recortado con puntos suspensivos si no cabe) y un
    único botón «Instalar» (o mensaje de actualización en curso);
  - la altura de la barra se reserva antes de calcular el contenido para que
    quede siempre en la parte inferior.
- `README.md`, `specs/README.md`, estado de la especificación y
  `tasks.md` se actualizan al final.

## 2. Decisiones técnicas

| Decisión | Alternativas | Motivo |
|---|---|---|
| Commit incrustado con `cargo:rustc-env` y `option_env!` | Leer Git en tiempo de ejecución | Funciona en instalaciones MSI sin `.git` ni `update.json`; no usa red |
| Función pura `resolve_installed_commit` para la prioridad | Probar `App` con egui | Testeable sin interfaz y sin variables de entorno |
| Versión desconocida: guardar el SHA remoto como referencia y no avisar | Avisar siempre con versión desconocida | Evita el falso aviso; la siguiente comprobación sí detecta cambios |
| `update_available(None, remote) = false` | Mantener `true` | Encaja con el nuevo contrato de versión desconocida |
| Barra inferior con `Frame` propio dentro del panel central | `TopBottomPanel::bottom` | El panel central ya aplica el margen uniforme de la ventana; la barra lo respeta |
| Botón «Instalar» deshabilitado mientras `updating` | Ocultar el botón | FR-004 pide deshabilitado o estado en curso |
| `UpdateLater` eliminado | Conservar acción sin botón | Evita código muerto y cumple FR-003 (sin «Ahora no») |

## 3. Cambios por componente

### `crates/app/build.rs`
- Calcular el commit antes de la salida temprana para sistemas no Windows.
- `VCS_BUILD_COMMIT` de entorno si es un SHA válido; si no, `git rev-parse HEAD`
  en la raíz del repositorio; si no, no se define.
- `cargo:rerun-if-env-changed=VCS_BUILD_COMMIT` y
  `cargo:rerun-if-changed=../../.git/HEAD`.

### `crates/app/src/updater.rs`
- `valid_sha`, `resolve_installed_commit`, `embedded_commit`,
  `effective_installed`.
- `update_available`: `None` → `false`; `Some` → distinto (sin distinguir
  mayúsculas).
- Pruebas unitarias nuevas: prioridad de la versión instálada, ignorar valores
  inválidos, versión desconocida y detección de actualización.

### `crates/app/src/app.rs`
- `apply_update_check` con versión efectiva, referencia automática y sin
  `skipped_sha`.
- `UpdateNotice { busy }`; eliminación de `LaunchAction::UpdateLater`.

### `crates/app/src/launch.rs`
- `bottom_update_bar(ui, notice, action)`.
- `actions_panel` sin el bloque de actualización.
- `show` reserva la altura de la barra y la dibuja al final del panel central.

### `README.md` / `specs/README.md` / spec y tareas
- Documentar la barra inferior, el commit incrustado y el estado final.

## 4. Contratos e interfaces
- Variable de compilación `VCS_BUILD_COMMIT` (SHA hexadecimal de 40/64).
- `UpdateNotice { busy: bool }`.
- `update_available(Option<&str>, &str) -> bool` cambia el caso `None` a `false`.

## 5. Riesgos y mitigaciones

| Riesgo | Mitigación |
|---|---|
| `git` no está en PATH o no hay `.git` | El build no falla; se compila sin commit incrustado |
| El repo tiene cambios sin confirmar (HEAD no es el remoto) | Es el comportamiento esperado: el aviso aparece si `main` difiere del HEAD |
| La barra tapa contenido en ventanas estrechas o bajas | Se reserva su altura antes del contenido y el título se recorta con puntos suspensivos |
| El MSI se compila sin `.git` | El empaquetador define `VCS_BUILD_COMMIT` al empaquetar |

## 6. Estrategia de pruebas y verificación

- Pruebas unitarias de `updater.rs` (prioridad, desconocida, detección).
- `cargo check --workspace --all-targets`, `cargo test --workspace`,
  `scripts\build.ps1 -Configuration Debug`.
- Smoke visual de la ventana de inicio con y sin actualización pendiente,
  a tamaño normal y estrecho.

## 7. Documentación a actualizar

- `README.md`
- `specs/README.md`
- `specs/058-aviso-actualizacion-solo-real/spec.md`
- `specs/058-aviso-actualizacion-solo-real/tasks.md`
