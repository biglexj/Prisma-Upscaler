# ==============================================================================
# install-cli.ps1 — Instalador del CLI de Prisma Upscaler
# Registra automáticamente el CLI en el PATH de Windows del usuario.
# Autor: biglexj (2026) - MIT
# ==============================================================================

$ErrorActionPreference = "Stop"

$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\PrismaUpscalerCLI"
$BinSourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path

# Si se ejecuta desde scripts/installer, buscar en release/ o en la carpeta actual
if (Test-Path (Join-Path $BinSourceDir "..\..\release\prisma-upscaler-cli.exe")) {
    $BinSourceDir = (Resolve-Path (Join-Path $BinSourceDir "..\..\release")).Path
} elseif (Test-Path (Join-Path $BinSourceDir "..\release\prisma-upscaler-cli.exe")) {
    $BinSourceDir = (Resolve-Path (Join-Path $BinSourceDir "..\release")).Path
}

$cliExe = Join-Path $BinSourceDir "prisma-upscaler-cli.exe"
$upscaleExe = Join-Path $BinSourceDir "upscale.exe"

if (-not (Test-Path $cliExe)) {
    throw "No se encontró prisma-upscaler-cli.exe en $BinSourceDir"
}

Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  🚀 Instalando Prisma Upscaler CLI en Windows...    " -ForegroundColor Cyan
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan

# 1. Crear directorio de instalación
if (-not (Test-Path $InstallDir)) {
    New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
}

# 2. Copiar binarios
Copy-Item -Path $cliExe -Destination (Join-Path $InstallDir "prisma-upscaler-cli.exe") -Force
if (Test-Path $upscaleExe) {
    Copy-Item -Path $upscaleExe -Destination (Join-Path $InstallDir "upscale.exe") -Force
}

Write-Host "📁 Instalado en: $InstallDir" -ForegroundColor Green

# 3. Registrar en el PATH de usuario
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($userPath -notlike "*$InstallDir*") {
    $newPath = if ($userPath) { "$userPath;$InstallDir" } else { $InstallDir }
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
    Write-Host "✅ Registrado en el PATH de Windows exitosamente." -ForegroundColor Green
} else {
    Write-Host "ℹ️ La ruta ya se encuentra en tu PATH de usuario." -ForegroundColor Yellow
}

# 4. Crear script de desinstalación
$uninstallScript = @"
`$ErrorActionPreference = 'SilentlyContinue'
`$InstallDir = '$InstallDir'
`$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (`$userPath -like '*$InstallDir*') {
    `$cleanedPath = (`$userPath.Split(';') | Where-Object { `$_ -and `$_ -ne `$InstallDir }) -join ';'
    [Environment]::SetEnvironmentVariable('Path', `$cleanedPath, 'User')
}
Remove-Item -Path `$InstallDir -Recurse -Force
Write-Host 'Prisma Upscaler CLI desinstalado correctamente.' -ForegroundColor Green
"@
Set-Content -Path (Join-Path $InstallDir "uninstall-cli.ps1") -Value $uninstallScript -Encoding UTF8

Write-Host "`n🎉 ¡Instalación completada!" -ForegroundColor Cyan
Write-Host "Puedes abrir una nueva terminal y ejecutar:" -ForegroundColor White
Write-Host "   > upscale --help" -ForegroundColor Yellow
Write-Host "   > prisma-upscaler-cli --help" -ForegroundColor Yellow
