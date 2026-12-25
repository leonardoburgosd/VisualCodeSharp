# Especificación 072 — Actualización en Linux con el ejecutable en uso

- **Estado:** Verificada
- **Fecha:** 2026-12-25
- **Ámbito:** `crates/app/src/updater.rs`, `README.md`, `updates/README.md`, `specs/README.md`
- **Relación con otras especificaciones:** corrige la sustitución del ejecutable y del sidecar en Linux de la spec 060 (`install_package`) sin cambiar el formato de los paquetes ni el de los manifiestos.

## 1. Contexto y problema

En Linux, al actualizar desde la app, la instalación falla con:

> No se pudo instalar la actualización: No se pudo instalar el ejecutable: Text file busy (os error 26)

La causa es que `updater::install_package` copia el ejecutable nuevo directamente sobre
el que está en marcha (`std::fs::copy` abre el destino para escritura y lo trunca).
En Linux, abrir para escritura un ejecutable que un proceso está ejecutando
devuelve `ETXTBSY` («Text file busy»). El mismo problema puede aparecer al
copiar un `.dll` del sidecar que el proceso `dotnet` tenga mapeado.

## 2. Objetivos y no objetivos

### Objetivos

- Instalar el ejecutable y el sidecar nuevos en Linux aunque el ejecutable
  actual esté en ejecución.
- Conservar el permiso de ejecución (`0755`) del ejecutable y del sidecar.
- Mantener el comportamiento de Windows (renombrado a `.old` y copia directa).
- No dejar archivos temporales si el reemplazo falla.

### Fuera de alcance

- Cambiar el formato de los paquetes o manifiestos.
- Detener el proceso actual o reiniciar la app automáticamente.
- Añadir dependencias nuevas.

## 3. Requisitos funcionales

- **FR-001:** En Unix, `replace_file(source, target)` copia `source` a un archivo
  temporal en la misma carpeta que `target` (nombre `.<destino>.new-<pid>`),
  aplica los permisos de `source` (conservando `0755` si es ejecutable) y
  renombra el temporal sobre `target`.
- **FR-002:** `replace_file` sustituye el destino aunque un proceso esté
  ejecutando o mapeando el archivo destino. Si el renombrado falla, borra el
  temporal y devuelve el error.
- **FR-003:** `install_package` usa `replace_file` para instalar el ejecutable
  en Unix y `copy_dir_files` usa `replace_file` para cada archivo del sidecar.
- **FR-004:** En Windows se mantiene la copia directa y el renombrado a `.old`
  del ejecutable.
- **FR-005:** La prueba `chat::tests::resolve_path_rejects_escape_and_absolute`
  solo comprueba la ruta `C:/Windows/win.ini` en Windows, para que
  `cargo test` también pase en Linux.

## 4. Requisitos no funcionales

- Sin dependencias nuevas.
- Pruebas unitarias de `replace_file`:
  - sobrescribe el contenido y conserva el permiso `0755`;
  - no deja archivos temporales `.new-`;
  - en Unix, reemplaza un ejecutable mientras un proceso hijo lo está usando.

## 5. Criterios de aceptación

- **AC-001:** En Linux, una actualización instala el ejecutable nuevo sin el
  error `Text file busy` incluso con la app abierta.
- **AC-002:** `cargo check --workspace --all-targets` y
  `cargo test -p visualcodesharp` pasan.
- **AC-003:** La versión sube a `0.18.0`, se actualizan `README.md`,
  `updates/README.md` y `specs/README.md`, y se generan los artefactos de
  Windows y Linux.
