# Plan 043 — Ocultar aviso sin vulnerabilidades NuGet

## Enfoque técnico

Eliminar en `explorer::show` las ramas `else if audit_done && has_packages`
(«Sin vulnerabilidades conocidas») y `else if has_packages && has_solution &&
!audit_done` («Analizando paquetes NuGet…»), dejando solo el banner cuando
`!vulnerable.is_empty()`. Renombrar los parámetros a `_audit_done` y
`_has_packages` para evitar avisos.
