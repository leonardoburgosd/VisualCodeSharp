# Especificación 069 — Actualizador con tamaño visible, progreso real de descarga y detección periódica

- **Estado:** Verificada
- **Fecha:** 2026-12-21
- **Ámbito:** `crates/app/src/app.rs`, `crates/app/src/updater.rs`, `crates/app/src/launch.rs`, `updates/README.md`, `README.md`
- **Relación con otras especificaciones:** corrige y completa la interfaz y el progreso de la spec 060 (paquetes precompilados) y la detección de la spec 058 sin cambiar el formato de los paquetes ni el de los manifiestos.

## 1. Contexto y problema

La pantalla de actualización muestra dos barras de progreso, pero el porcentaje de
descarga no refleja los bytes reales. Mientras `curl` descarga el paquete, la app
anima la barra según el tiempo transcurrido y la limita al 95 %
(`update_progress` en `app.rs`), porque `curl -s` no imprime el medidor de
progreso y el runner lee líneas completas. El resultado es que la barra se queda
fija en «95 %» durante minutos y la barra de instalación indica «Esperando a que
termine la descarga…». Además, el manifiesto ya incluye el tamaño del paquete
(`size`), pero la interfaz nunca lo muestra.

Por otro lado, la comprobación de actualizaciones solo se ejecuta una vez al
abrir la aplicación. Si el usuario publica una versión nueva en GitHub mientras
la app sigue abierta, no aparece el aviso hasta reiniciar o pulsar
**Ayuda → Buscar actualizaciones**. Tampoco se envían cabeceras para evitar la
caché de `raw.githubusercontent.com`.

## 2. Objetivos y no objetivos

### Objetivos

- Mostrar el tamaño del paquete de actualización en la barra inferior de inicio,
  en el diálogo de confirmación y en la pantalla de actualización.
- Calcular el porcentaje de descarga con los bytes reales escritos en disco
  frente al tamaño del manifiesto, sin animaciones que simulan avances ni topes
  artificiales al 95 %.
- Mostrar los megas descargados y el total mientras se descarga.
- Distinguir de forma honesta las fases: descarga, verificación, extracción e
  instalación.
- Detectar versiones nuevas publicadas en GitHub sin reiniciar la app
  (comprobación periódica y al recuperar el foco, con límite de frecuencia).
- Evitar la caché del manifiesto en la comprobación.
- Limpiar la descarga parcial al cancelar.

### Fuera de alcance

- Cambiar el formato de `updates/<plataforma>/manifest.json` o el nombre de los
  paquetes.
- Usar GitHub Releases en lugar de los manifiestos de `main`.
- Cambiar el mecanismo de verificación SHA-256, extracción o copia de seguridad.
- Añadir dependencias nuevas: se sigue usando `curl`, `git`, `tar` y
  `serde_json`.
- Cambiar el diseño general de la ventana de inicio o del IDE.

## 3. Historias de usuario

- **US-1:** Como usuario quiero ver cuánto pesa la actualización antes de
  aceptarla y durante la descarga.
- **US-2:** Como usuario quiero que el porcentaje de descarga avance según los
  datos que llegan de verdad, no según un temporizador, para saber si la
  descarga sigue activa o se ha quedado parada.
- **US-3:** Como usuario quiero que la app detecte una versión publicada en
  GitHub mientras está abierta, sin tener que reiniciar.

## 4. Requisitos funcionales

### FR-001 — Tamaño visible

- `updater::format_size(bytes)` formatea el tamaño en B, KB, MB o GB con una
  precisión legible y coma decimal en español (por ejemplo, `15,3 MB`).
- Si el manifiesto incluye `size`, la barra inferior «Nueva actualización»
  muestra «Nueva actualización · 15,3 MB».
- El diálogo de confirmación indica el tamaño junto a la versión: «Se descargará
  la versión X.Y.Z (15,3 MB)».
- La pantalla de actualización muestra el tamaño en el subtítulo («Versión X.Y.Z
  de Visual Code Sharp · 15,3 MB»).
- Si el manifiesto no incluye `size`, se omite el tamaño sin mostrar errores.

### FR-002 — Progreso real de descarga

- Durante la descarga directa con `curl` (fase 1), el progreso de la barra de
  descarga se calcula como `bytes_escritos / size` del paquete en
  `updates/<versión>/<paquete>`, acotado entre 0 y 1.
- La interfaz se repinta al menos cada 100 ms mientras la actualización está en
  curso para actualizar la barra con el tamaño real del archivo.
- El texto de la descarga indica los megabytes descargados, el total y el
  porcentaje: «Descargando… 4,2 MB de 15,3 MB (27 %)».
- La barra de descarga solo llega al 100 % cuando el archivo alcanza el tamaño
  esperado o ya se ha extraído. No se usa ninguna animación por tiempo para
  simular un porcentaje cuando se conoce el tamaño.
- Si el manifiesto no tiene `size`, se muestra el tamaño descargado sin
  porcentaje y la barra usa un avance indeterminado; nunca un porcentaje falso.
- En la alternativa con Git (fases 2 y 3) no hay un tamaño de archivo único: la
  barra usa un avance indeterminado y el texto indica «Descargando el paquete
  con Git…».
