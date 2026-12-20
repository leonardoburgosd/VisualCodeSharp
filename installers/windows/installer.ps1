# Genera el instalador MSI de VisualCodeSharp (spec 051).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File installers/windows/installer.ps1
# Requiere: Rust (cargo), .NET SDK y WiX Toolset v5 (`dotnet tool install --global wix`).
param(
    [string]$Configuration = "Release",
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$Payload = Join-Path $Root "build\msi\payload"
$SidecarOut = Join-Path $Payload "sidecar"
$Dist = Join-Path $Root "dist"
$Wxs = Join-Path $Root "installers\windows\VisualCodeSharp.wxs"
$Icon = Join-Path $Root "installers\windows\icon.ico"

function Find-DotNet {
    $cmd = Get-Command dotnet -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $candidates = @(
        (Join-Path $env:ProgramFiles "dotnet\dotnet.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "dotnet\dotnet.exe"),
        (Join-Path $env:USERPROFILE ".dotnet\dotnet.exe")
    )
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    throw "No se encontró .NET SDK. Instálalo desde https://dotnet.microsoft.com/download"
}

function Find-Wix {
    $cmd = Get-Command wix -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $local = Join-Path $env:USERPROFILE ".dotnet\tools\wix.exe"
    if (Test-Path $local) { return $local }
    throw "No se encontró WiX Toolset v5. Instálalo con: dotnet tool install --global wix"
}

if (-not $Version) {
    $cargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}

$dotnet = Find-DotNet
$wix = Find-Wix
$cargo = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargo) {
    $cargoPath = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path $cargoPath) {
        $env:PATH = (Join-Path $env:USERPROFILE ".cargo\bin") + ";" + $env:PATH
        $cargo = Get-Command cargo
    } else {
        throw "No se encontró cargo (Rust). Instálalo desde https://rustup.rs"
    }
}

Write-Host "==> Versión: $Version"
Write-Host "==> 1/4 Compilando visualcodesharp (Rust, $Configuration)…"
& cargo build --release -p visualcodesharp
if ($LASTEXITCODE -ne 0) { throw "Falló cargo build." }

Write-Host "==> 2/4 Publicando el sidecar RoslynBridge (win-x64)…"
if (Test-Path $Payload) { Remove-Item $Payload -Recurse -Force }
New-Item -ItemType Directory -Path $SidecarOut -Force | Out-Null
& $dotnet publish (Join-Path $Root "src-dotnet\RoslynBridge\RoslynBridge.csproj") `
    -c Release -r win-x64 --self-contained false -o $SidecarOut -v minimal
if ($LASTEXITCODE -ne 0) { throw "Falló dotnet publish del sidecar." }

Write-Host "==> 3/4 Preparando archivos del instalador…"
$exe = Join-Path $Root "target\release\visualcodesharp.exe"
if (-not (Test-Path $exe)) { throw "No se generó $exe." }
Copy-Item $exe (Join-Path $Payload "visualcodesharp.exe")
foreach ($file in @("LICENSE", "README.md")) {
    $src = Join-Path $Root $file
    if (Test-Path $src) { Copy-Item $src (Join-Path $Payload $file) }
}
if (-not (Test-Path $Icon)) { throw "Falta el icono $Icon." }

Write-Host "==> 4/4 Generando el MSI con WiX…"
New-Item -ItemType Directory -Path $Dist -Force | Out-Null
$msi = Join-Path $Dist "VisualCodeSharp-$Version-x64.msi"
$payloadArg = (Resolve-Path $Payload).Path
$iconArg = (Resolve-Path $Icon).Path
& $wix build $Wxs -arch x64 `
    "-dVersion=$Version" `
    "-dPayloadDir=$payloadArg" `
    "-dIconFile=$iconArg" `
    -o $msi
if ($LASTEXITCODE -ne 0) { throw "Falló wix build." }
if (-not (Test-Path $msi)) { throw "No se generó el MSI." }

Write-Host "MSI generado: $msi"
