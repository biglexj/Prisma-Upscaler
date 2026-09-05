# ==============================================================================
# Prisma Upscaler - Compilación y Publicación Local de Binarios para Windows
# Autor: biglexj
# ==============================================================================

param(
    [switch]$AddToPath
)

$ErrorActionPreference = "Stop"
$ProjectRoot = (Get-Item $PSScriptRoot).Parent.FullName
$BinDir = Join-Path $ProjectRoot "bin"
$TargetExe = Join-Path $ProjectRoot "target\release\prisma-upscaler-cli.exe"

Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host "  🚀 Compilando Prisma Upscaler CLI (Release)...     " -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

Set-Location $ProjectRoot
cargo build --release -p prisma-upscaler-cli

if (!(Test-Path $TargetExe)) {
    throw "Error: No se encontró el binario compilado en $TargetExe"
}

if (!(Test-Path $BinDir)) {
    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
}

# Copiar ejecutables a la carpeta bin/
$DestExe = Join-Path $BinDir "prisma-upscaler.exe"
$DestAlias = Join-Path $BinDir "upscale.exe"

Copy-Item -Path $TargetExe -Destination $DestExe -Force
Copy-Item -Path $TargetExe -Destination $DestAlias -Force

Write-Host "`n✅ Binarios listos en la carpeta 'bin':" -ForegroundColor Green
Write-Host "   • $DestExe" -ForegroundColor Yellow
Write-Host "   • $DestAlias" -ForegroundColor Yellow

# Comprobar o agregar al PATH del usuario si se solicita
if ($AddToPath) {
    $currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($currentPath -notlike "*$BinDir*") {
        Write-Host "`n➕ Agregando '$BinDir' al PATH del usuario..." -ForegroundColor Cyan
        [Environment]::SetEnvironmentVariable("Path", "$currentPath;$BinDir", "User")
        Write-Host "✅ PATH actualizado exitosamente. (Reinicia la terminal para aplicar)" -ForegroundColor Green
    } else {
        Write-Host "`nℹ️ '$BinDir' ya está en tu PATH de usuario." -ForegroundColor Cyan
    }
}

Write-Host "`n🎉 ¡Listo al 10,000 millones por ciento! Ya puedes invocar 'upscale' desde cualquier lugar." -ForegroundColor Green
