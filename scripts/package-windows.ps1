# Genera build/installers/windows/VisualCodeSharp-<versión>-x64.msi (spec 051).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/package-windows.ps1
# Requiere: Rust (cargo), .NET SDK y WiX Toolset v5
# (`dotnet tool install --global wix --version "5.*"`).
param(
    [string]$Version = ""
)

$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Payload = Join-Path $Root "build\msi\payload"
$SidecarOut = Join-Path $Payload "sidecar"
$OutDir = Join-Path $Root "build\installers\windows"
$Wxs = Join-Path $Root "packaging\windows\VisualCodeSharp.wxs"
$Icon = Join-Path $Root "packaging\windows\icon.ico"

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

function Find-Wix {
    $cmd = Get-Command wix -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $local = Join-Path $env:USERPROFILE ".dotnet\tools\wix.exe"
    if (Test-Path $local) { return $local }
    throw "No se encontró WiX Toolset v5. Instálalo con: dotnet tool install --global wix --version `"5.*`""
}

if (-not $Version) {
    $cargoToml = [System.IO.File]::ReadAllText(
        (Join-Path $Root "Cargo.toml"),
        (New-Object System.Text.UTF8Encoding($false)))
    if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}

# tree-sitter compila C con gcc de MSYS2; si existe, se añade al PATH.
$msys = "C:\msys64\mingw64\bin"
if ((Test-Path $msys) -and (($env:PATH -split ';') -notcontains $msys)) {
    $env:PATH = $msys + ";" + $env:PATH
}

# El host MSVC necesita rc.exe del Windows SDK para incrustar el icono del
# ejecutable. Se busca la versión x64 más reciente instalada.
$sdkRoots = @()
if (${env:ProgramFiles(x86)}) {
    $sdkRoots += (Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin")
}
if ($env:ProgramFiles) {
    $sdkRoots += (Join-Path $env:ProgramFiles "Windows Kits\10\bin")
}
foreach ($sdkRoot in $sdkRoots) {
    if (-not (Test-Path $sdkRoot)) { continue }
    $rc = Get-ChildItem $sdkRoot -Recurse -Filter rc.exe -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -match '\\x64\\rc\.exe$' } |
        Sort-Object FullName -Descending |
        Select-Object -First 1
    if ($rc) {
        if (($env:PATH -split ';') -notcontains $rc.DirectoryName) {
            $env:PATH = $rc.DirectoryName + ";" + $env:PATH
        }
        break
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
Write-Host "==> 1/4 Compilando visualcodesharp (Rust, Release)…"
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
New-Item -ItemType Directory -Path $OutDir -Force | Out-Null
$msi = Join-Path $OutDir "VisualCodeSharp-$Version-x64.msi"
$pdb = Join-Path $Root "build\msi\VisualCodeSharp.wixpdb"
$payloadArg = (Resolve-Path $Payload).Path
$iconArg = (Resolve-Path $Icon).Path
& $wix build $Wxs -arch x64 `
    -d "Version=$Version" `
    -d "PayloadDir=$payloadArg" `
    -d "IconFile=$iconArg" `
    -pdb $pdb `
    -o $msi
if ($LASTEXITCODE -ne 0) { throw "Falló wix build." }
if (-not (Test-Path $msi)) { throw "No se generó el MSI." }

Write-Host "MSI generado: $msi"
