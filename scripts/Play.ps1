# VIctory-Best product entry — one command from a valid GameDir.
#
#   .\scripts\Play.ps1 -GameDir "D:\GTA 6\GTA6.Xbox.v1.0.2.1-CYBERLEEK" -Exe "D:\GTA 6\game_scarlett_master.exe" -LinkExe
#   .\scripts\Play.ps1 -GameDir "D:\Games\GTA6"          # exe already inside
#   .\scripts\Play.ps1 -GameDir "..." -Unsafe             # aggressive
#   .\scripts\Play.ps1 -GameDir "..." -SeriesS            # pareto FPS console profile
#   .\scripts\Play.ps1 -GameDir "..." -Vendor amd -Port
#   .\scripts\Play.ps1 -GameDir "..." -Vendor amd -Fsr4K quality
#   .\scripts\Play.ps1 -GameDir "..." -Panel
#   .\scripts\Play.ps1 -GameDir "..." -Osd
#   .\scripts\Play.ps1 -GameDir "..." -Profile 8gb
#   .\scripts\Play.ps1 -GameDir "..." -Profile rtx3070 -Unsafe
#
# Defaults (product-correct): Safe ON, Residency ON, Console Series X, Vendor auto.
# -Profile 8gb|rtx3070 is the RTX 3070 8 GB memory recipe (docs/_play_profile_8gb.md).
# It does not turn on ASYNC_SUBMIT, PORT_GUARD, PORT_JOURNAL, or INPLACE.
# The performance panel stays off (Safe). -Panel sets VICTORY_PANEL=1; -NoPanel forces it off.
# The richer OSD stays off (Safe). -Osd sets VICTORY_OSD=1 (compact; F9 cycles compact/full/off).
# FSR stays opt-in and needs VICTORY_FIDELITYFX_DIR (DLL not shipped).
# Implementation presets live in play-best.ps1; this file owns the product contract.

param(
    [Parameter(Mandatory)][string]$GameDir,
    [string]$Exe,
    [switch]$LinkExe,
    [ValidateSet('nvidia', 'amd', 'auto')][string]$Vendor = 'auto',
    [switch]$Unsafe,
    [switch]$Safe,
    [switch]$NoResidency,
    [switch]$Port,
    [switch]$RayTracing,
    [switch]$Bake,
    [switch]$Fsr,
    [ValidateSet('quality', 'balanced', 'performance')][string]$Fsr4K,
    [switch]$SeriesS,
    [switch]$Panel,
    [switch]$NoPanel,
    [switch]$Osd,
    # RTX 3070 / 8 GB NVIDIA memory recipe. rtx3070 is an alias. docs/_play_profile_8gb.md
    [ValidateSet('8gb', 'rtx3070')][string]$Profile,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'GameDir.ps1')

if ($Unsafe -and $Safe) { throw "Use either -Safe or -Unsafe, not both." }

$resolved = Resolve-VictoryGameDir -GameDir $GameDir -Exe $Exe -LinkExe:$LinkExe
$env:VICTORY_GAME_DIR = $resolved.GameDir
if (-not $env:VICTORY_CACHE_DIR) {
    $env:VICTORY_CACHE_DIR = Join-Path $env:LOCALAPPDATA 'VIctory\cache-best'
}
if (-not $env:VICTORY_DATA_DIR) {
    $env:VICTORY_DATA_DIR = Join-Path $env:LOCALAPPDATA 'VIctory\data-best'
}

Write-Host "VIctory-Best"
Write-Host "  GameDir : $($resolved.GameDir)"
Write-Host "  Exe     : $($resolved.Exe)"
Write-Host "  Cache   : $env:VICTORY_CACHE_DIR"
Write-Host "  Data    : $env:VICTORY_DATA_DIR"

$playArgs = @{
    Exe    = $resolved.Exe
    Vendor = $Vendor
    Build  = $Build
    More   = $More
}
if ($Unsafe) { $playArgs['Unsafe'] = $true }
else { $playArgs['Safe'] = $true }
if (-not $NoResidency) { $playArgs['Residency'] = $true }
if ($Port) { $playArgs['Port'] = $true }
if ($RayTracing) { $playArgs['RayTracing'] = $true }
if ($Bake) { $playArgs['Bake'] = $true }
if ($Fsr -and $Fsr4K) { throw "Use -Fsr (quality) or -Fsr4K <quality|balanced|performance>, not both." }
if ($Fsr) { $playArgs['Fsr'] = $true }
if ($Fsr4K) { $playArgs['Fsr4K'] = $Fsr4K }
if ($SeriesS) { $playArgs['SeriesS'] = $true }
if ($Panel) { $playArgs['Panel'] = $true }
if ($NoPanel) { $playArgs['NoPanel'] = $true }
if ($Profile) { $playArgs['Profile'] = $Profile }
if ($Osd) { $playArgs['Osd'] = $true }

& (Join-Path $PSScriptRoot 'play-best.ps1') @playArgs
exit $LASTEXITCODE
