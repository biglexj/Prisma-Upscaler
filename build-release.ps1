# ==============================================================================
# build-release.ps1 (Raíz) — Prisma Upscaler
# Wrapper estándar según Docs/global/architecture/command-scripts-standard.md
# ==============================================================================

[CmdletBinding(PositionalBinding = $true)]
param(
    [Parameter(Position = 0)]
    [string]$TargetOrVersion,
    [string]$Version,
    [string]$ReleaseNotes,
    [switch]$LocalOnly,
    [switch]$SkipBuild,
    [switch]$SkipAuroraUpload
)

$ErrorActionPreference = "Stop"
$scriptPath = Join-Path $PSScriptRoot "scripts\release\build-release.ps1"

$passArgs = @{}
if ($TargetOrVersion) {
    if ($TargetOrVersion -eq "local" -or $TargetOrVersion -eq "-LocalOnly") {
        $LocalOnly = $true
    } elseif ($TargetOrVersion -match '^\d+\.\d+\.\d+') {
        $Version = $TargetOrVersion
    }
}

if ($Version) { $passArgs["Version"] = $Version }
if ($ReleaseNotes) { $passArgs["ReleaseNotes"] = $ReleaseNotes }
if ($LocalOnly) { $passArgs["LocalOnly"] = $true }
if ($SkipBuild) { $passArgs["SkipBuild"] = $true }
if ($SkipAuroraUpload) { $passArgs["SkipAuroraUpload"] = $true }

& $scriptPath @passArgs
