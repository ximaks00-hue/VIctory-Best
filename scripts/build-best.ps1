# Build the vendor engine used by play-best.ps1.
#
#   .\scripts\build-best.ps1 -Vendor nvidia
#   .\scripts\build-best.ps1 -Vendor amd
#   .\scripts\build-best.ps1 -Vendor both
#
# Default target dirs are short (avoids blake3 ml64 path limits):
#   nvidia → C:\vt-eng
#   amd    → C:\vt-amd
# Override with -TargetDir, or pass '' to use <engine>/target.

param(
    [ValidateSet('nvidia', 'amd', 'both')][string]$Vendor = 'both',
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [string]$TargetDir = 'default'
)

$Best = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$ErrorActionPreference = 'Stop'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"

function Resolve-Target([string]$Rel) {
    if ($TargetDir -eq '') { return $null }
    if ($TargetDir -ne 'default') {
        # Shared -TargetDir with -Vendor both would overwrite both binaries.
        if ($Vendor -eq 'both') {
            throw "-TargetDir='$TargetDir' cannot be shared with -Vendor both (use default C:\vt-eng / C:\vt-amd, or build one vendor at a time)."
        }
        return $TargetDir
    }
    if ($Rel -eq 'engine-amd') { return 'C:\vt-amd' }
    return 'C:\vt-eng'
}

function Build-Engine([string]$Rel, [string]$Profile) {
    $dir = Join-Path $Best $Rel
    if (-not (Test-Path (Join-Path $dir 'Cargo.toml'))) {
        throw "Missing engine at $dir"
    }
    $td = Resolve-Target $Rel
    Write-Host "`n=== Building $Rel ($Profile) ==="
    Push-Location $dir
    try {
        if ($td) {
            $env:CARGO_TARGET_DIR = $td
            Write-Host "CARGO_TARGET_DIR=$td"
        } else {
            Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
        }
        # Arg array avoids Invoke-Expression breakage when TargetDir / paths have spaces.
        $cargoArgs = @('build', '--locked')
        if ($Profile -eq 'diag') {
            $cargoArgs += @('--profile', 'diag', '--features', 'diagnostics')
        } else {
            $cargoArgs += '--release'
        }
        $cargoArgs += @('-p', 'victory', '--bins')
        Write-Host ("cargo " + ($cargoArgs -join ' '))
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) { throw "cargo failed for $Rel ($LASTEXITCODE)" }
        $sub = if ($Profile -eq 'diag') { 'diag' } else { 'release' }
        $out = if ($td) { Join-Path $td "$sub\victory.exe" } else { Join-Path $dir "target\$sub\victory.exe" }
        if (Test-Path $out) {
            $len = (Get-Item $out).Length
            Write-Host ("OK {0} ({1:N1} MB)" -f $out, ($len / 1MB))
        } else {
            Write-Host "Built, but $out not found."
        }
    } finally {
        Pop-Location
    }
}

$targets = @()
if ($Vendor -eq 'nvidia' -or $Vendor -eq 'both') { $targets += 'engine' }
if ($Vendor -eq 'amd' -or $Vendor -eq 'both') { $targets += 'engine-amd' }

foreach ($t in $targets) { Build-Engine $t $Build }
Write-Host "`nDone. Launch with .\scripts\Play.ps1 -GameDir <dump> [-Vendor auto]"
