param(
    [ValidateSet('release', 'debug')]
    [string] $Configuration = 'release'
)

$ErrorActionPreference = 'Stop'
$projectRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$workspaceRoot = (Resolve-Path (Join-Path $projectRoot '..')).Path
$cargoTargetRoot = if ($env:CARGO_TARGET_DIR) {
    [System.IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)
} else {
    Join-Path $projectRoot 'target'
}

if ($env:OPENJELLYKIT_MINGW_BIN) {
    $mingwBin = (Resolve-Path $env:OPENJELLYKIT_MINGW_BIN).Path
    $env:PATH = "$mingwBin;$env:PATH"
    $target = 'x86_64-pc-windows-gnu'
    $toolchainArgument = '+stable-x86_64-pc-windows-gnu'
} else {
    $target = 'x86_64-pc-windows-msvc'
    $toolchainArgument = '+stable'
}

$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (!(Test-Path -LiteralPath $cargo)) { throw 'Rust/Cargo is not installed. Follow BUILDING.md first.' }

Push-Location $workspaceRoot
try {
    & $cargo $toolchainArgument build --manifest-path (Join-Path $projectRoot 'Cargo.toml') --target $target "--$Configuration"
    if ($LASTEXITCODE -ne 0) { throw "Cargo build failed with exit code $LASTEXITCODE" }
} finally {
    Pop-Location
}

$binaryName = 'openjellykit-native.exe'
$builtExecutable = Join-Path $cargoTargetRoot "$target\$Configuration\$binaryName"
if (!(Test-Path -LiteralPath $builtExecutable)) { throw "Build succeeded but executable was not found: $builtExecutable" }

$distribution = Join-Path $projectRoot 'dist'
New-Item -ItemType Directory -Path $distribution -Force | Out-Null
$portableExecutable = Join-Path $distribution 'OpenJellyKit.exe'
Copy-Item -LiteralPath $builtExecutable -Destination $portableExecutable -Force
$archive = Join-Path $distribution 'OpenJellyKit-Windows-x64.zip'
Compress-Archive -LiteralPath $portableExecutable -DestinationPath $archive -Force
Write-Output "Portable Windows executable: $portableExecutable"
Write-Output "Portable Windows archive: $archive"
