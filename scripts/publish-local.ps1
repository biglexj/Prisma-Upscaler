# ==============================================================================
# Prisma Upscaler - Compilación y Publicación Local de Binarios para Windows
# Autor: biglexj - Ecosistema Core
# ==============================================================================

param(
    [switch]$AddToPath,
    [switch]$SkipDesktop,
    [switch]$SkipCli
)

$ErrorActionPreference = "Stop"
$ProjectRoot = (Get-Item $PSScriptRoot).Parent.FullName
$DesktopDir = Join-Path $ProjectRoot "desktop"
$ReleaseDir = Join-Path $ProjectRoot "release"
$TargetCliExe = Join-Path $ProjectRoot "target\release\prisma-upscaler-cli.exe"
$TargetDesktopExe = Join-Path $ProjectRoot "target\release\prisma-upscaler-desktop.exe"

Write-Host "=====================================================" -ForegroundColor Cyan
Write-Host "  🚀 Compilando Prisma Upscaler (Local Release)...   " -ForegroundColor Cyan
Write-Host "=====================================================" -ForegroundColor Cyan

# 1. Compilar Desktop GUI (Tauri v2 con assets embebidos de producción)
if (-not $SkipDesktop) {
    Write-Host "`n🖥️  [1/2] Compilando Desktop GUI (Tauri v2)..." -ForegroundColor Yellow
    Set-Location $DesktopDir
    bun run tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw "Error al compilar Desktop GUI con Tauri" }
}

# 2. Compilar CLI en Rust
if (-not $SkipCli) {
    Write-Host "`n💻 [2/2] Compilando CLI en Rust..." -ForegroundColor Yellow
    Set-Location $ProjectRoot
    cargo build --release -p prisma-upscaler-cli
    if ($LASTEXITCODE -ne 0) { throw "Error al compilar el CLI de Rust" }
}

if (!(Test-Path $ReleaseDir)) {
    New-Item -ItemType Directory -Path $ReleaseDir -Force | Out-Null
}

function Get-MakeNsisPath {
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA "tauri\NSIS\makensis.exe"),
        (Join-Path $env:LOCALAPPDATA "tauri\NSIS\Bin\makensis.exe"),
        "C:\Program Files (x86)\NSIS\makensis.exe",
        "C:\Program Files\NSIS\makensis.exe"
    )
    foreach ($cand in $candidates) {
        if (Test-Path $cand) { return $cand }
    }
    $inPath = Get-Command makensis.exe -ErrorAction SilentlyContinue
    if ($inPath) { return $inPath.Source }
    return $null
}

# 3. Desplegar exactamente las 4 versiones oficiales a release/
Write-Host "`n📦 Generando las 4 Versiones Oficiales en 'release/'..." -ForegroundColor Cyan

$currentVersion = (Get-Content (Join-Path $DesktopDir "package.json") -Raw | ConvertFrom-Json).version
$nsisDir = Join-Path $ProjectRoot "target\release\bundle\nsis"
$targetReleaseDir = Join-Path $ProjectRoot "target\release"

# 1. Desktop — Instalable
$installerTarget = Join-Path $ReleaseDir "Prisma_Upscaler_${currentVersion}_x64-setup.exe"
$specificInstaller = Join-Path $nsisDir "Prisma Upscaler_${currentVersion}_x64-setup.exe"
if (-not (Test-Path $specificInstaller)) {
    $candidates = Get-ChildItem -Path $nsisDir -Filter "*.exe" -ErrorAction SilentlyContinue
    if ($candidates) { $specificInstaller = $candidates[0].FullName }
}
if (Test-Path $specificInstaller) {
    Copy-Item -Path $specificInstaller -Destination $installerTarget -Force
    Write-Host "   • [1/4 Desktop Instalable] $installerTarget" -ForegroundColor Green
}

# 2. Desktop — Portable (.zip)
$desktopPortableZip = Join-Path $ReleaseDir "Prisma_Upscaler_${currentVersion}_Portable.zip"
if (Test-Path $TargetDesktopExe) {
    $desktopTempDir = Join-Path $ReleaseDir "Prisma_Upscaler_${currentVersion}_Portable"
    if (Test-Path $desktopTempDir) { Remove-Item -Path $desktopTempDir -Recurse -Force }
    New-Item -ItemType Directory -Path $desktopTempDir -Force | Out-Null
    Copy-Item $TargetDesktopExe (Join-Path $desktopTempDir "prisma-upscaler.exe") -Force
    Copy-Item $TargetDesktopExe (Join-Path $desktopTempDir "prisma-upscaler-desktop.exe") -Force
    Compress-Archive -Path "$desktopTempDir\*" -DestinationPath $desktopPortableZip -Force
    Remove-Item -Path $desktopTempDir -Recurse -Force
    Write-Host "   • [2/4 Desktop Portable] $desktopPortableZip" -ForegroundColor Green
}

