#!/usr/bin/env bash
# Genera build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz y el
# instalador ejecutable VisualCodeSharp-<versión>-linux-x86_64.run con la app
# compilada en Release, el sidecar Roslyn, el icono, el lanzador .desktop y
# packaging/linux/install.sh (spec 063).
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
run_name="VisualCodeSharp-${version}-linux-x86_64.run"
out_dir="${root}/build/installers/linux"
stage="${root}/build/linux/${name}"
rm -rf "$stage"
mkdir -p "${stage}/bin" "${stage}/lib/visualcodesharp/sidecar" "${stage}/share/applications" "${stage}/share/icons/hicolor/256x256/apps" "$out_dir"

cat "$app_src" > "${stage}/bin/visualcodesharp"
cp "${sidecar_src}"/*.dll "${stage}/lib/visualcodesharp/sidecar/"
cp "${sidecar_src}"/*.json "${stage}/lib/visualcodesharp/sidecar/"
cp "${root}/crates/app/assets/icon.png" "${stage}/share/icons/hicolor/256x256/apps/visualcodesharp.png"
cp "${root}/packaging/linux/install.sh" "${stage}/install.sh"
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
StartupWMClass=visualcodesharp
StartupNotify=true
EOF

cat > "${stage}/LEEME.txt" <<EOF
VisualCodeSharp ${version} para Linux x86_64
===========================================

Requisitos:
- .NET 10 Runtime (dotnet) en el PATH o en ~/.dotnet/dotnet.
- Bibliotecas de ventana/OpenGL del escritorio (X11 o Wayland).
- Para actualizar desde la app: curl y tar (no hace falta Rust ni el SDK de .NET).

Instalación más fácil (doble clic):
  Usa el archivo VisualCodeSharp-${version}-linux-x86_64.run que está junto a
  este tar.gz. Instala la app en ~/.local, crea el lanzador en el menú de
  aplicaciones y el icono de la barra de tareas sin pedir contraseña.

Instalación desde este paquete descomprimido:
  ./install.sh

Instalación en el sistema:
  sudo ./install.sh --prefix /usr/local

La app también crea el lanzador y el icono en ~/.local/share al abrirse, aunque
se ejecute directamente ./bin/visualcodesharp.
EOF

tar -czf "${out_dir}/${name}.tar.gz" -C "${root}/build/linux" "${name}"

# Instalador ejecutable: cabecera bash + el mismo paquete comprimido.
run_path="${out_dir}/${run_name}"
cat > "$run_path" <<'EOF'
#!/usr/bin/env bash
# Instalador ejecutable de VisualCodeSharp para Linux (spec 063).
# Doble clic o: ./VisualCodeSharp-<versión>-linux-x86_64.run [--prefix DIR]
set -euo pipefail

self="$0"
line="$(awk '/^__VCS_PAYLOAD__$/ { print NR + 1; exit }' "$self")"
if [ -z "${line:-}" ]; then
    echo "No se encontró el paquete interno del instalador." >&2
    exit 1
fi
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
tail -n +"$line" "$self" | tar -xzf - -C "$tmp"
bash "${tmp}/install.sh" "$@"
exit 0
__VCS_PAYLOAD__
EOF
# El paquete interno lleva install.sh, bin/, lib/ y share/ en la raíz.
tar -czf - -C "$stage" . >> "$run_path"
chmod +x "$run_path"

rm -rf "$stage"
echo "Paquete creado: build/installers/linux/${name}.tar.gz"
echo "Instalador creado: build/installers/linux/${run_name}"
