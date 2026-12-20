# Tareas 056 — Marca visible «Visual Code Sharp» en toda la interfaz

- **Especificación:** `specs/056-marca-visual-code-sharp/spec.md`
- **Plan:** `specs/056-marca-visual-code-sharp/plan.md`

- [x] **T001** Cambiar el título de la ventana en `main.rs` a «Visual Code Sharp».
- [x] **T002** Sustituir los textos visibles «Visual Studio 2026» por «Visual Code Sharp» en `app.rs`.
- [x] **T003** Actualizar `specs/README.md`.
- [x] **T004** Verificación (`cargo check`, `cargo test`, título de ventana y búsqueda de textos visibles).
- [x] **T005** Regenerar el MSI con el nuevo ejecutable.

## Verificación final

| Comprobación | Resultado |
|---|---|
| `cargo check --workspace --all-targets` | Correcto, 0 errores (2026-12-19) |
| `cargo test --workspace` | Correcto, 0 fallos (2026-12-19) |
| Textos visibles de la app sin «Visual Studio 2026» | Correcto (2026-12-19) |
| `MainWindowTitle` de la app | «Visual Code Sharp» (2026-12-19) |
| MSI regenerado | Correcto: `installers\windows\VisualCodeSharp-0.1.0-x64.msi` (13.008.896 bytes; SHA-256 `DC02250CA84CA115AA719E05CD7109B57B55569485E6668F8E7BBB4902214029`) (2026-12-19) |