- Si la descarga termina y la verificación SHA-256 está en curso, el texto indica
  «Descarga completada. Verificando integridad…».

### FR-003 — Fases de instalación honestas

- Durante la descarga, la barra de instalación permanece en 0 y el texto indica
  «Pendiente de la descarga».
- Durante la extracción e instalación (fase 4), la barra de instalación usa un
  avance indeterminado con el texto «Extrayendo e instalando los archivos
  nuevos…», sin mostrar porcentajes simulados.
- Al completar la instalación, la barra de instalación llega al 100 % y el texto
  indica «Instalación completada».
- Se elimina el texto «Esperando a que termine la descarga…».

### FR-004 — Detección periódica de versiones publicadas en GitHub

- La comprobación de actualizaciones se mantiene al abrir la app y con
  **Ayuda → Buscar actualizaciones**.
- Mientras la app está abierta se repite automáticamente cada 10 minutos.
- Al recuperar el foco la ventana (por ejemplo, al volver a la app después de
  publicar una versión en GitHub), se comprueba si hay actualización, siempre que
  no haya una comprobación en curso ni se haya intentado otra en los últimos
  60 segundos.
- La comprobación con `curl` del manifiesto añade una cabecera
  `Cache-Control: no-cache` y un parámetro de versión basado en la hora actual
  para evitar respuestas cacheadas de `raw.githubusercontent.com`.
- La alternativa con Git (clon disperso de `main`) se mantiene como respaldo.

### FR-005 — Cancelación y errores

- Si el usuario cancela durante la descarga, se detiene el proceso, se borra la
  carpeta de descarga parcial de esa versión y se muestra el estado de
  cancelación conservando la versión actual.
- Un error de descarga, verificación, extracción o instalación conserva la
  versión actual y muestra el motivo en la pantalla de actualización y en
  Salida.
- La cancelación en cualquier fase no deja la interfaz bloqueada ni con barras
  de progreso activas.

### FR-006 — Pruebas y documentación

- Pruebas unitarias para `format_size` (B, KB, MB, GB y coma decimal) y para el
  cálculo del progreso a partir de bytes y tamaño (incluido tamaño desconocido o
  cero).
- `README.md` y `updates/README.md` describen el tamaño visible, el progreso por
  bytes y la comprobación periódica.
- `specs/README.md` incluye esta especificación.
- La versión del espacio de trabajo sube a `0.12.0` y se generan los
  instaladores y paquetes de actualización de esa versión.

## 5. Requisitos no funcionales

- Sin dependencias nuevas en `Cargo.toml`.
- La comprobación y la descarga siguen en segundo plano; la interfaz nunca se
  bloquea.
- Los textos visibles están en español.
- Los archivos fuente y scripts se mantienen en UTF-8 sin BOM.

## 6. Casos límite y manejo de errores

- **Manifiesto sin `size`:** se muestra el tamaño descargado sin porcentaje y la
  barra usa avance indeterminado.
- **Paquete inexistente todavía:** el progreso empieza en 0.
- **El archivo descargado supera el tamaño esperado:** el progreso se acota al
  100 % y la verificación posterior detectará el error de tamaño.
- **Descarga con Git:** no se muestra porcentaje, solo avance indeterminado.
- **Comprobación fallida sin red:** no se muestra aviso; el temporizador se
  reinicia y no se reintenta en cada repintado.
- **Foco recuperado repetidamente:** la comprobación automática está limitada a
  una vez cada 60 segundos.
- **Cancelación durante la descarga:** se borra el paquete parcial.

## 7. Criterios de aceptación de la iteración

- **AC-001:** La barra inferior, el diálogo de confirmación y la pantalla de
  actualización muestran el tamaño del paquete cuando el manifiesto lo incluye.
- **AC-002:** Durante una descarga directa, la barra y el texto avanzan según
  los bytes reales del archivo y muestran «X,X MB de Y,Y MB (NN %)»; la barra no
  se queda fija en un 95 % artificial.
- **AC-003:** Durante la descarga la barra de instalación está en «Pendiente de
  la descarga»; durante la extracción usa avance indeterminado sin porcentaje y
  al terminar muestra «Instalación completada».
- **AC-004:** La app repite la comprobación cada 10 minutos y al recuperar el
  foco (con límite de 60 s); la petición del manifiesto usa `Cache-Control:
  no-cache` y un parámetro de versión.
- **AC-005:** Cancelar una descarga elimina la carpeta parcial y conserva la
  versión instalada.
- **AC-006:** Existen pruebas unitarias de `format_size` y del cálculo de
  progreso.
- **AC-007:** `cargo check --workspace --all-targets` sin errores ni avisos,
  `cargo test --workspace` en verde y `scripts\build.ps1 -Configuration Debug`
  termina con código 0.
- **AC-008:** Se generan los instaladores y paquetes de actualización `0.12.0`,
  se actualizan `README.md`, `updates/README.md`, `specs/README.md` y
  `tasks.md`, y la especificación queda como `Verificada`.

## 8. Preguntas abiertas

- Ninguna.
