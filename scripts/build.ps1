param(
    [ValidateSet("Debug", "Release")]
    [string]$Configuration = "Debug"
)

# Builds the Roslyn sidecar (.NET 10) and the Rust application.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot

function Find-DotNet {
    $candidates = @()
    if ($env:VCS_DOTNET) { $candidates += $env:VCS_DOTNET }
    $candidates += (Join-Path $env:USERPROFILE ".dotnet\dotnet.exe")
    $candidates += (Join-Path $env:USERPROFILE ".dotnet\dotnet")
    foreach ($c in $candidates) {
        if ($c -and (Test-Path $c)) { return $c }
    }
    return "dotnet"
}

$dotnet = Find-DotNet
Write-Host "==> Building RoslynBridge ($Configuration) with $dotnet"
& $dotnet build (Join-Path $root "src-dotnet\RoslynBridge\RoslynBridge.csproj") -c $Configuration -v minimal
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# The tree-sitter grammars are C code compiled by the `cc` crate. On this machine
# the Rust GNU toolchain is used and gcc lives in msys64 but is not on PATH.
$mingw = "C:\msys64\mingw64\bin"
if ((Test-Path $mingw) -and ($env:PATH -notlike "*$mingw*")) {
    $env:PATH = "$mingw;$env:PATH"
}

Push-Location $root
try {
    if ($Configuration -eq "Release") {
        Write-Host "==> cargo build --release -p visualcodesharp"
        cargo build --release -p visualcodesharp
    } else {
        Write-Host "==> cargo build -p visualcodesharp"
        cargo build -p visualcodesharp
    }
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
