# Publica los instaladores de la versión en un GitHub Release (spec 081).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/publish-release.ps1 [-Version X.Y.Z]
# Requiere: GitHub CLI (gh) autenticado (gh auth login) y los instaladores
# generados con scripts/package-windows.ps1 y scripts/package-linux.sh.
# Sube como assets del release v<versión> los instaladores que existan:
#   build/installers/windows/VisualCodeSharp-<versión>-x64.msi
#   build/installers/linux/VisualCodeSharp-<versión>-linux-x86_64.run
#   build/installers/linux/visualcodesharp-<versión>-linux-x86_64.tar.gz
# Los paquetes de actualización (updates/) siguen en la rama main.
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

$Root = Split-Path -Parent $PSScriptRoot

function Find-Gh {
    $cmd = Get-Command gh -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($p in @(
        (Join-Path $env:ProgramFiles "GitHub CLI\gh.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "GitHub CLI\gh.exe")
    )) {
        if ($p -and (Test-Path $p)) { return $p }
    }
    throw "No se encontró GitHub CLI (gh). Instálalo desde https://cli.github.com"
}

if (-not $Version) {
    $cargoToml = [System.IO.File]::ReadAllText(
        (Join-Path $Root "Cargo.toml"),
        $Utf8NoBom)
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        throw "No se pudo leer la versión de Cargo.toml"
    }
}

$gh = Find-Gh
$tag = "v$Version"

$prev = $ErrorActionPreference
$ErrorActionPreference = "Continue"
try {
    $null = & $gh auth status 2>&1
    $authCode = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $prev
}
if ($authCode -ne 0) {
    throw "GitHub CLI no está autenticado. Ejecuta: gh auth login"
}

$candidates = @(
    (Join-Path $Root "build\installers\windows\VisualCodeSharp-$Version-x64.msi"),
    (Join-Path $Root "build\installers\linux\VisualCodeSharp-$Version-linux-x86_64.run"),
    (Join-Path $Root "build\installers\linux\visualcodesharp-$Version-linux-x86_64.tar.gz")
)
$assets = @()
foreach ($c in $candidates) {
    if (Test-Path $c) { $assets += (Resolve-Path $c).Path }
}
if ($assets.Count -eq 0) {
    throw "No hay instaladores para la versión $Version. Ejecuta antes scripts\package-windows.ps1 y scripts\package-linux.sh."
}

function Invoke-Gh {
    param([string[]]$GhArgs)
    $prev = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $output = & $gh @GhArgs 2>&1
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prev
    }
    if ($output) { $output | ForEach-Object { Write-Host "$_" } }
    return $code
}

$prev = $ErrorActionPreference
$ErrorActionPreference = "Continue"
try {
    $null = & $gh release view $tag 2>&1
    $exists = ($LASTEXITCODE -eq 0)
} finally {
    $ErrorActionPreference = $prev
}

if (-not $exists) {
    Write-Host "==> Creando release $tag…"
    $notes = "Instaladores de Visual Code Sharp $Version para Windows (MSI) y Linux (.run y tar.gz).`n`nLos paquetes de actualización automática y sus manifiestos están en la carpeta updates/ de la rama main."
    $code = Invoke-Gh @("release", "create", $tag, "--title", "Visual Code Sharp $Version", "--notes", $notes)
    if ($code -ne 0) { throw "Falló gh release create $tag." }
} else {
    Write-Host "==> El release $tag ya existe; se reemplazan los assets."
}

Write-Host "==> Subiendo instaladores a $tag…"
$uploadArgs = @("release", "upload", $tag) + $assets + @("--clobber")
$code = Invoke-Gh $uploadArgs
if ($code -ne 0) { throw "Falló gh release upload $tag." }

Write-Host "==> Assets publicados:"
foreach ($a in $assets) { Write-Host ("    " + (Split-Path $a -Leaf)) }

$prev = $ErrorActionPreference
$ErrorActionPreference = "Continue"
try {
    $url = (& $gh release view $tag --json url --jq ".url" 2>$null)
    $urlCode = $LASTEXITCODE
} finally {
    $ErrorActionPreference = $prev
}
if ($urlCode -eq 0 -and $url) {
    Write-Host "Release: $($url -join '')"
} else {
    Write-Host "Release: $tag"
}
