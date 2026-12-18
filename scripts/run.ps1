param(
    [switch]$NoBuild
)

# Builds (unless -NoBuild) and starts VisualCodeSharp in Debug.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

if (-not $NoBuild) {
    & (Join-Path $PSScriptRoot "build.ps1") -Configuration Debug
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$mingw = "C:\msys64\mingw64\bin"
if (Test-Path $mingw) { $env:PATH = "$mingw;$env:PATH" }

Push-Location $root
try {
    cargo run -p visualcodesharp
} finally {
    Pop-Location
}
