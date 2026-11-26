# VIctory-Best backend presets. Prefer product entry: .\scripts\Play.ps1 -GameDir ...
#
#   .\scripts\play-best.ps1 -Exe <game.exe> -Vendor auto
#   .\scripts\play-best.ps1 -Exe <game.exe> -Unsafe
#   .\scripts\play-best.ps1 -Exe <game.exe> -Residency -SeriesS
#   .\scripts\play-best.ps1 -Exe <game.exe> -Vendor amd -Fsr4K balanced
#   .\scripts\play-best.ps1 -Exe <game.exe> -Panel
#   .\scripts\play-best.ps1 -Exe <game.exe> -Osd
#   .\scripts\play-best.ps1 -Exe <game.exe> -Profile 8gb
#   .\scripts\play-best.ps1 -Exe <game.exe> -Profile rtx3070 -Unsafe
#
# -Profile 8gb|rtx3070: Safe-compatible 8 GB card windows / texture room.
# Does not enable ASYNC_SUBMIT, PORT_GUARD, PORT_JOURNAL, or INPLACE.
# docs/_play_profile_8gb.md
#
# Build: .\scripts\build-best.ps1 -Vendor both -Build diag
# Model: docs/ARCHITECTURE.md

param(
    [Parameter(Mandatory)][string]$Exe,
    [ValidateSet('nvidia', 'amd', 'auto')][string]$Vendor = 'auto',
    # Default Safe when invoked alone: ASYNC_SUBMIT off. -Unsafe restores aggressive.
    [switch]$Safe,
    [switch]$Unsafe,
    [switch]$RayTracing,
    [switch]$Port,
    [switch]$Residency,
    [switch]$Bake,
    [switch]$Fsr,
    [ValidateSet('quality', 'balanced', 'performance')][string]$Fsr4K,
    [switch]$SeriesS,
    # Diagnostics overlay (VICTORY_PANEL). Off unless -Panel. -NoPanel forces off
    # even if -More set it. Safe does not turn it on. F3 toggles while focused.
    # A release build has no panel module.
    [switch]$Panel,
    [switch]$NoPanel,
    # Richer GDI overlay (VICTORY_OSD). Off unless -Osd. Safe does not turn it on.
    # F9 cycles compact, full, and off while the game window is in front.
    # GPU temperature needs NVIDIA nvml.dll. The text panel stays VICTORY_PANEL.
    [switch]$Osd,
    # 8 GB NVIDIA memory recipe (victory-unified Play-GTA6-RTX3070). rtx3070 is an alias.
    # Safe stays ASYNC off. Does not set PORT_GUARD, PORT_JOURNAL, or INPLACE.
    [ValidateSet('8gb', 'rtx3070')][string]$Profile,
    [ValidateSet('diag', 'release')][string]$Build = 'diag',
    [hashtable]$More = @{}
)
if ($Unsafe -and $Safe) { throw "Use either -Safe or -Unsafe, not both." }
# Safe is the Best default; -Safe remains accepted as an explicit no-op affirm.
$Safe = -not $Unsafe

$Best = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

function Detect-Vendor {
    try {
        $adapters = Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name
        $joined = ($adapters -join ' ')
        if ($joined -match 'NVIDIA') { return 'nvidia' }
        if ($joined -match 'AMD|Radeon') { return 'amd' }
    } catch {}
    return 'nvidia'
}

if ($Vendor -eq 'auto') {
    $Vendor = Detect-Vendor
    Write-Host "Auto-detected vendor: $Vendor"
}

