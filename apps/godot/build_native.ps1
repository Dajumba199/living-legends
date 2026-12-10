param(
    [switch]$Release
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$Profile = if ($Release) { "release" } else { "debug" }

Push-Location $RepoRoot
try {
    if ($Release) {
        cargo build -p game-godot --release
    } else {
        cargo build -p game-godot
    }
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }

    $SourceDll = Join-Path $RepoRoot "target\$Profile\game_godot.dll"
    if (-not (Test-Path $SourceDll)) {
        throw "Expected DLL not found at $SourceDll"
    }

    $DestDir = Join-Path $PSScriptRoot "bin\windows\$Profile"
    New-Item -ItemType Directory -Force -Path $DestDir | Out-Null
    $DestDll = Join-Path $DestDir "game_godot.dll"
    Copy-Item -Path $SourceDll -Destination $DestDll -Force
    Write-Output "Copied $SourceDll -> $DestDll"
}
finally {
    Pop-Location
}
