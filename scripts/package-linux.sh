#!/usr/bin/env bash
# Genera installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz con la
# app compilada en Release, el sidecar Roslyn, el icono, el lanzador .desktop y
# installers/linux/install.sh.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "${root}/Cargo.toml" | head -n 1 | tr -d '\r')"
[ -n "$version" ] || version="0.1.0"

app_src="${root}/target/release/visualcodesharp"
sidecar_src="${root}/src-dotnet/RoslynBridge/bin/Release/net10.0"
if [ ! -f "$app_src" ] || [ ! -f "${sidecar_src}/RoslynBridge.dll" ]; then
    echo "Falta la compilación Release. Ejecuta antes: scripts/build.sh --release" >&2
    exit 1
fi

name="visualcodesharp-${version}-linux-x86_64"
out_dir="${root}/installers/linux"
stage="${root}/build/linux/${name}"
rm -rf "$stage"
mkdir -p "${stage}/bin" "${stage}/lib/visualcodesharp/sidecar" "${stage}/share/applications" "${stage}/share/icons/hicolor/256x256/apps" "$out_dir"

cat "$app_src" > "${stage}/bin/visualcodesharp"
cp "${sidecar_src}"/*.dll "${stage}/lib/visualcodesharp/sidecar/"
cp "${sidecar_src}"/*.json "${stage}/lib/visualcodesharp/sidecar/"
cp "${root}/crates/app/assets/icon.png" "${stage}/share/icons/hicolor/256x256/apps/visualcodesharp.png"
cp "${root}/installers/linux/install.sh" "${stage}/install.sh"
chmod +x "${stage}/install.sh" "${stage}/bin/visualcodesharp"

cat > "${stage}/visualcodesharp.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Version=1.0
Name=Visual Code Sharp
Comment=IDE ligero para C# y .NET
Exec=visualcodesharp %F
Icon=visualcodesharp
Terminal=false
Categories=Development;IDE;TextEditor;
StartupWMClass=VisualCodeSharp
EOF

cat > "${stage}/LEEME.txt" <<EOF
VisualCodeSharp ${version} para Linux x86_64
===========================================

Requisitos:
- .NET 10 Runtime (dotnet) en el PATH o en ~/.dotnet/dotnet.
- Bibliotecas de ventana/OpenGL del escritorio (X11 o Wayland).
- Para actualizar desde la app: curl y tar (no hace falta Rust ni el SDK de .NET).

Instalación por usuario (sin sudo):
  ./install.sh

Instalación en el sistema:
  sudo ./install.sh --prefix /usr/local

Para desarrollo, descomprime el paquete y ejecuta:
  ./bin/visualcodesharp
colocando el sidecar en lib/visualcodesharp/sidecar junto al binario.
EOF

tar -czf "${out_dir}/${name}.tar.gz" -C "${root}/build/linux" "${name}"
rm -rf "$stage"
echo "Paquete creado: installers/linux/${name}.tar.gz"