$engineRel = if ($Vendor -eq 'amd') { 'engine-amd' } else { 'engine' }
$engine = Join-Path $Best $engineRel
$short = if ($Vendor -eq 'amd') { 'C:\vt-amd' } else { 'C:\vt-eng' }
# Prefer the requested profile only. Falling back diag→release hid stale builds.
$candidates = @(
    (Join-Path $short "$Build\victory.exe"),
    (Join-Path $engine "target\$Build\victory.exe")
)
$victory = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $victory -and $Build -eq 'diag') {
    $fallback = @(
        (Join-Path $short 'release\victory.exe'),
        (Join-Path $engine 'target\release\victory.exe')
    ) | Where-Object { Test-Path $_ } | Select-Object -First 1
    if ($fallback) {
        Write-Host "WARNING: diag binary missing; refusing silent release fallback."
        Write-Host "  Found release at $fallback"
        Write-Host "  Rebuild: .\scripts\build-best.ps1 -Vendor $Vendor -Build diag"
        Write-Host "  Or pass -Build release explicitly."
        exit 1
    }
}
if (-not $victory) {
    Write-Host "Missing victory.exe. Tried:"
    $candidates | ForEach-Object { Write-Host "  $_" }
    Write-Host "Build with: .\scripts\build-best.ps1 -Vendor $Vendor -Build $Build"
    exit 1
}
if (-not (Test-Path $Exe)) { Write-Host "No $Exe"; exit 1 }

# Prefer canonical GameDir (exe's folder) when caller did not set it.
if (-not $env:VICTORY_GAME_DIR) {
    $env:VICTORY_GAME_DIR = Split-Path -Parent (Resolve-Path $Exe).Path
}
if (-not $env:VICTORY_CACHE_DIR) {
    $env:VICTORY_CACHE_DIR = Join-Path $env:LOCALAPPDATA 'VIctory\cache-best'
}

# Shared baseline from victory-fork measurements (safe to set; unknown vars ignored by older trees).
$settings = [ordered]@{
    VICTORY_TEXTURE_BACK         = '1'   # water / boat mission
    VICTORY_D3D12_DRED           = 'faults'
    VICTORY_WATCH_RESERVATION    = '1'   # kelvaroq 0045; one GetWriteWatch / reservation
}

# ASYNC_SUBMIT is opt-in in engines; Safe keeps it off (other stabilisers too).
# Pin rewrite: Fill owns bytes, early Refresh, Detached mapping pins —
# docs/_async_submit_pin_port.md. ASYNC_PRESENT NVIDIA-only; QUEUE2 NVIDIA-only;
# FILL_WAIT NVIDIA fill_ahead (AMD ignores).
if ($Safe) {
    $settings['VICTORY_ASYNC_SUBMIT'] = '0'
    $settings['VICTORY_WATCH_RESERVATION'] = '0'
    $settings['VICTORY_QUEUE2'] = '0'
    # Belt-and-suspenders: engine default already waits; keep explicit for Safe.
    $settings['VICTORY_FILL_WAIT'] = '1'
    Write-Host "Safe: ASYNC_SUBMIT=0 WATCH_RESERVATION=0 QUEUE2=0 FILL_WAIT=1. RT off unless -RayTracing."
} else {
    # Engines are ASYNC opt-in (`=1`); Unsafe turns it on (title memory pinned).
    $settings['VICTORY_ASYNC_SUBMIT'] = '1'
    Write-Host "Unsafe: ASYNC_SUBMIT=1 (title memory pinned; see _async_submit_pin_port.md)."
}

# Neptune_VI: sanitize GPU-written indirect args once, then run checked-raw
# singles (`INDIRECT_RAW=3`). Opt out with -More @{ VICTORY_CLAMP_AFTER_WRITER='0'; VICTORY_INDIRECT_RAW='0' }.
$settings['VICTORY_CLAMP_AFTER_WRITER'] = '1'
$settings['VICTORY_INDIRECT_RAW'] = '3'

