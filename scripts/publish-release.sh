#!/usr/bin/env bash
# Publica los instaladores de la versión en un GitHub Release (spec 081).
# Uso: ./scripts/publish-release.sh [X.Y.Z]
# Requiere: GitHub CLI (gh) autenticado (gh auth login) y los instaladores
# generados con scripts/package-windows.ps1 y scripts/package-linux.sh.
# Sube como assets del release v<versión> los instaladores que existan:
#   build/installers/windows/VisualCodeSharp-<versión>-x64.msi
#   build/installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run
#   build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz
# Los paquetes de actualización (updates/) siguen en la rama main.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${1:-}"

case "${version}" in
    -h|--help)
        echo "Uso: scripts/publish-release.sh [versión]"
        echo "Sin versión se lee de Cargo.toml. Sube los instaladores al release v<versión>."
        exit 0
        ;;
esac

if [ -z "$version" ]; then
    version="$(sed -n 's/^version = "\(.*\)"/\1/p' "${root}/Cargo.toml" | head -n 1 | tr -d '\r')"
fi
[ -n "$version" ] || { echo "No se pudo leer la versión de Cargo.toml" >&2; exit 1; }

tag="v${version}"

if ! command -v gh >/dev/null 2>&1; then
    echo "No se encontró GitHub CLI (gh). Instálalo desde https://cli.github.com" >&2
    exit 1
fi
if ! gh auth status >/dev/null 2>&1; then
    echo "GitHub CLI no está autenticado. Ejecuta: gh auth login" >&2
    exit 1
fi

assets=()
for f in \
    "${root}/build/installers/windows/VisualCodeSharp-${version}-x64.msi" \
    "${root}/build/installers/linux/VisualCodeSharp-${version}-linux-x86_64.run" \
    "${root}/build/installers/linux/visualcodesharp-${version}-linux-x86_64.tar.gz"; do
    if [ -f "$f" ]; then
        assets+=("$f")
    fi
done

if [ "${#assets[@]}" -eq 0 ]; then
    echo "No hay instaladores para la versión ${version}. Ejecuta antes scripts/package-windows.ps1 y scripts/package-linux.sh." >&2
    exit 1
fi

if gh release view "$tag" >/dev/null 2>&1; then
    echo "==> El release ${tag} ya existe; se reemplazan los assets."
else
    echo "==> Creando release ${tag}…"
    gh release create "$tag" \
        --title "Visual Code Sharp ${version}" \
        --notes "Instaladores de Visual Code Sharp ${version} para Windows (MSI) y Linux (.run y tar.gz).

Los paquetes de actualización automática y sus manifiestos están en la carpeta updates/ de la rama main."
fi

echo "==> Subiendo instaladores a ${tag}…"
gh release upload "$tag" "${assets[@]}" --clobber

echo "==> Assets publicados:"
for f in "${assets[@]}"; do
    echo "    $(basename "$f")"
done

url="$(gh release view "$tag" --json url --jq .url 2>/dev/null || true)"
if [ -n "$url" ]; then
    echo "Release: ${url}"
else
    echo "Release: ${tag}"
fi
