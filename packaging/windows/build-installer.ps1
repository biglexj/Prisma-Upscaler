# ==============================================================================
# build-installer.ps1 — Prisma Upscaler (instalador de Windows con Inno Setup)
# ------------------------------------------------------------------------------
# Empaquetado oficial de la interfaz GPUI y la CLI para Windows.
#
#   1. Regenera version.iss / version-cli.iss con la version real de la app.
#   2. Compila la aplicación GPUI de la workspace Cargo.
#   3. Compila el CLI (cargo build --release -p prisma-upscaler-cli).
#   4. Prepara el staging (carpeta "app\" y "cli\" con los binarios reales).
#   5. Invoca ISCC.exe (Inno Setup 6.7.3) y deja los dos .exe en release\.
#
# El staging es transitorio y vive en temp\ (ignorado por git). Los archivos
# fuente del empaquetado viven en packaging\windows\, que SI esta versionado:
# el script lo comprueba con git check-ignore -v en cada ejecucion.
#
# Antes de invocar ISCC.exe se sincroniza la plantilla visual compartida
# (Scripts\tools\inno\BiglexModernUI.iss) y se validan las invariantes de
# empaquetado (Scripts\tools\inno\Check-Packaging.ps1) para los dos .iss: si un
# [Run] vuelve a lanzar la app directamente desde el instalador (fallo
# 0xc00004bc), si el nombre de salida lleva el sufijo obsoleto _x64 o si la
# plantilla diverge de la compartida, la compilacion se aborta.
#
# Uso:
#   pwsh -File packaging\windows\build-installer.ps1
#   pwsh -File packaging\windows\build-installer.ps1 -Version 1.0.3
#   pwsh -File packaging\windows\build-installer.ps1 -SkipBuild
# ==============================================================================