if ($Vendor -eq 'nvidia') {
    # Measured on RTX 4070 (victory-fork README / diagnostics)
    $settings['VICTORY_HEAP_WORKER']  = '1'   # +40% world frames at boat
    $settings['VICTORY_LOOKUP_CACHE'] = '1'   # ~-14 ms / frame
    $settings['VICTORY_LATE_WAIT']    = '1'   # required by HEAP_WORKER
    $settings['VICTORY_GROUP_SYNC']   = 'auto' # VItoriaBr narrow-wave barrier skip
    $settings['VICTORY_AMBIENT']      = '0.6' # stand-in from 7900XTX/Belobug
    $settings['VICTORY_SHOW_AFTER']   = '1'   # defer bindless publish until upload lands
    # fill_ahead defaults to wait; belt-and-suspenders (opt out with =0).
    if (-not $settings.Contains('VICTORY_FILL_WAIT')) {
        $settings['VICTORY_FILL_WAIT'] = '1'
    }
    if (-not $Safe) {
        # 12 GB-class widen. -Profile 8gb replaces this pair after the vendor block.
        $settings['VICTORY_CARD_BUFFERS_MIN_KB'] = '64'
        $settings['VICTORY_CARD_BUFFERS_MB']     = '1280'
        # kelvaroq 0041 mesh launch — opt-in until GPU mesh test is green
        $settings['VICTORY_MESH_LAUNCH'] = '1'
        # kelvaroq 0038 — opt-in until game A/B (piecewise fill-ahead always on)
        $settings['VICTORY_DIRECT_CONSTANTS'] = '1'
        # cool_fox pareto: mip levels on demand (code already in tiles.rs)
        $settings['VICTORY_LEVELS_ON_DEMAND'] = '1'
    }
    if ($Safe) {
        $settings['VICTORY_ASYNC_PRESENT'] = '0'
    }
    if ($Residency) {
        # codec-d/cool_fox Play-VIctory.cmd pareto-residency extras
        $settings['VICTORY_AMBIENT_AIR'] = '1.5'
        $settings['VICTORY_LEVELS_ON_DEMAND'] = '1'
        # Gated module (cool_fox itself is always-on). feat/coolfox-residency.
        $settings['VICTORY_RESIDENCY'] = '1'
        # kelvaroq 0039: read-only copies in GPU upload heap (MB cap)
        $settings['VICTORY_REBAR_COPIES_MB'] = '2048'
        # Sync decoration bake uploads (needs SHOW_AFTER); off unless -Bake/-Residency
        $settings['VICTORY_BAKE_UPLOAD'] = '1'
        # Cache stays VICTORY_CACHE_DIR (product default cache-best from Play / above).
        Write-Host "Residency preset: RESIDENCY + BAKE_UPLOAD + LEVELS_ON_DEMAND + AMBIENT_AIR + REBAR 2048 MB (halved/off under critical commit)."
    }
} else {
    # Measured / default play path on RX 7900 XTX (7900XTX play.ps1 + PORT opt-in)
    $settings['VICTORY_TEXTURE_NO_WAIT']   = '1'
    $settings['VICTORY_SHOW_AFTER']        = '1'   # defer bindless publish until upload lands
    $settings['VICTORY_RELAY']             = '2'
    $settings['VICTORY_WIDE_BACK']         = '1'
    $settings['VICTORY_CARD_REHASH_RUNS']  = '1'
    $settings['VICTORY_JOIN_COPIES']       = '1'
    $settings['VICTORY_INDIRECT_WINDOW']   = '1'
    $settings['VICTORY_RELAY_COPY']        = '1'
    $settings['VICTORY_CARD_STEPS']        = '2'
    $settings['VICTORY_INDIRECT_BATCH']    = '2'
    $settings['VICTORY_MAP_THREADS']       = '1'
    $settings['VICTORY_TITLE_PRIORITIES']  = '0'
    $settings['VICTORY_CARD_AWAKE']        = '1'
    $settings['VICTORY_AMBIENT']           = '0.8'
    $settings['VICTORY_GROUP_SYNC']        = 'auto' # VItoriaBr narrow-wave barrier skip
    $settings['VICTORY_D3D12_DRED']        = 'light'
    # Belobug 81ebb7b: on by default in engine-amd; explicit so -More can turn off
    $settings['VICTORY_COMPILER_GUARD']    = '1'
    # Belobug main: hoist clamps before draws (7=default); stretch in-place ≥4 MiB
    $settings['VICTORY_HOIST_CLAMPS']      = '7'
    $settings['VICTORY_STRETCH']           = '1'
    if (-not $Safe) {
        $settings['VICTORY_THIN']       = '1'
        $settings['VICTORY_JOIN_PARTS'] = '8'
        $settings['VICTORY_UPLOAD_AHEAD'] = '1'
        # Ported from victory-fork (+40% world frames claim; needs LATE_WAIT)
        $settings['VICTORY_HEAP_WORKER']  = '1'
        $settings['VICTORY_LATE_WAIT']    = '1'
        # AMD already has thread-local buffer lookup cache (on unless =0)
        $settings['VICTORY_QUICK_FIND']   = '1'
        $settings['VICTORY_LEVELS_ON_DEMAND'] = '1'
        # kelvaroq 0038 — gated off PORT window addresses in code
        $settings['VICTORY_DIRECT_CONSTANTS'] = '1'
        # kelvaroq 0041 mesh launch — opt-in until GPU mesh test is green
        $settings['VICTORY_MESH_LAUNCH'] = '1'
    } else {
        $settings['VICTORY_UNDER_WIDE'] = '0'
        $settings['VICTORY_LAND_ECHO']  = '0'
        $settings['VICTORY_HOIST_CLAMPS'] = '0'
        $settings['VICTORY_STRETCH'] = '0'
    }
    if ($Residency) {
        $settings['VICTORY_RESIDENCY'] = '1'   # gated module (unlike cool_fox always-on)
        $settings['VICTORY_AMBIENT_AIR'] = '1.5'
        $settings['VICTORY_LEVELS_ON_DEMAND'] = '1'
        # AMD d16 table strides (t251); busts shader cache only when on
        $settings['VICTORY_TABLE_STRIDES'] = '1'
        # kelvaroq 0039 rebar copies (MB cap)
        $settings['VICTORY_REBAR_COPIES_MB'] = '2048'
        $settings['VICTORY_BAKE_UPLOAD'] = '1'
        Write-Host "AMD Residency: RESIDENCY + BAKE_UPLOAD + TABLE_STRIDES + REBAR 2048 + LEVELS_ON_DEMAND + AMBIENT_AIR (REBAR halved/off under critical commit)."
    }
    if ($Port) {
        $settings['VICTORY_PORT_CONSTANTS']   = '1'
        $settings['VICTORY_PORT_DESCRIPTORS'] = '1'
        Write-Host "PORT_* enabled (opt-in; city ~19 fps claimed on 7900 XTX)."
    }
}

