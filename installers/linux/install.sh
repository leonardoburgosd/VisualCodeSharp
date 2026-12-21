#!/usr/bin/env bash
# Instala VisualCodeSharp para el usuario actual en Linux.
# Uso: installers/linux/install.sh [--prefix ~/.local] [--build-dir DIR]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "${script_dir}/../.." && pwd)"
prefix="${PREFIX:-${HOME}/.local}"
build_dir="${root}"

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix) prefix="$2"; shift 2 ;;
        --build-dir) build_dir="$2"; shift 2 ;;
        -h|--help)
            echo "Uso: installers/linux/install.sh [--prefix ~/.local] [--build-dir DIR]"
            echo "Desde el repositorio requiere una compilación Release previa (scripts/build.sh --release)."
            exit 0
            ;;
        *) echo "Opción no reconocida: $1" >&2; exit 2 ;;
    esac
done

bin_dir="${prefix}/bin"
lib_dir="${prefix}/lib/visualcodesharp"
apps_dir="${prefix}/share/applications"
icons_dir="${prefix}/share/icons/hicolor/256x256/apps"

if [ -f "${script_dir}/bin/visualcodesharp" ]; then
    # Paquete descomprimido generado por scripts/package-linux.sh.
    app_src="${script_dir}/bin/visualcodesharp"
    sidecar_src="${script_dir}/lib/visualcodesharp/sidecar"
    icon_src="${script_dir}/share/icons/hicolor/256x256/apps/visualcodesharp.png"
else
    # Repositorio tras compilar en Release.
    app_src="${build_dir}/target/release/visualcodesharp"
    sidecar_src="${build_dir}/src-dotnet/RoslynBridge/bin/Release/net10.0"
    icon_src="${build_dir}/crates/app/assets/icon.png"
fi

if [ ! -f "$app_src" ]; then
    echo "No se encontró ${app_src}. Ejecuta antes: scripts/build.sh --release" >&2
    exit 1
fi
if [ ! -f "${sidecar_src}/RoslynBridge.dll" ]; then
    echo "No se encontró ${sidecar_src}/RoslynBridge.dll. Ejecuta antes: scripts/build.sh --release" >&2
    exit 1
fi

echo "==> Instalando VisualCodeSharp en ${prefix}"
mkdir -p "$bin_dir" "${lib_dir}/sidecar" "$apps_dir" "$icons_dir"

install -m 0755 "$app_src" "${bin_dir}/visualcodesharp"
# Copia el sidecar Roslyn y sus dependencias.
find "$sidecar_src" -maxdepth 1 -type f \( -name '*.dll' -o -name '*.json' -o -name '*.pdb' \) \
    -exec install -m 0644 {} "${lib_dir}/sidecar/" \;
if [ -f "${sidecar_src}/RoslynBridge" ]; then
    install -m 0755 "${sidecar_src}/RoslynBridge" "${lib_dir}/sidecar/RoslynBridge" || true
fi

if [ -f "$icon_src" ]; then
    install -m 0644 "$icon_src" "${icons_dir}/visualcodesharp.png"
fi

cat > "${apps_dir}/visualcodesharp.desktop" <<EOF
[Desktop Entry]
Type=Application
Version=1.0
Name=Visual Code Sharp
Comment=IDE ligero para C# y .NET
Exec=${bin_dir}/visualcodesharp %F
Path=${HOME}
Icon=visualcodesharp
Terminal=false
Categories=Development;IDE;TextEditor;
StartupWMClass=visualcodesharp
StartupNotify=true
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database "$apps_dir" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t "${prefix}/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo "Instalado: ${bin_dir}/visualcodesharp"
echo "Lanzador: ${apps_dir}/visualcodesharp.desktop"
echo "Busca «Visual Code Sharp» en el menú de aplicaciones o en el lanzador de tu escritorio."
