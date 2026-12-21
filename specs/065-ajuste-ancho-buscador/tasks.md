# Tareas 065 — Ajuste del ancho del buscador flotante

- **Especificación:** `specs/065-ajuste-ancho-buscador/spec.md`
- **Plan:** `specs/065-ajuste-ancho-buscador/plan.md`

- [x] **T001** Ajustar el ancho del campo de búsqueda y del recuento en la fila 1.
- [x] **T002** Ajustar el ancho del campo de reemplazo según los botones reales.
- [x] **T003** Hacer que el selector de ámbito llene el ancho restante.
- [x] **T004** Subir la versión a `0.8.0` y actualizar `specs/README.md`.
- [x] **T005** Verificar `cargo check --workspace --all-targets` y `cargo test -p visualcodesharp`.
- [x] **T006** Generar y anotar los artefactos `0.8.0` y comprobar el `.run`.

## Verificación

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto (solo avisos de `desktop.rs` en Windows) |
| `cargo test -p visualcodesharp` | Correcto: 44 pruebas (12 de `find`) |
| `VisualCodeSharp-0.8.0-linux-x86_64.run --prefix <temp>` | Correcto: instala el icono nuevo idéntico a `crates/app/assets/icon.png` |

## Artefactos 0.8.0

| Plataforma | Artefacto | Tamaño |
|---|---|---|
| Windows | `installers/windows/VisualCodeSharp-0.8.0-x64.msi` | 13 115 392 bytes |
| Windows | `updates/windows-x86_64/visualcodesharp-0.8.0-windows-x86_64.zip` y `manifest.json` (SHA-256 `a9830739fb727530367de2f7251708e6064d6e2740b0c8624e67bbb1c492c6b8`) | 15 313 879 bytes |
| Linux | `installers/linux/VisualCodeSharp-0.8.0-linux-x86_64.run` | 18 910 904 bytes |
| Linux | `installers/linux/visualcodesharp-0.8.0-linux-x86_64.tar.gz` | 18 910 386 bytes |
| Linux | `updates/linux-x86_64/visualcodesharp-0.8.0-linux-x86_64.tar.gz` y `manifest.json` (SHA-256 `85bf1a6dcc118cef6646aada97f78bb2e72273fab74844c08945e6e2057acef9`) | 9 193 793 bytes |

Los manifiestos llevan el commit `b2802e8c663e9c106a34bd2d87f5546019c63a7e` (el `HEAD` anterior a este cambio).
