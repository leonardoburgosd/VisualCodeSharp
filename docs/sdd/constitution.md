# Constitución de VisualCodeSharp (SDD)

Este documento define los principios no negociables que toda especificación, plan y
tarea deben respetar. Cualquier cambio funcional o corrección debe justificarse
contra estos principios.

## 1. Especificación antes que código

- Ninguna funcionalidad nueva o corrección relevante se implementa sin una
  especificación en `specs/NNN-slug/spec.md` con requisitos numerados (`FR-xxx`) y
  criterios de aceptación verificables.
- El plan técnico (`plan.md`) y el desglose de tareas (`tasks.md`) se escriben antes
  de tocar el código y se actualizan si la implementación se desvía.
- Las correcciones pequeñas (erratas, formato) pueden omitir la especificación, pero
  siempre deben verificar compilación y pruebas.

## 2. Rust nativo y ligero + Roslyn como sidecar

- La interfaz y la lógica de aplicación viven en Rust con `egui`/`eframe`.
- Roslyn se consume exclusivamente a través del sidecar .NET (`RoslynBridge`) por
  JSON-RPC 2.0 sobre stdio; no se incrusta el runtime .NET en el proceso Rust.
- Se evitan dependencias nuevas salvo justificación clara en el plan. Se prefiere
  reutilizar lo ya disponible (`vcs-core`, `vcs-csharp`, `serde_json`).

## 3. Experiencia Visual Studio 2026 en español

- Todos los textos visibles para el usuario están en español y usan la
  terminología de Visual Studio (Lista de errores, Salida, Explorador de
  soluciones, Ir a definición, etc.).
- Se mantienen los atajos y flujos de Visual Studio siempre que sea posible
  (`Ctrl+F`, `Ctrl+H`, `F3`, `F12`, `Ctrl+K, Ctrl+D`, `F5`, etc.).
- Los iconos usan Segoe Fluent Icons o dibujo vectorial propio; nada de recursos
  pesados.

## 4. Procesos externos seguros y observables

- Todo proceso externo (`dotnet`, `git`, emuladores) se ejecuta en segundo plano,
  sin ventana de consola visible en Windows, con salida transmitida en vivo a
  `Salida` y posibilidad de cancelación.
- Los errores esperados (por ejemplo, `git status` en una carpeta sin repositorio)
  no se presentan como errores rojos; se comunica el estado de forma útil.
- Nunca se ejecutan comandos destructivos sin confirmación del usuario.

## 5. Corrección y fidelidad del editor

- Los offsets del editor son índices de caracteres (`char`); las fronteras con
  Roslyn convierten a línea/columna UTF-16 mediante `vcs-core`.
- Toda edición debe ser deshacible; las operaciones masivas (Reemplazar todo,
  Dar formato) constituyen un único paso de deshacer.
- El estado sucio, el resaltado y la sincronización con Roslyn se mantienen
  coherentes tras cada edición.

## 6. Calidad y verificación

- `cargo check --workspace --all-targets` sin errores ni avisos.
- `cargo test --workspace` en verde.
- `scripts/build.ps1` compila RoslynBridge y la app Rust sin errores.
- Cada especificación incluye pruebas unitarias cuando la lógica es testeable y
  una comprobación de integración/smoke cuando implica UI o el sidecar.
- Los archivos fuente se mantienen en UTF-8 sin BOM y con finales de línea
  consistentes.
- `README.md` y la ayuda de atajos se actualizan cuando el cambio es visible.

## 7. Artefactos de entrega

- Al terminar de implementar cada especificación se generan los instaladores
  (`build/installers/windows/VisualCodeSharp-<versión>-x64.msi`,
  `build/installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run` y
  `build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz`) y los
  paquetes precompilados de actualización (`updates/<plataforma>/` con su
  `manifest.json`), usando la versión de `Cargo.toml`.
- Los paquetes de actualización y sus manifiestos se confirman y suben a
  `main`. Los instaladores no se versionan (se generan en `build/installers/`,
  dentro de `build/`, ignorada por `.gitignore`): se publican como assets del
  GitHub Release `v<versión>` con `scripts/publish-release.ps1` o
  `scripts/publish-release.sh`. Las fuentes de empaquetado están en
  `packaging/` y no existe ninguna carpeta `installers/` en el repositorio.
- Scripts: `scripts/package-windows.ps1`, `scripts/package-linux.sh`,
  `scripts/publish-update.ps1`, `scripts/publish-update.sh`,
  `scripts/publish-release.ps1` y `scripts/publish-release.sh`.
- Una especificación no se marca como `Verificada` hasta que estos artefactos
  existan y su resultado se anote en `tasks.md`.

## 8. Documentación viva

- Las especificaciones implementadas permanecen en `specs/` como registro de
  decisiones y criterios de aceptación.
- El estado de cada especificación (`Borrador`, `Aprobada`, `Implementada`,
  `Verificada`) refleja la realidad; solo se marca `Verificada` tras ejecutar y
  anotar la verificación descrita en `tasks.md`, incluida la generación de los
  instaladores y los paquetes precompilados.
