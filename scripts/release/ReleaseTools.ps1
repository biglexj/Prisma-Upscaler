# ==============================================================================
# ReleaseTools.ps1 — Prisma Upscaler
# Ecosistema Biglex - Documentación Core
# ==============================================================================

Set-StrictMode -Version Latest

function Get-WorkspaceVersion([string]$Root) {
    $manifest = Get-Content -LiteralPath (Join-Path $Root 'Cargo.toml') -Raw
    $match = [regex]::Match($manifest, '(?m)^\[workspace\.package\]\s*\r?\nversion\s*=\s*"([^"]+)"')
    if (-not $match.Success) { throw 'Falta la versión de la workspace en Cargo.toml.' }
    return $match.Groups[1].Value
}

function Get-ReleaseTarget([string]$Root) {
    $target = $env:CARGO_TARGET_DIR
    if (-not $target) { $target = Join-Path $Root 'target' }
    elseif (-not [IO.Path]::IsPathRooted($target)) { $target = Join-Path $Root $target }
    return Join-Path $target 'release'
}

function Invoke-Checked {
    param(
        [Parameter(Mandatory)] [string]$Executable,
        [Parameter(Mandatory)] [AllowEmptyString()] [string[]]$ArgumentList
    )

    & $Executable @ArgumentList
    if ($LASTEXITCODE -ne 0) {
        throw "El comando '$Executable' terminó con código de error $LASTEXITCODE."
    }
}

function Get-WindowsSdkTool {
    param([Parameter(Mandatory)] [string]$Name)

    $sdkRoot = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (-not (Test-Path -LiteralPath $sdkRoot)) {
        throw "No se encontró el directorio base de Windows Kits en '$sdkRoot'."
    }

    $sdk = Get-ChildItem -LiteralPath $sdkRoot -Directory |
        Where-Object Name -Match '^10\.' |
        Sort-Object { [version]$_.Name } -Descending |
        Select-Object -First 1
    if (-not $sdk) {
        throw "No se encontró ningún SDK de Windows instalado en '$sdkRoot'."
    }

    $tool = Join-Path $sdk.FullName "x64\$Name"
    if (-not (Test-Path -LiteralPath $tool)) {
        throw "No se encontró la herramienta '$Name' en Windows SDK ('$tool')."
    }
    return $tool
}

function Assert-SemanticVersion {
    param([Parameter(Mandatory)] [string]$Version)

    if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)$') {
        throw "La versión '$Version' no cumple el formato semántico estricto mayor.menor.parche (ej. 1.2.3)."
    }
}

function Assert-PublishPreflight {
    param(
        [Parameter(Mandatory)] [string]$Root,
        [Parameter(Mandatory)] [string]$Repository,
        [Parameter(Mandatory)] [string]$Tag
    )

    Push-Location $Root
    try {
        $branch = (& git branch --show-current).Trim()
        if ($LASTEXITCODE -ne 0 -or $branch -ne "main") {
            throw "La publicación oficial exige estar en la rama 'main' (rama actual: '$branch')."
        }

        $origin = (& git remote get-url origin).Trim()
        if ($LASTEXITCODE -ne 0 -or $origin -notmatch "github\.com[/:]$([regex]::Escape($Repository))(\.git)?$") {
            throw "El remoto origin ('$origin') no corresponde al repositorio esperado '${Repository}'."
        }

        Invoke-Checked git @("fetch", "origin", "main", "--tags")
        if ((& git rev-parse HEAD).Trim() -ne (& git rev-parse origin/main).Trim()) {
            throw "La rama 'main' local no está sincronizada con 'origin/main'. Realiza git pull/push antes de publicar."
        }

        Invoke-Checked gh @("auth", "status")

        $oldPreference = $ErrorActionPreference
        $ErrorActionPreference = "SilentlyContinue"

        & git rev-parse --quiet --verify "refs/tags/$Tag" *> $null
        $tagExists = ($LASTEXITCODE -eq 0)

        & gh release view $Tag --repo $Repository *> $null
        $releaseExists = ($LASTEXITCODE -eq 0)

        $ErrorActionPreference = $oldPreference

        if ($tagExists) {
            throw "El tag '$Tag' ya existe local o remotamente. No se permite re-etiquetar versiones ya creadas."
        }
        if ($releaseExists) {
            throw "El GitHub Release '$Tag' ya existe en '${Repository}'. Incrementa la versión antes de publicar."
        }
    } finally {
        Pop-Location
    }
}

function Get-ReleaseSha256([string]$Path) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    $stream = $null
    try {
        $stream = [IO.File]::OpenRead($Path)
        return ([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace('-', '').ToLowerInvariant()
    } finally {
        if ($stream) { $stream.Dispose() }
        $algorithm.Dispose()
    }
}

function New-Sha256ChecksumFile {
    param(
        [Parameter(Mandatory)] [string]$Directory,
        [Parameter(Mandatory)] [string[]]$Files
    )

    $lines = foreach ($file in $Files) {
        $filePath = Join-Path $Directory $file
        if (Test-Path -LiteralPath $filePath) {
            $hash = Get-ReleaseSha256 $filePath
            "$hash  $file"
        }
    }

    $target = Join-Path $Directory "SHA256SUMS.txt"
    $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllLines($target, $lines, $utf8NoBom)
    return $target
}
