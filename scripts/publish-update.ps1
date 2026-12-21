# Genera el paquete de actualización de Windows y su manifiesto (spec 060).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/publish-update.ps1
# Resultado:
#   updates/windows-x86_64/visualcodesharp-<versión>-windows-x86_64.zip
#   updates/windows-x86_64/manifest.json
# Requiere: Rust (cargo) y .NET SDK 10.
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)

$Root = Split-Path -Parent $PSScriptRoot
$Platform = "windows-x86_64"
$OutDir = Join-Path $Root "updates\$Platform"
$Stage = Join-Path $Root "build\update\windows"
$SidecarOut = Join-Path $Stage "sidecar"

function Find-DotNet {
    $candidates = @()
    $cmd = Get-Command dotnet -ErrorAction SilentlyContinue
    if ($cmd) { $candidates += $cmd.Source }
    $candidates += @(
        (Join-Path $env:USERPROFILE ".dotnet\dotnet.exe"),
        (Join-Path $env:ProgramFiles "dotnet\dotnet.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "dotnet\dotnet.exe")
    )
    $fallback = $null
    foreach ($c in $candidates) {
        if (-not $c -or -not (Test-Path $c)) { continue }
        if (-not $fallback) { $fallback = $c }
        $ver = (& $c --version 2>$null)
        if ($LASTEXITCODE -eq 0 -and "$ver" -match '^10\.') { return $c }
    }
    if ($fallback) { return $fallback }
    throw "No se encontró .NET SDK. Instálalo desde https://dotnet.microsoft.com/download"
}

function Find-Cargo {
    $cmd = Get-Command cargo -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $cargoPath = Join-Path $env:USERPROFILE ".cargo\bin\cargo.exe"
    if (Test-Path $cargoPath) {
        $env:PATH = (Join-Path $env:USERPROFILE ".cargo\bin") + ";" + $env:PATH
        return $cargoPath
    }
    throw "No se encontró cargo (Rust). Instálalo desde https://rustup.rs"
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

$commit = $env:VCS_BUILD_COMMIT
if (-not $commit) {
    $commit = (& git -C $Root rev-parse HEAD 2>$null)
    if ($LASTEXITCODE -ne 0 -or -not $commit) {
        $commit = ""
    }
    $commit = "$commit".Trim()
}

# tree-sitter compila C con gcc de MSYS2; si existe, se añade al PATH.
$msys = "C:\msys64\mingw64\bin"
if ((Test-Path $msys) -and (($env:PATH -split ';') -notcontains $msys)) {
    $env:PATH = $msys + ";" + $env:PATH
}

$dotnet = Find-DotNet
$cargo = Find-Cargo

Write-Host "==> Versión: $Version"
Write-Host "==> 1/4 Compilando visualcodesharp (Rust, Release)…"
if ($commit) { $env:VCS_BUILD_COMMIT = $commit }
& $cargo build --release -p visualcodesharp
if ($LASTEXITCODE -ne 0) { throw "Falló cargo build." }

Write-Host "==> 2/4 Publicando el sidecar RoslynBridge (win-x64)…"
if (Test-Path $Stage) { Remove-Item $Stage -Recurse -Force }
New-Item -ItemType Directory -Path $SidecarOut -Force | Out-Null
& $dotnet publish (Join-Path $Root "src-dotnet\RoslynBridge\RoslynBridge.csproj") `
    -c Release -r win-x64 --self-contained false -o $SidecarOut -v minimal
if ($LASTEXITCODE -ne 0) { throw "Falló dotnet publish del sidecar." }

Write-Host "==> 3/4 Empaquetando el ZIP de actualización…"
$exe = Join-Path $Root "target\release\visualcodesharp.exe"
if (-not (Test-Path $exe)) { throw "No se generó $exe." }
Copy-Item $exe (Join-Path $Stage "visualcodesharp.exe")
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$packageName = "visualcodesharp-$Version-$Platform.zip"
$packagePath = Join-Path $OutDir $packageName
if (Test-Path $packagePath) { Remove-Item $packagePath -Force }
Compress-Archive -Path (Join-Path $Stage "visualcodesharp.exe"), (Join-Path $Stage "sidecar") `
    -DestinationPath $packagePath -CompressionLevel Optimal

Write-Host "==> 4/4 Calculando SHA-256 y escribiendo el manifiesto…"
$hash = (Get-FileHash -Algorithm SHA256 -Path $packagePath).Hash.ToLowerInvariant()
$size = (Get-Item $packagePath).Length
$manifest = [ordered]@{
    version = $Version
    commit  = $commit
    package = $packageName
    sha256  = $hash
    size    = $size
}
$manifestPath = Join-Path $OutDir "manifest.json"
$json = ($manifest | ConvertTo-Json) + "`n"
[System.IO.File]::WriteAllText($manifestPath, $json, $Utf8NoBom)

Write-Host "Paquete generado: $packagePath"
Write-Host "Manifiesto generado: $manifestPath"
