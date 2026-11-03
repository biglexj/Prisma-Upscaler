# ==============================================================================
# build-release.ps1 — Prisma Upscaler
# Ecosistema Biglex - Documentación Core
# ==============================================================================

param(
    [string]$Version,
    [string]$ReleaseNotes,
    [switch]$LocalOnly,
    [switch]$SkipBuild,
    [switch]$SkipAuroraUpload
)

$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$desktopDir = Join-Path $root "desktop"
$releaseDir = Join-Path $root "release"
$packageFile = Join-Path $desktopDir "package.json"

. (Join-Path $PSScriptRoot "ReleaseTools.ps1")

# 1. Determinar versión
if (-not $Version) {
    $packageJson = Get-Content $packageFile -Raw -Encoding UTF8 | ConvertFrom-Json
    $Version = $packageJson.version
    if (-not $Version) {
        throw "No se pudo determinar la versión en package.json de desktop"
    }
}
Assert-SemanticVersion $Version

Write-Host ""
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Magenta
Write-Host "  🚀 Prisma Upscaler — Release v$Version              " -ForegroundColor Magenta
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Magenta
Write-Host ""

# 2. Compilar Aplicación (Tauri v2 + CLI en Rust)
if (-not $SkipBuild) {
    Write-Host "[1/4] Compilando Prisma Upscaler Desktop (Tauri v2, sin bundle)..." -ForegroundColor Yellow
    Set-Location $desktopDir
    # Sin bundle: el instalador oficial de Windows lo genera Inno Setup
    # (packaging\windows\build-installer.ps1). Tauri ya no empaqueta en Windows.
    bun run tauri build --no-bundle
    if ($LASTEXITCODE -ne 0) { throw "La compilación de Tauri falló con código $LASTEXITCODE" }

    Write-Host "[2/4] Compilando Prisma Upscaler CLI (Rust)..." -ForegroundColor Yellow
    Set-Location $root
    cargo build --release -p prisma-upscaler-cli
    if ($LASTEXITCODE -ne 0) { throw "La compilación del CLI falló con código $LASTEXITCODE" }
} else {
    Write-Host "[1/4] Compilación omitida (-SkipBuild)..." -ForegroundColor DarkGray
}

# 3. Generar exactamente las 4 Versiones Oficiales de Distribución
Write-Host "`n📦 Generando las 4 Versiones Oficiales de Prisma Upscaler..." -ForegroundColor Cyan

$desktopExeSource = Join-Path $root "target\release\prisma-upscaler-desktop.exe"
$cliExeSource = Join-Path $root "target\release\prisma-upscaler-cli.exe"
$targetReleaseDir = Join-Path $root "target\release"

# 1. Desktop — Instalable (Inno Setup, plantilla Biglex Modern 2.0)
$installerTarget = Join-Path $releaseDir "Prisma_Upscaler_${Version}-setup.exe"
$cliInstallerTarget = Join-Path $releaseDir "Prisma_Upscaler_CLI_${Version}-setup.exe"
$innoBuildScript = Join-Path $root "packaging\windows\build-installer.ps1"
if (Test-Path $innoBuildScript) {
    Write-Host "   • [1/4 Desktop Instalable] compilando con Inno Setup..." -ForegroundColor Green
    & $innoBuildScript -Version $Version -SkipBuild
    # Un script de PowerShell no fija $LASTEXITCODE: se comprueba la salida.
    if (-not (Test-Path $installerTarget)) {
        throw "Inno Setup no generó el instalador de escritorio: $installerTarget"
    }
}
elseif (Test-Path $installerTarget) {
    Write-Host "   • [1/4 Desktop Instalable] $installerTarget (sin recompilar)" -ForegroundColor Green
}

# 2. Desktop — Portable (.zip)
$desktopPortableZip = Join-Path $releaseDir "Prisma_Upscaler_${Version}_Portable.zip"
if (Test-Path $desktopExeSource) {
    $desktopTempDir = Join-Path $releaseDir "Prisma_Upscaler_${Version}_Portable"
    if (Test-Path $desktopTempDir) { Remove-Item -Path $desktopTempDir -Recurse -Force }
    New-Item -ItemType Directory -Path $desktopTempDir -Force | Out-Null
    Copy-Item $desktopExeSource (Join-Path $desktopTempDir "prisma-upscaler.exe") -Force
    Copy-Item $desktopExeSource (Join-Path $desktopTempDir "prisma-upscaler-desktop.exe") -Force
    Compress-Archive -Path "$desktopTempDir\*" -DestinationPath $desktopPortableZip -Force
    Remove-Item -Path $desktopTempDir -Recurse -Force
    Write-Host "   • [2/4 Desktop Portable] $desktopPortableZip" -ForegroundColor Green
}

# 3. CLI — Instalable (generado por Inno Setup en el paso 1; antes era NSIS)
if (Test-Path $cliInstallerTarget) {
    Write-Host "   • [3/4 CLI Instalable] $cliInstallerTarget" -ForegroundColor Green
}