# RT / BVH / ACTIVATE_RAYS stay off unless -RayTracing. Device-removal dumps
# needed when chasing 0x887A0005 or VICTORY_RAYS loss — see docs/_remaining_fixes.md.
if ($RayTracing) {
    $settings['VICTORY_BVH_BUILDER'] = '1'
    Write-Host "Ray tracing opted in (BVH_BUILDER=1). Keep off for stability on long sessions."
}
if ($Bake -and -not $settings.Contains('VICTORY_BAKE_UPLOAD')) {
    $settings['VICTORY_BAKE_UPLOAD'] = '1'
    Write-Host "BAKE_UPLOAD=1 (sync decoration bake uploads)."
}
if ($Fsr -and $Fsr4K) { throw "Use -Fsr (quality) or -Fsr4K <quality|balanced|performance>, not both." }
$fsrPreset = if ($Fsr4K) { $Fsr4K.ToLowerInvariant() } elseif ($Fsr) { 'quality' } else { $null }
if ($fsrPreset) {
    if ($Vendor -ne 'amd') {
        Write-Host "Warning: FSR is implemented on engine-amd; vendor is $Vendor."
    }
    if (-not $env:VICTORY_FIDELITYFX_DIR) {
        throw "FSR requires VICTORY_FIDELITYFX_DIR (folder with amd_fidelityfx_upscaler_dx12.dll; not shipped)."
    }
    $settings['VICTORY_FSR_4K'] = $fsrPreset
    Write-Host "FSR 4K: $fsrPreset (opt-in; Safe defaults unchanged)."
}
# victory-unified RTX 3070 8 GB recipe, Safe subset only.
# Unified's non-Safe path also sets ASYNC_SUBMIT, PORT_GUARD, and PORT_JOURNAL.
# Those stay off here. ASYNC_SUBMIT is already -Unsafe only (set above).
# PORT_GUARD / PORT_JOURNAL are AMD ports #6 and #7; -Port does not set them
# (-Port is PORT_CONSTANTS + PORT_DESCRIPTORS on AMD). INPLACE is never set.
# Pass -Unsafe -Port and -More only if you mean to turn a port on yourself.
$profile8 = $Profile -in @('8gb', 'rtx3070')
if ($profile8) {
    $settings['VICTORY_CARD_WINDOWS_MB'] = '256'
    $settings['VICTORY_TEXTURE_ROOM_PERCENT'] = '95'
    $bufferNote = 'Card buffer caps stay the engine default (min 1 MB, 1024 MB).'
    if (-not $Safe -and $Vendor -eq 'nvidia') {
        if ($settings.Contains('VICTORY_CARD_BUFFERS_MIN_KB')) {
            [void]$settings.Remove('VICTORY_CARD_BUFFERS_MIN_KB')
        }
        $settings['VICTORY_CARD_BUFFERS_MIN_MB'] = '1'
        $settings['VICTORY_CARD_BUFFERS_MB'] = '1024'
        $bufferNote = 'Unsafe buffers 1024 MB / min 1 MB (not the 1280 MB / 64 KB widen).'
    }
    # Residency's AMBIENT_AIR=1.5 is the indoor floor. Unified's 0.1 fights it.
    if ($Residency) {
        $ambientNote = 'Residency keeps AMBIENT and AMBIENT_AIR (unified 0.8 / 0.1 not applied).'
    } else {
        $settings['VICTORY_AMBIENT'] = '0.8'
        $settings['VICTORY_AMBIENT_AIR'] = '0.1'
        $ambientNote = 'No Residency: AMBIENT=0.8 AMBIENT_AIR=0.1.'
    }
    Write-Host "Profile 8gb: CARD_WINDOWS_MB=256 TEXTURE_ROOM_PERCENT=95. $bufferNote $ambientNote"
    Write-Host "Profile 8gb leaves ASYNC_SUBMIT, PORT_GUARD, PORT_JOURNAL, and INPLACE unset (Safe keeps ASYNC off)."
    if ($Vendor -eq 'amd') {
        Write-Host "Profile 8gb on AMD: memory knobs only. Relay and -Port presets are unchanged."
    }
}
# Off by default, including Safe. -Panel opts in; -More can set the variable;
# -NoPanel forces it off afterwards.
if ($Panel) {
    $settings['VICTORY_PANEL'] = '1'
    Write-Host "Panel: VICTORY_PANEL=1 (F3 hides it while a window of ours is in front). Diagnostics build only."
}
if ($Osd) {
    $settings['VICTORY_OSD'] = '1'
    Write-Host "OSD: VICTORY_OSD=1 (compact; F9 cycles compact, full, off). Off in Safe unless -Osd. NVIDIA load and temperature; blank on other cards."
}
foreach ($k in $More.Keys) { $settings[$k] = $More[$k] }
if ($NoPanel) {
    $settings['VICTORY_PANEL'] = '0'
}

# Clear inherited VICTORY_* except path knobs
$paths = 'VICTORY_CONFIG', 'VICTORY_GAME_DIR', 'VICTORY_CACHE_DIR', 'VICTORY_DATA_DIR', 'VICTORY_FIDELITYFX_DIR'
Get-ChildItem Env:VICTORY_* -ErrorAction SilentlyContinue |
    Where-Object { $_.Name -notin $paths } |
    ForEach-Object { Remove-Item "Env:$($_.Name)" }

foreach ($k in $settings.Keys) { Set-Item "Env:$k" $settings[$k] }

Write-Host "Engine : $engineRel ($Build)"
Write-Host "Vendor : $Vendor"
Write-Host "Binary : $victory"
Write-Host "Switches:"
$settings.GetEnumerator() | Sort-Object Name | ForEach-Object { Write-Host ("  {0}={1}" -f $_.Key, $_.Value) }

$Exe = (Resolve-Path $Exe).Path
$console = if ($SeriesS) { 'series-s' } else { 'series-x' }
Write-Host "Console: $console"
Write-Host "GameDir: $env:VICTORY_GAME_DIR"
Push-Location $engine
try {
    & $victory run $Exe --console $console --execute
    exit $LASTEXITCODE
} finally {
    Pop-Location
}
