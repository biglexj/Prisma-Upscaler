# ==============================================================================
# setup-local-engine.ps1 — Prisma Upscaler
# Instalador automático del motor local NCNN Vulkan para Windows
# Ecosistema Biglex - Documentación Core
# ==============================================================================

[CmdletBinding()]
param(
    [switch]$SkipDownload,
    [switch]$StartServer
)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$engineDir = Join-Path $root "engine"
$configFile = Join-Path $root "config.local.toml"

Write-Host ""
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  🚀 PRISMA UPSCALER - CONFIGURACIÓN MOTOR LOCAL    " -ForegroundColor Cyan
Write-Host "═════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""

# 1. Comprobar GPU compatible
Write-Host "[1/4] Comprobando entorno y soporte Vulkan..." -ForegroundColor Yellow
if (Get-Command nvidia-smi -ErrorAction SilentlyContinue) {
    $gpuInfo = & nvidia-smi --query-gpu=name --format=csv,noheader | Select-Object -First 1
    Write-Host "   ✓ GPU NVIDIA detectada: $gpuInfo" -ForegroundColor Green
} else {
    Write-Host "   ℹ️ nvidia-smi no detectado. Si dispones de GPU AMD o Intel, Vulkan también es soportado." -ForegroundColor Gray
}

# 2. Descargar motor de inferencia NCNN Vulkan oficial
$binaryPath = Join-Path $engineDir "realesrgan-ncnn-vulkan.exe"
$modelsPath = Join-Path $engineDir "models"

if (-not $SkipDownload) {
    if (-not (Test-Path $binaryPath) -or -not (Test-Path $modelsPath)) {
        Write-Host "[2/4] Descargando motor Real-ESRGAN NCNN Vulkan para Windows..." -ForegroundColor Yellow
        New-Item -ItemType Directory -Force -Path $engineDir | Out-Null
        
        $zipUrl = "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip"
        $zipFile = Join-Path $env:TEMP "realesrgan-windows.zip"
        
        Write-Host "   Descargando desde GitHub: $zipUrl" -ForegroundColor Gray
        Invoke-WebRequest -Uri $zipUrl -OutFile $zipFile -UseBasicParsing
        
        Write-Host "   Descomprimiendo en $engineDir..." -ForegroundColor Gray
        Expand-Archive -Path $zipFile -DestinationPath $engineDir -Force
        Remove-Item -Path $zipFile -Force -ErrorAction SilentlyContinue
        
        Write-Host "   ✓ Motor y modelos neuronales instalados exitosamente." -ForegroundColor Green
    } else {
        Write-Host "[2/4] Motor y modelos ya se encuentran en $engineDir" -ForegroundColor Green
    }
}

# 3. Generar archivo de configuración local
Write-Host "[3/4] Generando configuración config.local.toml..." -ForegroundColor Yellow
$escapedBin = ($binaryPath -replace '\\', '/').Replace("'", "''")
$escapedModels = ($modelsPath -replace '\\', '/').Replace("'", "''")

$configContent = @"
# Configuración para ejecución local de Prisma Upscaler en Windows
host = "127.0.0.1"
port = 8085
api_token = ""
upscayl_bin = "$escapedBin"
models_dir = "$escapedModels"
gpu_id = 0
max_concurrency = 1
process_timeout_secs = 180
"@

Set-Content -Path $configFile -Value $configContent -Encoding UTF8
Write-Host "   ✓ Configuración guardada en: $configFile" -ForegroundColor Green

# 4. Resumen e inicio opcional
Write-Host "[4/4] Resumen de configuración local:" -ForegroundColor Yellow
Write-Host "   • Motor NCNN: $binaryPath" -ForegroundColor Gray
Write-Host "   • Modelos:    $modelsPath" -ForegroundColor Gray
Write-Host "   • Servidor:   http://127.0.0.1:8085 (localhost)" -ForegroundColor Gray
Write-Host ""
Write-Host "🎉 ¡Instalación completada! Ahora puedes iniciar el servidor local con:" -ForegroundColor Green
Write-Host "   bun run dev:server" -ForegroundColor White
Write-Host "   o ejecutando: cargo run -p prisma-upscaler-server --release" -ForegroundColor White
Write-Host ""

if ($StartServer) {
    Write-Host "Iniciando servidor local..." -ForegroundColor Cyan
    $env:PRISMA_CONFIG_FILE = $configFile
    cargo run -p prisma-upscaler-server --release
}
