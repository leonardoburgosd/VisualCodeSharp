#!/usr/bin/env bash
# Compila RoslynBridge (.NET 10) y la app Rust en Linux/macOS.
# Uso: scripts/build.sh [--release|--debug]
set -euo pipefail

configuration="Debug"
cargo_flags=()
for arg in "$@"; do
    case "$arg" in
        --release|-r) configuration="Release"; cargo_flags+=("--release") ;;
        --debug|-d) configuration="Debug" ;;
        -h|--help)
            echo "Uso: scripts/build.sh [--release|--debug]"
            exit 0
            ;;
        *)
            echo "Opción no reconocida: $arg" >&2
            exit 2
            ;;
    esac
done

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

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

echo "==> Building RoslynBridge (${configuration}) with ${dotnet}"
"$dotnet" build "${root}/src-dotnet/RoslynBridge/RoslynBridge.csproj" -c "${configuration}" -v minimal

if ! command -v cargo >/dev/null 2>&1; then
    echo "No se encontró cargo. Instala Rust con rustup." >&2
    exit 1
fi

cd "$root"
if [ "${configuration}" = "Release" ]; then
    echo "==> cargo build --release -p visualcodesharp"
    cargo build --release -p visualcodesharp
else
    echo "==> cargo build -p visualcodesharp"
    cargo build -p visualcodesharp
fi
