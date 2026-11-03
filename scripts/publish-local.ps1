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

# SHA-256 con la API de .NET: Get-FileHash no existe en el modulo
# Microsoft.PowerShell.Utility cuando powershell se invoca con -NoProfile,
# que es como lo llama el pipeline de release (mismo criterio que
# packaging\windows\build-installer.ps1).
function Get-Sha256Hex {
    param([Parameter(Mandatory)][string]$LiteralPath)
    $algo = [System.Security.Cryptography.SHA256]::Create()
    $stream = $null
    try {
        $stream = [System.IO.File]::OpenRead($LiteralPath)
        return ([BitConverter]::ToString($algo.ComputeHash($stream))).Replace('-', '').ToLowerInvariant()
    }
    finally {
        if ($stream) { $stream.Dispose() }
        $algo.Dispose()
    }
}

# Genera SHA256SUMS.txt con SHA-256 en minusculas, una linea por artefacto:
# "<hash>  <nombre>". Solo para los artefactos previstos para publicacion.
function New-Sha256ChecksumFile {
    param(
        [Parameter(Mandatory)][string]$Directory,
        [Parameter(Mandatory)][string[]]$Files
    )
    $lines = foreach ($file in $Files) {
        $filePath = Join-Path $Directory $file
        if (Test-Path -LiteralPath $filePath) {
            "{0}  {1}" -f (Get-Sha256Hex -LiteralPath $filePath), $file
        }
    }
    $target = Join-Path $Directory "SHA256SUMS.txt"
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllLines($target, $lines, $utf8NoBom)
    return $target
}

# 3. Desplegar exactamente las 4 versiones oficiales a release/
Write-Host "`n📦 Generando las 4 Versiones Oficiales en 'release/'..." -ForegroundColor Cyan

$currentVersion = (Get-Content (Join-Path $DesktopDir "package.json") -Raw | ConvertFrom-Json).version

# 1. Desktop — Instalable (Inno Setup, plantilla Biglex Modern 2.0)
# El empaquetado oficial es Inno Setup (packaging\windows\build-installer.ps1).
# Tauri ya no genera bundle de Windows (bundle.active = false en
# tauri.conf.json), de modo que target\release\bundle\nsis solo puede contener
# restos obsoletos: copiar uno de esos .exe con el nombre de la version actual
# publicaria un instalador viejo. Se delega en el script de Inno, que ademas
# deja el instalador del CLI (setup-cli.iss) con el mismo criterio.
$installerTarget = Join-Path $ReleaseDir "Prisma_Upscaler_${currentVersion}-setup.exe"
$cliInstallerTarget = Join-Path $ReleaseDir "Prisma_Upscaler_CLI_${currentVersion}-setup.exe"
$innoBuildScript = Join-Path $ProjectRoot "packaging\windows\build-installer.ps1"

if (Test-Path $innoBuildScript) {
    & $innoBuildScript -Version $currentVersion -SkipBuild -SkipCli
    if (-not (Test-Path $installerTarget)) {
        throw "Inno Setup no genero el instalador de escritorio: $installerTarget"
    }
    Write-Host "   • [1/4 Desktop Instalable] $installerTarget" -ForegroundColor Green
}
elseif (Test-Path $installerTarget) {
    Write-Host "   • [1/4 Desktop Instalable] $installerTarget (sin recompilar)" -ForegroundColor Green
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

# 3. CLI — Instalable (Inno Setup: registra la carpeta del CLI en el PATH del
# usuario y no requiere elevación). Lo genera el mismo script de Inno.
if (Test-Path $cliInstallerTarget) {
    Write-Host "   • [3/4 CLI Instalable] $cliInstallerTarget" -ForegroundColor Green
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

# Generar SHA256SUMS.txt DESPUES de terminar el empaquetado, y solo para los
# 4 artefactos previstos para publicacion (nunca para archivos intermedios).
$releaseFiles = @()
foreach ($artifact in @($installerTarget, $desktopPortableZip, $cliInstallerTarget, $cliPortableZip)) {
    if (Test-Path -LiteralPath $artifact) { $releaseFiles += (Split-Path $artifact -Leaf) }
}
if ($releaseFiles.Count -gt 0) {
    $shaFile = New-Sha256ChecksumFile -Directory $ReleaseDir -Files $releaseFiles
    Write-Host "   • [Checksums] $shaFile" -ForegroundColor Green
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
