# Builds BZCC_Sprite_Viewer.exe and puts it beside this script.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Copy-Item target\release\BZCC_Sprite_Viewer.exe . -Force
    Write-Output "Built $(Join-Path $PSScriptRoot 'BZCC_Sprite_Viewer.exe')"
} finally {
    Pop-Location
}