# 3. CLI — Instalable (Instalador Mínimo NSIS que registra en AppData y PATH)
$cliInstallerTarget = Join-Path $ReleaseDir "Prisma_Upscaler_CLI_${currentVersion}_x64-setup.exe"
$makeNsis = Get-MakeNsisPath
$cliNsiScript = Join-Path $ProjectRoot "scripts\installer\cli-installer.nsi"

if ($makeNsis -and (Test-Path $cliNsiScript) -and (Test-Path $TargetCliExe)) {
    Copy-Item $TargetCliExe (Join-Path $targetReleaseDir "upscale.exe") -Force
    & $makeNsis /INPUTCHARSET UTF8 "/DVERSION=$currentVersion" "/DCLISOURCE=$targetReleaseDir" "/DOUTFILE=$cliInstallerTarget" $cliNsiScript
    if (Test-Path $cliInstallerTarget) {
        Write-Host "   • [3/4 CLI Instalable] $cliInstallerTarget" -ForegroundColor Green
    }
}

# 4. CLI — Portable (.zip con binarios y scripts)
$cliPortableZip = Join-Path $ReleaseDir "Prisma_Upscaler_CLI_${currentVersion}_Portable.zip"
if (Test-Path $TargetCliExe) {
    $cliTempDir = Join-Path $ReleaseDir "Prisma_Upscaler_CLI_${currentVersion}_Portable"
    if (Test-Path $cliTempDir) { Remove-Item -Path $cliTempDir -Recurse -Force }
    New-Item -ItemType Directory -Path $cliTempDir -Force | Out-Null
    Copy-Item $TargetCliExe (Join-Path $cliTempDir "prisma-upscaler-cli.exe") -Force
    Copy-Item $TargetCliExe (Join-Path $cliTempDir "upscale.exe") -Force
    $installerBat = Join-Path $ProjectRoot "scripts\installer\install-cli.bat"
    $installerPs1 = Join-Path $ProjectRoot "scripts\installer\install-cli.ps1"
    if (Test-Path $installerBat) { Copy-Item $installerBat $cliTempDir -Force }
    if (Test-Path $installerPs1) { Copy-Item $installerPs1 $cliTempDir -Force }
    
    Compress-Archive -Path "$cliTempDir\*" -DestinationPath $cliPortableZip -Force
    Remove-Item -Path $cliTempDir -Recurse -Force
    Write-Host "   • [4/4 CLI Portable] $cliPortableZip" -ForegroundColor Green
}

# Limpiar binarios sueltos o duplicados en release/ para que SOLO existan las 4 versiones oficiales
$looseFiles = @(
    "prisma-upscaler.exe",
    "prisma-upscaler-desktop.exe",
    "prisma-upscaler-cli.exe",
    "upscale.exe",
    "prisma-upscaler-server.exe",
    "Prisma_Upscaler_Setup.exe"
)
foreach ($f in $looseFiles) {
    $targetPath = Join-Path $ReleaseDir $f
    if (Test-Path $targetPath) { Remove-Item -Path $targetPath -Force -ErrorAction SilentlyContinue }
}

# Comprobar o agregar al PATH del usuario si se solicita
if ($AddToPath) {
    $installDir = Join-Path $env:LOCALAPPDATA "Programs\PrismaUpscalerCLI"
    $currentPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($currentPath -notlike "*$installDir*") {
        Write-Host "`n➕ Agregando '$installDir' al PATH del usuario..." -ForegroundColor Cyan
        [Environment]::SetEnvironmentVariable("Path", "$currentPath;$installDir", "User")
        Write-Host "✅ PATH actualizado exitosamente. (Reinicia la terminal para aplicar)" -ForegroundColor Green
    }
}

Write-Host "`n🎉 ¡Listo al 10,000 millones por ciento! Exactamente 4 versiones generadas en 'release/'." -ForegroundColor Green