# 4. CLI — Portable (.zip con binarios y scripts de conveniencia)
$cliPortableZip = Join-Path $releaseDir "Prisma_Upscaler_CLI_${Version}_Portable.zip"
if (Test-Path $cliExeSource) {
    $cliTempDir = Join-Path $releaseDir "Prisma_Upscaler_CLI_${Version}_Portable"
    if (Test-Path $cliTempDir) { Remove-Item -Path $cliTempDir -Recurse -Force }
    New-Item -ItemType Directory -Path $cliTempDir -Force | Out-Null
    Copy-Item $cliExeSource (Join-Path $cliTempDir "prisma-upscaler-cli.exe") -Force
    Copy-Item $cliExeSource (Join-Path $cliTempDir "upscale.exe") -Force
    $installerBat = Join-Path $root "scripts\installer\install-cli.bat"
    $installerPs1 = Join-Path $root "scripts\installer\install-cli.ps1"
    if (Test-Path $installerBat) { Copy-Item $installerBat $cliTempDir -Force }
    if (Test-Path $installerPs1) { Copy-Item $installerPs1 $cliTempDir -Force }
    
    Compress-Archive -Path "$cliTempDir\*" -DestinationPath $cliPortableZip -Force
    Remove-Item -Path $cliTempDir -Recurse -Force
    Write-Host "   • [4/4 CLI Portable] $cliPortableZip" -ForegroundColor Green
}

# Limpiar binarios y ejecutables sueltos o duplicados en release/
$looseFiles = @(
    "prisma-upscaler.exe",
    "prisma-upscaler-desktop.exe",
    "prisma-upscaler-cli.exe",
    "upscale.exe",
    "prisma-upscaler-server.exe",
    "Prisma_Upscaler_Setup.exe"
)
foreach ($f in $looseFiles) {
    $targetPath = Join-Path $releaseDir $f
    if (Test-Path $targetPath) { Remove-Item -Path $targetPath -Force -ErrorAction SilentlyContinue }
}

# Generar SHA256SUMS.txt en release/
$releaseFiles = @()
if (Test-Path $installerTarget) { $releaseFiles += (Split-Path $installerTarget -Leaf) }
if (Test-Path $desktopPortableZip) { $releaseFiles += (Split-Path $desktopPortableZip -Leaf) }
if (Test-Path $cliInstallerTarget) { $releaseFiles += (Split-Path $cliInstallerTarget -Leaf) }
if (Test-Path $cliPortableZip) { $releaseFiles += (Split-Path $cliPortableZip -Leaf) }

if ($releaseFiles.Count -gt 0) {
    New-Sha256ChecksumFile -Directory $releaseDir -Files $releaseFiles | Out-Null
}

Write-Host "`n✅ Exactamente las 4 versiones oficiales empaquetadas en: $releaseDir" -ForegroundColor Green

if ($LocalOnly) {
    Write-Host "`n🎉 Build local completado con éxito (-LocalOnly)." -ForegroundColor Green
    exit 0
}

# 3. Git commit & tag (Inmutabilidad SemVer: Sin -f)
Write-Host "[3/4] Registrando versión en Git..." -ForegroundColor Yellow
Set-Location $root
$currentBranch = (& git branch --show-current).Trim()
if (-not $currentBranch) { $currentBranch = "preview" }

# Inmutabilidad SemVer: una versión publicada es inmutable. Antes de commit y
# tag se comprueba que ni el tag ni la GitHub Release existen ya, en local o
# en remoto. Sin esta comprobacion, un tag anterior_haria fallar el push
# DESPUES del commit, y una release anterior haria que gh release create
# publicara sobre un tag ya publicado.
$oldPreference = $ErrorActionPreference
$ErrorActionPreference = "SilentlyContinue"
& git rev-parse --quiet --verify "refs/tags/v$Version" *> $null
$tagExists = ($LASTEXITCODE -eq 0)
$ghReleaseExists = $false
if (Get-Command gh -ErrorAction SilentlyContinue) {
    & gh release view "v$Version" *> $null
    $ghReleaseExists = ($LASTEXITCODE -eq 0)
}
$ErrorActionPreference = $oldPreference

if ($tagExists -or $ghReleaseExists) {
    $already = @()
    if ($tagExists) { $already += "el tag 'v$Version'" }
    if ($ghReleaseExists) { $already += "la GitHub Release 'v$Version'" }
    throw ("Ya existe $($already -join ' y '). Las versiones publicadas son inmutables: " +
           "incrementa el parche en los manifiestos y vuelve a ejecutar el build.")
}

git add .
$hasStagedChanges = (& git status --porcelain)
if ($hasStagedChanges) {
    git commit -m "release: v$Version - Lanzamiento oficial Prisma Upscaler"
}
git tag -a "v$Version" -m "Release v$Version"

$hasRemote = (& git remote)
if ($hasRemote) {
    git push origin "$currentBranch" --tags
    if ($currentBranch -ne "main") {
        git push origin "${currentBranch}:main"
    }
}

# 4. GitHub Release
Write-Host "[4/4] Publicando en GitHub Releases v$Version..." -ForegroundColor Yellow
$releaseNotesFile = Join-Path $root "RELEASE_MESSAGE.md"

$assetsToUpload = @()
if (Test-Path $installerTarget) { $assetsToUpload += $installerTarget }
if (Test-Path $desktopPortableZip) { $assetsToUpload += $desktopPortableZip }
if (Test-Path $cliInstallerTarget) { $assetsToUpload += $cliInstallerTarget }
if (Test-Path $cliPortableZip) { $assetsToUpload += $cliPortableZip }
$shaFile = Join-Path $releaseDir "SHA256SUMS.txt"
if (Test-Path $shaFile) { $assetsToUpload += $shaFile }

if (Test-Path $releaseNotesFile) {
    gh release create "v$Version" @assetsToUpload --title "Prisma Upscaler v$Version" -F $releaseNotesFile
} else {
    gh release create "v$Version" @assetsToUpload --title "Prisma Upscaler v$Version" --notes "Lanzamiento oficial de Prisma Upscaler v$Version"
}

Write-Host ""
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Green
Write-Host "  ¡Release v$Version publicado en GitHub con éxito!   " -ForegroundColor Green
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Green
Write-Host "  https://github.com/biglexj/prisma-upscaler/releases/tag/v$Version" -ForegroundColor Cyan