[CmdletBinding()]
param(
    [string]$Version,
    [switch]$SkipBuild,
    [switch]$SkipCli,
    # Empaqueta aunque un binario sea mas viejo que sus fuentes. Solo para
    # depurar: publicar asi reintroduce el binario obsoleto.
    [switch]$ForceStale,
    # Ruta al compilador de Inno Setup. Si se deja vacia se localiza relativa
    # al repositorio y, en su defecto, en el PATH (ver Resolve-Iscc).
    [string]$Compiler = ''
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$pkgDir = $PSScriptRoot
$releaseDir = Join-Path $root 'release'
$stageRoot = Join-Path $root ('temp\inno-stage-' + [guid]::NewGuid().ToString('N'))
$stageApp = Join-Path $stageRoot 'app'
$stageCli = Join-Path $stageRoot 'cli'
. (Join-Path $root 'scripts\release\ReleaseTools.ps1')
$targetRelease = Get-ReleaseTarget $root
$canonicalIcon = Join-Path $root 'assets\branding\icons\icon.ico'

function Write-Step([string]$Text) {
    Write-Host ''
    Write-Host "==> $Text" -ForegroundColor Cyan
}

# --- Puerta de calidad de empaquetado (validador compartido) -----------------
# La plantilla visual y el arranque post-instalacion son fuente unica del
# workspace. Un [Run] editado a mano que lance la app directamente desde el
# instalador hace que el proceso herede el contexto del instalador y muera con
# 0xc00004bc (STATUS_REDIRECTION_TRUST_FAILURE), asi que el validador compartido
# aborta la compilacion antes de invocar ISCC.exe.
function Resolve-SharedInno {
    $dir = $PSScriptRoot
    for ($i = 0; $i -lt 8; $i++) {
        $candidate = Join-Path $dir 'Scripts\tools\inno'
        if (Test-Path -LiteralPath $candidate) { return $candidate }
        $parent = Split-Path -Parent $dir
        if (-not $parent -or $parent -eq $dir) { break }
        $dir = $parent
    }
    return $null
}

function Sync-SharedTemplate {
    param([string]$SharedDir, [string]$PackagingDir)
    if (-not $SharedDir) { return }
    $src = Join-Path $SharedDir 'BiglexModernUI.iss'
    $dst = Join-Path $PackagingDir 'BiglexModernUI.iss'
    if ((Test-Path -LiteralPath $src) -and (Test-Path -LiteralPath $PackagingDir)) {
        Copy-Item -LiteralPath $src -Destination $dst -Force
        Write-Host '    Plantilla visual sincronizada con la copia compartida del workspace.' -ForegroundColor DarkGray
    }
}

function Assert-PackagingInvariants {
    param([string]$SharedDir, [string[]]$SetupFiles)
    if (-not $SharedDir) {
        Write-Host '    AVISO: no se encontro la carpeta compartida Scripts\tools\inno.' -ForegroundColor Yellow
        Write-Host '           Se omite la validacion de invariantes de empaquetado.' -ForegroundColor Yellow
        return
    }
    $checker = Join-Path $SharedDir 'Check-Packaging.ps1'
    if (-not (Test-Path -LiteralPath $checker)) {
        Write-Host "    AVISO: no se encontro $checker. Se omite la validacion." -ForegroundColor Yellow
        return
    }
    # Get-Command puede devolver varias rutas (alias de Store y MSIX): se toma
    # la primera que exista de verdad.
    $shellExe = $null
    foreach ($name in @('pwsh', 'powershell')) {
        foreach ($candidate in @(Get-Command $name -CommandType Application -ErrorAction SilentlyContinue)) {
            if ($candidate.Source -and (Test-Path -LiteralPath $candidate.Source)) {
                $shellExe = $candidate.Source
                break
            }
        }
        if ($shellExe) { break }
    }
    if (-not $shellExe) {
        Write-Host '    AVISO: no se encontro pwsh ni powershell: se omite la validacion.' -ForegroundColor Yellow
        return
    }
    foreach ($setup in $SetupFiles) {
        & $shellExe -NoProfile -ExecutionPolicy Bypass -File $checker -SetupIss $setup
        if ($LASTEXITCODE -ne 0) {
            Write-Host "    ERROR: las invariantes de empaquetado fallan para $setup." -ForegroundColor Red
            Write-Host '           No se compila el instalador. Corrige lo anterior.' -ForegroundColor Red
            throw "Falló la validación de empaquetado para $setup."
        }
    }
}

# --- Candado anti-binario-obsoleto ------------------------------------------
# Comparar los binarios contra las fuentes de la workspace.
function Get-NewestWriteTime {
    param([string[]]$Paths)
    $best = $null
    $bestPath = $null
    foreach ($path in $Paths) {
        if (-not (Test-Path -LiteralPath $path)) { continue }
        $item = if (Test-Path -LiteralPath $path -PathType Container) {
            Get-ChildItem -LiteralPath $path -Recurse -File -Force -ErrorAction SilentlyContinue |
                Sort-Object LastWriteTime -Descending | Select-Object -First 1
        }
        else {
            Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue
        }
        if ($item -and (-not $best -or $item.LastWriteTime -gt $best)) {
            $best = $item.LastWriteTime
            $bestPath = $item.FullName
        }
    }
    return [pscustomobject]@{ Time = $best; Path = $bestPath }
}

function Assert-BinaryFresh {
    param([string]$Exe, [string[]]$Watch, [string]$Label, [switch]$Force)
    if (-not (Test-Path -LiteralPath $Exe)) {
        throw "No se encontro el binario de $Label en '$Exe'."
    }
    $exeItem = Get-Item -LiteralPath $Exe
    $newest = Get-NewestWriteTime -Paths $Watch
    if (-not $newest.Time) { return }
    if ($exeItem.LastWriteTime -ge $newest.Time) {
        Write-Host "    $Label al dia: $($exeItem.LastWriteTime.ToString('dd/MM HH:mm:ss'))" -ForegroundColor DarkGray
        return
    }
    $rel = if ($newest.Path) { $newest.Path.Substring($root.Length).TrimStart('\') } else { '(desconocido)' }
    if ($Force) {
        Write-Host "    AVISO: binario OBSOLETO en $Label por -ForceStale." -ForegroundColor Yellow
        Write-Host "           $($exeItem.LastWriteTime.ToString('dd/MM HH:mm:ss')) < fuente $($newest.Time.ToString('dd/MM HH:mm:ss')) $rel" -ForegroundColor Yellow
        return
    }
    throw ("El binario de $Label es MAS VIEJO que el codigo fuente:`n" +
           "  binario : $($exeItem.LastWriteTime.ToString('dd/MM HH:mm:ss'))  $Exe`n" +
           "  fuente  : $($newest.Time.ToString('dd/MM HH:mm:ss'))  $rel`n" +
           "Vuelve a compilar, o usa -ForceStale para depurar.")
}

# Localiza ISCC.exe sin rutas absolutas: primero la copia del workspace,
# subiendo desde este script; despues el PATH del sistema.
function Resolve-Iscc {
    $dir = $PSScriptRoot
    for ($i = 0; $i -lt 8; $i++) {
        $candidate = Join-Path $dir 'Scripts\tools\InnoSetup\ISCC.exe'
        if (Test-Path -LiteralPath $candidate) { return $candidate }
        $parent = Split-Path -Parent $dir
        if (-not $parent -or $parent -eq $dir) { break }
        $dir = $parent
    }
    $onPath = Get-Command 'ISCC.exe' -ErrorAction SilentlyContinue
    if ($onPath) { return $onPath.Source }
    return $null
}

# --- 0. Localizar el compilador de Inno Setup --------------------------------
if (-not $Compiler) { $Compiler = Resolve-Iscc }
if (-not $Compiler) {
    throw "No se localizo ISCC.exe en Scripts\tools\InnoSetup ni en el PATH. Indica la ruta con -Compiler."
}

# --- 1. Version real ---------------------------------------------------------
$versionWorkspace = Get-WorkspaceVersion $root
if (-not $Version) { $Version = $versionWorkspace }
if ($Version -ne $versionWorkspace) { throw "La versión debe coincidir con Cargo.toml ($versionWorkspace)." }
if ($Version -notmatch '^\d+\.\d+\.\d+') {
    throw "Version no valida: '$Version' (se espera SemVer MAJOR.MINOR.PATCH)."
}
Write-Step "Prisma Upscaler v$Version"

# --- 2. Regenerar version.iss y version-cli.iss ------------------------------
$versionHeader = @(
    '; ---------------------------------------------------------------------------'
    "; version.iss - generada por packaging\windows\build-installer.ps1"
    '; El script de build reescribe este archivo en cada release:'
    ";   #define MyAppVersion `"$Version`""
    '; ---------------------------------------------------------------------------'
    "#define MyAppVersion `"$Version`""
)
# UTF-8 con BOM: Inno Setup necesita BOM para leer acentos en un .iss.
$utf8Bom = New-Object System.Text.UTF8Encoding($true)
if (-not (Test-Path -LiteralPath $canonicalIcon)) {
    throw "No se encontró el icono oficial en '$canonicalIcon'."
}

if (-not $SkipBuild) {
    Write-Step 'Compilando Prisma Upscaler (GPUI)'
    Push-Location $root
    try {
        if ($SkipCli) { & mise build:desktop --release --locked }
        else { & mise build --locked }
        if ($LASTEXITCODE -ne 0) { throw 'Falló la compilación de la workspace.' }
    } finally { Pop-Location }
}
# --- 5. Staging --------------------------------------------------------------
Write-Step 'Preparando el staging para Inno Setup'
$desktopExe = Join-Path $targetRelease 'prisma-upscaler-desktop.exe'
$cliExe = Join-Path $targetRelease 'prisma-upscaler-cli.exe'

# Candado: cada binario se contrasta contra las fuentes que lo compilan.
Assert-BinaryFresh -Exe $desktopExe -Label 'escritorio' -Force:$ForceStale -Watch @(
    (Join-Path $root 'src'),
    (Join-Path $root 'processing'),
    (Join-Path $root 'Cargo.toml'),
    (Join-Path $root 'Cargo.lock'),
    (Join-Path $root 'build.rs'),
    (Join-Path $root 'app.rc'),
    $canonicalIcon
)
if (-not $SkipCli -and (Test-Path -LiteralPath $cliExe)) {
    Assert-BinaryFresh -Exe $cliExe -Label 'CLI' -Force:$ForceStale -Watch @(
        (Join-Path $root 'cli\src'),
        (Join-Path $root 'cli\Cargo.toml'),
        (Join-Path $root 'cli\build.rs'),
        (Join-Path $root 'processing\src'),
        (Join-Path $root 'Cargo.toml')
    )
}

New-Item -ItemType Directory -Path $stageRoot -Force | Out-Null
New-Item -ItemType Directory -Path $stageApp -Force | Out-Null
New-Item -ItemType Directory -Path $stageCli -Force | Out-Null

$sharedInno = Resolve-SharedInno
foreach ($name in @('setup.iss', 'setup-cli.iss', 'BiglexModernUI.iss', 'identity.iss', 'identity-cli.iss', 'no-autoarranque-setup-cli.txt')) {
    Copy-Item -LiteralPath (Join-Path $pkgDir $name) -Destination (Join-Path $stageRoot $name)
}
Sync-SharedTemplate -SharedDir $sharedInno -PackagingDir $stageRoot
foreach ($name in @('version.iss', 'version-cli.iss')) {
    [IO.File]::WriteAllLines((Join-Path $stageRoot $name), [string[]]$versionHeader, $utf8Bom)
}
Copy-Item -LiteralPath $canonicalIcon -Destination (Join-Path $stageRoot 'icon.ico')
# Payload de escritorio: el unico artefacto que instala Inno.
$stagedDesktopExe = Join-Path $stageApp 'prisma-upscaler-desktop.exe'
if (Test-Path -LiteralPath $stagedDesktopExe) { Remove-Item -LiteralPath $stagedDesktopExe -Force }
Copy-Item -LiteralPath $desktopExe -Destination $stagedDesktopExe -Force
Copy-Item -LiteralPath (Join-Path $root 'LICENSE'), (Join-Path $root 'THIRD_PARTY_NOTICES.md') -Destination $stageApp

# Payload del CLI: el binario y su alias "upscale.exe", igual que el NSIS.
if (-not $SkipCli -and (Test-Path -LiteralPath $cliExe)) {
    foreach ($target in @('prisma-upscaler-cli.exe', 'upscale.exe')) {
        $staged = Join-Path $stageCli $target
        if (Test-Path -LiteralPath $staged) { Remove-Item -LiteralPath $staged -Force }
        Copy-Item -LiteralPath $cliExe -Destination $staged -Force
    }
}
else {
    Write-Host "    No se encontro el CLI en '$cliExe'; se omite el instalador del CLI." -ForegroundColor Yellow
}

# --- 6. Compilar los instaladores con ISCC -----------------------------------
New-Item -ItemType Directory -Path $releaseDir -Force | Out-Null

function Invoke-Iscc([string]$ScriptName, [string]$OutputName) {
    $script = Join-Path $stageRoot $ScriptName
    $args = @(
        $script,
        "/O$releaseDir",
        "/F$OutputName",
        '/Q'
    )
    Write-Host "    ISCC.exe $($args -join ' ')" -ForegroundColor DarkGray
    & $Compiler @args
    if ($LASTEXITCODE -ne 0) { throw "ISCC fallo con codigo $LASTEXITCODE al compilar $ScriptName" }
    $produced = Join-Path $releaseDir "$OutputName.exe"
    if (-not (Test-Path -LiteralPath $produced)) { throw "ISCC no genero '$produced'." }
    return $produced
}

Write-Step 'Compilando instaladores con Inno Setup'
# Puerta de calidad: invariantes validadas (los dos .iss) antes de ISCC.exe.
Assert-PackagingInvariants -SharedDir $sharedInno -SetupFiles @(
    (Join-Path $stageRoot 'setup.iss'),
    (Join-Path $stageRoot 'setup-cli.iss')
)
$desktopInstaller = Invoke-Iscc 'setup.iss' "Prisma_Upscaler_${Version}-setup"
Write-Host "    [Desktop] $desktopInstaller" -ForegroundColor Green

$cliInstaller = $null
if (-not $SkipCli -and (Test-Path -LiteralPath $cliExe)) {
    $cliInstaller = Invoke-Iscc 'setup-cli.iss' "Prisma_Upscaler_CLI_${Version}-setup"
    Write-Host "    [CLI] $cliInstaller" -ForegroundColor Green
}

# --- 7. Comprobacion de versionado (git check-ignore -v) ---------------------
Write-Step 'Comprobando que el empaquetado queda versionado (git check-ignore -v)'
Push-Location $root
try {
    $mustBeTracked = @(
        'packaging\windows\setup.iss',
        'packaging\windows\setup-cli.iss',
        'packaging\windows\BiglexModernUI.iss',
        'packaging\windows\identity.iss',
        'packaging\windows\identity-cli.iss',
        'packaging\windows\version.iss',
        'packaging\windows\version-cli.iss',
        'packaging\windows\icon.ico',
        'packaging\windows\build-installer.ps1',
        'packaging\windows\MIGRATION.md',
        'packaging\windows\capturas\01-entrada-oscuro.png',
        'scripts\release\build-release.ps1',
        'Cargo.toml'
    )
    $ignored = @()
    foreach ($rel in $mustBeTracked) {
        $out = & git check-ignore -v -- $rel 2>&1
        if ($LASTEXITCODE -eq 0) {
            $ignored += "$rel <- $out"
        }
        else {
            Write-Host "    OK  $rel" -ForegroundColor DarkGray
        }
    }
    if ($ignored.Count -gt 0) {
        throw ("Estos archivos del empaquetado estan ignorados por git:`n" + ($ignored -join "`n"))
    }
}
finally {
    Pop-Location
}

# --- 8. Resumen --------------------------------------------------------------
Write-Step 'Resumen'
Get-ChildItem -LiteralPath $releaseDir -Filter "*_${Version}-setup.exe" | ForEach-Object {
    $hash = Get-ReleaseSha256 $_.FullName
    Write-Host ("    {0}  {1:N0} bytes  SHA256 {2}" -f $_.Name, $_.Length, $hash) -ForegroundColor Cyan
}
Write-Host ''
Write-Host 'Instaladores generados en release\ (carpeta ignorada por git: es salida de build).' -ForegroundColor Green
