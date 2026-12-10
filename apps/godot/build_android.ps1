param(
    [switch]$Release,
    [string]$NdkPath = "C:\Android\android-ndk-r26d",
    [int]$ApiLevel = 24
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$Profile = if ($Release) { "release" } else { "debug" }

$ToolchainBin = Join-Path $NdkPath "toolchains\llvm\prebuilt\windows-x86_64\bin"
$ClangCmd = Join-Path $ToolchainBin "aarch64-linux-android$ApiLevel-clang.cmd"
$ArExe = Join-Path $ToolchainBin "llvm-ar.exe"
$ClangExe = Join-Path $ToolchainBin "clang.exe"

if (-not (Test-Path $ClangCmd)) {
    throw "Android NDK clang wrapper not found at $ClangCmd"
}
if (-not (Test-Path $ArExe)) {
    throw "Android NDK llvm-ar not found at $ArExe"
}

$env:ANDROID_NDK_HOME = $NdkPath
$env:ANDROID_NDK_ROOT = $NdkPath
$env:CLANG_PATH = $ClangExe
$env:LIBCLANG_PATH = $ToolchainBin
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = $ClangCmd
$env:CC_aarch64_linux_android = $ClangCmd
$env:AR_aarch64_linux_android = $ArExe

Push-Location $RepoRoot
try {
    if ($Release) {
        cargo build -p game-godot --target aarch64-linux-android --release
    } else {
        cargo build -p game-godot --target aarch64-linux-android
    }
    if ($LASTEXITCODE -ne 0) {
        exit $LASTEXITCODE
    }

    $SourceSo = Join-Path $RepoRoot "target\aarch64-linux-android\$Profile\libgame_godot.so"
    if (-not (Test-Path $SourceSo)) {
        throw "Expected Android shared library not found at $SourceSo"
    }

    $DestDir = Join-Path $PSScriptRoot "bin\android\$Profile\arm64-v8a"
    New-Item -ItemType Directory -Force -Path $DestDir | Out-Null
    $DestSo = Join-Path $DestDir "libgame_godot.so"
    Copy-Item -Path $SourceSo -Destination $DestSo -Force
    Write-Output "Copied $SourceSo -> $DestSo"
}
finally {
    Pop-Location
}
