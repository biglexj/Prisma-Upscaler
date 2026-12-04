# Prepara la distribución local. La publicación se ejecuta con mise publish.
[CmdletBinding()]
param(
    [string]$Version,
    [switch]$LocalOnly,
    [switch]$SkipBuild,
    [string]$InstallerUrl
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..')).Path
. (Join-Path $PSScriptRoot 'ReleaseTools.ps1')

$workspaceVersion = Get-WorkspaceVersion $root
if (-not $Version) { $Version = $workspaceVersion }
Assert-SemanticVersion $Version
if ($Version -ne $workspaceVersion) { throw "La versión debe coincidir con Cargo.toml ($workspaceVersion)." }
if ($InstallerUrl) {
    $uri = $null
    if (-not [Uri]::TryCreate($InstallerUrl, [UriKind]::Absolute, [ref]$uri) -or
        $uri.Scheme -ne 'https' -or $uri.UserInfo -or -not $uri.Host) {
        throw 'InstallerUrl debe ser una URL HTTPS pública sin credenciales.'
    }
}

Push-Location $root
try {
    if (-not $SkipBuild) {
        Invoke-Checked -Executable 'mise' -ArgumentList @('build', '--locked')
    }

    $target = Get-ReleaseTarget $root
    $desktop = Join-Path $target 'prisma-upscaler-desktop.exe'
    $cli = Join-Path $target 'prisma-upscaler-cli.exe'
    foreach ($exe in @($desktop, $cli)) {
        if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Falta el binario: $exe" }
    }

    & (Join-Path $root 'packaging\windows\build-installer.ps1') -Version $Version -SkipBuild
    $release = Join-Path $root 'release'
    $prefix = 'Prisma_Upscaler'
    $installerName = "${prefix}_${Version}-setup.exe"
    $files = @($installerName, "${prefix}_CLI_${Version}-setup.exe")
    foreach ($name in $files) {
        if (-not (Test-Path -LiteralPath (Join-Path $release $name) -PathType Leaf)) {
            throw "Falta un artefacto de distribución: $name"
        }
    }
    foreach ($oldZip in @("${prefix}_${Version}_Portable.zip", "${prefix}_CLI_${Version}_Portable.zip")) {
        $zipPath = Join-Path $release $oldZip
        if (Test-Path -LiteralPath $zipPath -PathType Leaf) { Remove-Item -LiteralPath $zipPath -Force }
    }
    New-Sha256ChecksumFile -Directory $release -Files $files | Out-Null

    if ($InstallerUrl) {
        $installer = Get-Item -LiteralPath (Join-Path $release $installerName)
        $manifest = [ordered]@{
            producto = 'prisma-upscaler'
            destino = 'gpui-windows-x64'
            version = $Version
            instalador = [ordered]@{
                url = $InstallerUrl
                bytes = $installer.Length
                sha256 = Get-ReleaseSha256 $installer.FullName
            }
        } | ConvertTo-Json -Depth 3
        [IO.File]::WriteAllText((Join-Path $release 'windows-x64.json'), $manifest + [Environment]::NewLine)
    }
    Write-Host "Prisma Upscaler $Version preparado en $release" -ForegroundColor Green
}
finally {
    Pop-Location
}
