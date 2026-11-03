# ==============================================================================
# build-desktop.ps1 — Compilar Desktop GUI y desplegar directamente a release/
# Autor: biglexj — Prisma Upscaler
# ==============================================================================

param(
    [switch]$NoBundle
)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$desktopDir = Join-Path $root "desktop"
$releaseDir = Join-Path $root "release"

Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  🖥️  Compilando Prisma Upscaler Desktop (Tauri v2)..." -ForegroundColor Cyan
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan

Set-Location $desktopDir
if ($NoBundle) {
    bun run tauri build --no-bundle
} else {
    bun run tauri build
}
if ($LASTEXITCODE -ne 0) { throw "Error al compilar Desktop GUI con Tauri" }

Set-Location $root
if (-not (Test-Path $releaseDir)) {
    New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null
}

$version = (Get-Content (Join-Path $desktopDir "package.json") -Raw | ConvertFrom-Json).version

Write-Host "`n📦 Sincronizando artefactos v$version a la carpeta 'release/'..." -ForegroundColor Cyan
$targetDesktopExe = Join-Path $root "target\release\prisma-upscaler-desktop.exe"
if (Test-Path $targetDesktopExe) {
    Copy-Item -Path $targetDesktopExe -Destination (Join-Path $releaseDir "prisma-upscaler-desktop.exe") -Force
    Copy-Item -Path $targetDesktopExe -Destination (Join-Path $releaseDir "prisma-upscaler.exe") -Force
    Write-Host "   • [Desktop GUI] $(Join-Path $releaseDir 'prisma-upscaler-desktop.exe')" -ForegroundColor Green
    Write-Host "   • [Desktop GUI] $(Join-Path $releaseDir 'prisma-upscaler.exe')" -ForegroundColor Green
}

$innoBuildScript = Join-Path $root "packaging\windows\build-installer.ps1"
if (Test-Path $innoBuildScript) {
    # El instalador oficial de Windows lo genera Inno Setup (Biglex Modern 2.0).
    & $innoBuildScript -Version $version -SkipBuild
    if ($LASTEXITCODE -ne 0) { throw "Error al compilar el instalador Inno Setup" }
    $setupTargetName = "Prisma_Upscaler_${version}-setup.exe"
    Write-Host "   • [Instalador Inno] $(Join-Path $releaseDir $setupTargetName)" -ForegroundColor Green
}

Write-Host "`n🎉 ¡Completado! Todos los binarios e instaladores están en 'release/'." -ForegroundColor Green
