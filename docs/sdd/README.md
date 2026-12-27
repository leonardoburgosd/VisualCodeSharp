# SDD en VisualCodeSharp

Este repositorio aplica **Spec-Driven Development (SDD)**: las funcionalidades y
correcciones se diseñan, planifican y verifican a partir de una especificación
escrita antes de implementar código.

## Flujo de trabajo

1. **Constitución** — lee `docs/sdd/constitution.md`. Sus principios aplican a todo.
2. **Especificar** — crea `specs/NNN-slug/spec.md` desde `docs/sdd/templates/spec.md`.
   Describe el problema, historias de usuario, requisitos `FR-xxx`, criterios de
   aceptación `AC-xxx`, casos límite y fuera de alcance. No incluyas detalles de
   implementación.
3. **Planificar** — crea `specs/NNN-slug/plan.md` desde `docs/sdd/templates/plan.md`.
   Define el enfoque técnico, archivos afectados, contratos (JSON-RPC, tipos),
   riesgos y estrategia de pruebas.
4. **Desglosar tareas** — crea `specs/NNN-slug/tasks.md` desde
   `docs/sdd/templates/tasks.md`. Cada tarea es pequeña, ordenada y verificable.
5. **Implementar** — ejecuta las tareas en orden y marca cada casilla al
   completarla. Si aparece un requisito nuevo o un cambio de enfoque, actualiza
   primero `spec.md`/`plan.md`.
6. **Verificar** — ejecuta la matriz de verificación (pruebas unitarias,
   `cargo check`, build, smoke de UI/sidecar). Anota los resultados en `tasks.md`.
   Actualiza `README.md` y la ayuda de atajos si procede.
7. **Generar artefactos** — es obligatorio en cada spec implementada: genera los
   instaladores y los paquetes precompilados de actualización con la versión de
   `Cargo.toml`:

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows.ps1
   powershell -NoProfile -ExecutionPolicy Bypass -File scripts/publish-update.ps1
   ```

   ```bash
   ./scripts/package-linux.sh
   ./scripts/publish-update.sh
   ```

   Los instaladores quedan en `build/installers/` (dentro de `build/`, ignorada
   por `.gitignore`) y los paquetes de actualización en `updates/`. Confirma y sube
   `updates/` a `main` y publica los instaladores en el GitHub Release
   `v<versión>`:

   ```powershell
   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\publish-release.ps1
   ```

   ```bash
   ./scripts/publish-release.sh
   ```

   Anota el resultado en `tasks.md`.
8. **Cerrar** — cambia el estado de la especificación a `Implementada` o
   `Verificada` y añade una fila al índice de `specs/README.md`. No marques
   `Verificada` sin los artefactos del paso anterior.

## Convenciones

- Carpetas: `specs/NNN-slug-corto/` con numeración secuencial (`001`, `002`, …).
- Estados: `Borrador` → `Aprobada` → `Implementada` → `Verificada`.
- Requisitos: `FR-001`, `FR-002`, … (uno por comportamiento verificable).
- Criterios de aceptación: `AC-001`, `AC-002`, … (incluyen cómo se comprueban).
- Tareas: `T001`, `T002`, … con casilla `[ ]` / `[x]`.
- Idioma: español, consistente con la UI y la documentación del proyecto.
- Una iteración puede agrupar varias funcionalidades y correcciones relacionadas.

## Comandos de verificación

```powershell
# PATH de MinGW necesario para compilar tree-sitter en este equipo
$env:PATH = "C:\msys64\mingw64\bin;$env:PATH"

cargo check --workspace --all-targets
cargo test --workspace
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 -Configuration Debug
```

En Linux (x86_64):

```bash
cargo check --workspace --all-targets
cargo test --workspace
./scripts/build.sh --release
./packaging/linux/install.sh
./scripts/package-linux.sh
```

Para pruebas de UI/sidecar se pueden usar proyectos temporales en
`%TEMP%\opencode` (no versionados) y capturas de la ventana de la app.

## Estructura

```
docs/sdd/
  README.md          Este documento
  constitution.md    Principios del proyecto
  templates/         Plantillas de spec, plan y tasks
specs/
  README.md          Índice de especificaciones
  001-.../           Cada iteración: spec.md, plan.md, tasks.md
AGENTS.md            Instrucciones para agentes y colaboradores
```

## Plantillas y ejemplos

- Plantillas: `docs/sdd/templates/spec.md`, `plan.md`, `tasks.md`.
- Ejemplo completo: `specs/002-busqueda-reemplazo-navegacion/`.
