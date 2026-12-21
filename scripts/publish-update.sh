#!/usr/bin/env bash
# Genera el paquete de actualización de Linux y su manifiesto (spec 060).
# Uso: ./scripts/publish-update.sh
# Resultado:
#   updates/linux-x86_64/visualcodesharp-<versión>-linux-x86_64.tar.gz
#   updates/linux-x86_64/manifest.json
# Requiere: Rust (cargo), .NET SDK 10 y las dependencias de compilación de Linux.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
platform="linux-x86_64"
out_dir="${root}/updates/${platform}"
stage="${root}/build/update/linux"
sidecar_out="${stage}/sidecar"

ver_cr="$(sed -n 's/^version = "\(.*\)"/\1/p' "${root}/Cargo.toml" | head -n 1)"
version="${ver_cr%$'\r'}"
[ -n "$version" ] || { echo "No se pudo leer la versión de Cargo.toml" >&2; exit 1; }

commit="${VCS_BUILD_COMMIT:-}"
if [ -z "$commit" ]; then
    commit="$(git -C "$root" rev-parse HEAD 2>/dev/null || true)"
fi
if [ -n "$commit" ]; then
    export VCS_BUILD_COMMIT="$commit"
fi

if [ -n "${VCS_DOTNET:-}" ] && [ -x "${VCS_DOTNET}" ]; then
    dotnet="${VCS_DOTNET}"
elif [ -x "${HOME}/.dotnet/dotnet" ]; then
    dotnet="${HOME}/.dotnet/dotnet"
else
    dotnet="dotnet"
fi

if ! command -v "$dotnet" >/dev/null 2>&1 && [ ! -x "$dotnet" ]; then
    echo "No se encontró dotnet. Instala el SDK de .NET 10." >&2
    exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "No se encontró cargo. Instala Rust con rustup." >&2
    exit 1
fi

echo "==> Versión: ${version}"
echo "==> 1/4 Compilando visualcodesharp (Rust, Release)…"
(cd "$root" && cargo build --release -p visualcodesharp)

echo "==> 2/4 Publicando el sidecar RoslynBridge (linux-x64)…"
rm -rf "$stage"
mkdir -p "$sidecar_out"
"$dotnet" publish "${root}/src-dotnet/RoslynBridge/RoslynBridge.csproj" \
    -c Release -r linux-x64 --self-contained false -o "$sidecar_out" -v minimal

echo "==> 3/4 Empaquetando el tar.gz de actualización…"
exe="${root}/target/release/visualcodesharp"
if [ ! -f "$exe" ]; then
    echo "No se generó $exe." >&2
    exit 1
fi
cp "$exe" "${stage}/visualcodesharp"
chmod +x "${stage}/visualcodesharp"
mkdir -p "$out_dir"
package_name="visualcodesharp-${version}-${platform}.tar.gz"
package_path="${out_dir}/${package_name}"
tar -czf "$package_path" -C "$stage" visualcodesharp sidecar

echo "==> 4/4 Calculando SHA-256 y escribiendo el manifiesto…"
if command -v sha256sum >/dev/null 2>&1; then
    sha256="$(sha256sum "$package_path" | awk '{print $1}')"
else
    sha256="$(shasum -a 256 "$package_path" | awk '{print $1}')"
fi
size="$(wc -c < "$package_path" | tr -d ' ')"

cat > "${out_dir}/manifest.json" <<EOF
{
  "version": "${version}",
  "commit": "${commit}",
  "package": "${package_name}",
  "sha256": "${sha256}",
  "size": ${size}
}
EOF

echo "Paquete generado: ${package_path}"
echo "Manifiesto generado: ${out_dir}/manifest.json"
