# Paquetes de actualización

Esta carpeta contiene los paquetes binarios precompilados que la app descarga
para actualizarse sin compilar nada en el equipo del usuario.

## Estructura

```
updates/
  windows-x86_64/
    manifest.json
    visualcodesharp-<versión>-windows-x86_64.zip
  linux-x86_64/
    manifest.json
    visualcodesharp-<versión>-linux-x86_64.tar.gz
```

Cada paquete contiene el ejecutable de la app en la raíz y la carpeta `sidecar/`
con `RoslynBridge.dll` y sus dependencias. El manifiesto de cada plataforma
tiene este formato:

```json
{
  "version": "0.2.0",
  "commit": "<sha del repositorio>",
  "package": "visualcodesharp-0.2.0-windows-x86_64.zip",
  "sha256": "<64 caracteres hexadecimales>",
  "size": 12345678
}
```

La app lee el manifiesto de su plataforma en
`https://raw.githubusercontent.com/leonardoburgosd/VisualCodeSharp/main/updates/<plataforma>/manifest.json`
(con `Cache-Control: no-cache` y un parámetro de versión para evitar la caché)
y solo ofrece la actualización si `version` es mayor que su versión instalada.
La comprobación se repite al abrir la app, al recuperar el foco de la ventana y
cada 10 minutos mientras sigue abierta. Para pruebas locales o espejos se puede
definir `VCS_UPDATES_BASE_URL` con otra URL base (por ejemplo
`http://127.0.0.1:8765`). La interfaz muestra el tamaño del
paquete (`size`) en la barra inferior, en la confirmación y en la pantalla de
actualización; durante la descarga directa con `curl` el porcentaje se calcula
con los bytes reales escritos en disco (`X,X MB de Y,Y MB`), sin animaciones que
simulen avance. Antes de instalar comprueba el tamaño y el SHA-256 del paquete. En Linux, el ejecutable y el sidecar se sustituyen con un archivo temporal y un renombrado, por lo que la instalación no falla con «Text file busy» si la app está abierta; la versión nueva se aplica al reiniciar.

## Publicar una versión nueva

1. Sube el número de versión en `Cargo.toml` (por ejemplo, `0.2.0` → `0.2.1`).
2. En Windows, ejecuta:

   ```powershell
   .\scripts\publish-update.ps1
   ```

   Genera `updates\windows-x86_64\visualcodesharp-<versión>-windows-x86_64.zip`
   y su `manifest.json`.

3. En Linux (x86_64), ejecuta:

   ```bash
   ./scripts/publish-update.sh
   ```

   Genera `updates/linux-x86_64/visualcodesharp-<versión>-linux-x86_64.tar.gz`
   y su `manifest.json`.

4. Confirma los cambios de `updates/` en Git y súbelos a `main`.

5. Publica los instaladores en el GitHub Release `v<versión>` (ya no se suben
a Git; se generan en `build/installers/`, ignorada por `.gitignore`):

   ```powershell
   .\scripts\publish-release.ps1
   ```

   ```bash
   ./scripts/publish-release.sh
   ```

   El script crea el release `v<versión>` si no existe y sube los instaladores
de esa versión que encuentre en `build/installers/` (MSI de Windows, `.run` y tar.gz
de Linux), reemplazando los assets con el mismo nombre. Requiere GitHub CLI
(`gh`) autenticado (`gh auth login`). Los instaladores se descargan en
`https://github.com/leonardoburgosd/VisualCodeSharp/releases`.

No es necesario publicar paquetes nuevos si solo cambian archivos que no forman
parte de los binarios. Los dos sistemas deben tener la misma versión en su
manifiesto para que ambos reciban la actualización.
