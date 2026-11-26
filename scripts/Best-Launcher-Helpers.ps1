# Mandyhub-inspired preflight helpers (reimplemented; no Rust GUI vendored).
# Game file list and drive search aligned with Z-rox/mandyhub REQUIRED[].

$Script:VictoryGameExeName = 'game_scarlett_master.exe'
$Script:VictoryRequiredGameFiles = @(
    $Script:VictoryGameExeName,
    'MicrosoftGame.Config',
    'common.rpf',
    'data.rpf',
    'levels.rpf',
    'script.rpf',
    'shaders.rpf',
    'textures.rpf'
)

$Script:VictorySearchSkipDirNames = @(
    'windows', 'program files', 'program files (x86)', 'programdata', 'appdata'
)

function Get-VictoryGameFolder {
    param([string]$PathOrExe)
    if ([string]::IsNullOrWhiteSpace($PathOrExe)) { return $null }
    $p = $PathOrExe.Trim()
    if (Test-Path -LiteralPath $p -PathType Leaf) {
        return (Split-Path -LiteralPath $p -Parent)
    }
    if (Test-Path -LiteralPath $p -PathType Container) {
        return $p
    }
    return $null
}

function Test-VictoryGameFolderFiles {
    param([string]$Folder)
    $result = [ordered]@{ Folder = $Folder; AllPresent = $false; Files = @{} }
    if (-not $Folder -or -not (Test-Path -LiteralPath $Folder -PathType Container)) {
        return $result
    }
    $all = $true
    foreach ($name in $Script:VictoryRequiredGameFiles) {
        $present = Test-Path -LiteralPath (Join-Path $Folder $name) -PathType Leaf
        $result.Files[$name] = $present
        if (-not $present) { $all = $false }
    }
    $result.AllPresent = $all
    return $result
}

function Test-VictoryGameDirPayload {
    param([string]$Folder)
    if (-not $Folder -or -not (Test-Path -LiteralPath $Folder -PathType Container)) { return $false }
    if (Test-Path -LiteralPath (Join-Path $Folder 'MicrosoftGame.Config') -PathType Leaf) { return $true }
    if (Test-Path -LiteralPath (Join-Path $Folder 'gameos.xvd') -PathType Leaf) { return $true }
    if (Get-ChildItem -LiteralPath $Folder -Filter '*.rpf' -File -ErrorAction SilentlyContinue | Select-Object -First 1) {
        return $true
    }
    return $false
}

function Find-VictoryGameFolderIn {
    param(
        [string]$Root,
        [int]$Depth = 3
    )
    if (-not $Root -or -not (Test-Path -LiteralPath $Root -PathType Container)) { return $null }
    $exe = Join-Path $Root $Script:VictoryGameExeName
    # Prefer complete GameDir (exe+payload); also accept payload-only dumps (LinkExe later).
    if ((Test-Path -LiteralPath $exe -PathType Leaf) -or (Test-VictoryGameDirPayload $Root)) {
        return $Root
    }
    if ($Depth -le 0) { return $null }
    try {
        $entries = Get-ChildItem -LiteralPath $Root -Directory -ErrorAction Stop
    } catch {
        return $null
    }
    foreach ($e in $entries) {
        $name = $e.Name.ToLowerInvariant()
        if ($name.StartsWith('$') -or $name.StartsWith('.')) { continue }
        if ($Script:VictorySearchSkipDirNames -contains $name) { continue }
        $found = Find-VictoryGameFolderIn -Root $e.FullName -Depth ($Depth - 1)
        if ($found) { return $found }
    }
    return $null
}

function Search-VictoryGameOnDrives {
    param([int]$DepthPerDrive = 3)
    foreach ($code in 67..90) {
        $letter = [char]$code
        $root = "${letter}:\"
        if (-not (Test-Path -LiteralPath $root)) { continue }
        $found = Find-VictoryGameFolderIn -Root $root -Depth $DepthPerDrive
        if ($found) { return $found }
    }
    return $null
}

function Test-VictoryProgramAnswers {
    param(
        [string]$CommandOrPath
    )
  if ([string]::IsNullOrWhiteSpace($CommandOrPath)) { return $false }
    try {
        $null = & $CommandOrPath --version 2>&1
        return $true
    } catch {
        return $false
    }
}

function Resolve-VictoryGit {
    $candidates = @(
        'git',
        ${env:ProgramFiles} + '\Git\cmd\git.exe',
        ${env:ProgramFiles(x86)} + '\Git\cmd\git.exe',
        ${env:LOCALAPPDATA} + '\Programs\Git\cmd\git.exe'
    )
    foreach ($c in $candidates) {
        if (-not $c) { continue }
        if ($c -eq 'git') {
            if (Test-VictoryProgramAnswers 'git') { return 'git' }
            continue
        }
        if ((Test-Path -LiteralPath $c) -and (Test-VictoryProgramAnswers $c)) { return $c }
    }
    return $null
}

function Resolve-VictoryCargo {
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $candidates = @('cargo', (Join-Path $cargoHome 'bin\cargo.exe'))
    foreach ($c in $candidates) {
        if (-not $c) { continue }
        if ($c -eq 'cargo') {
            if (Test-VictoryProgramAnswers 'cargo') { return 'cargo' }
            continue
        }
        if ((Test-Path -LiteralPath $c) -and (Test-VictoryProgramAnswers $c)) { return $c }
    }
    return $null
}

function Test-VictoryMsvcLinker {
    $roots = [System.Collections.Generic.List[string]]::new()
    $pf86 = ${env:ProgramFiles(x86)}
    if ($pf86) {
        $vswhere = Join-Path $pf86 'Microsoft Visual Studio\Installer\vswhere.exe'
        if (Test-Path -LiteralPath $vswhere) {
            try {
                # @() keeps a single vswhere path as one item; skip null/blank before Trim.
                $lines = @(& $vswhere -all -products '*' -property installationPath 2>$null)
                foreach ($line in $lines) {
                    if ($null -eq $line) { continue }
                    $t = ([string]$line).Trim()
                    if ($t) { [void]$roots.Add($t) }
                }
            } catch {}
        }
    }
    foreach ($base in @(${env:ProgramFiles}, $pf86)) {
        if (-not $base) { continue }
        $vs = Join-Path $base 'Microsoft Visual Studio'
        if (-not (Test-Path -LiteralPath $vs)) { continue }
        try {
            foreach ($year in Get-ChildItem -LiteralPath $vs -Directory -ErrorAction SilentlyContinue) {
                foreach ($edition in Get-ChildItem -LiteralPath $year.FullName -Directory -ErrorAction SilentlyContinue) {
                    [void]$roots.Add($edition.FullName)
                }
            }
        } catch {}
    }
    foreach ($root in $roots) {
        $msvc = Join-Path $root 'VC\Tools\MSVC'
        if (-not (Test-Path -LiteralPath $msvc)) { continue }
        try {
            foreach ($ver in Get-ChildItem -LiteralPath $msvc -Directory -ErrorAction SilentlyContinue) {
                $link = Join-Path $ver.FullName 'bin\Hostx64\x64\link.exe'
                if (Test-Path -LiteralPath $link) { return $true }
            }
        } catch {}
    }
    return $false
}

function Get-VictoryToolchainStatus {
    $git = Resolve-VictoryGit
    $cargo = Resolve-VictoryCargo
    $msvc = Test-VictoryMsvcLinker
    $missing = [System.Collections.Generic.List[string]]::new()
    if (-not $git) { [void]$missing.Add('Git') }
    if (-not $cargo) { [void]$missing.Add('Rust (cargo)') }
    if (-not $msvc) { [void]$missing.Add('C++ build tools (MSVC link.exe)') }
    return [pscustomobject]@{
        Ready   = ($missing.Count -eq 0)
        Git     = [bool]$git
        Cargo   = [bool]$cargo
        Msvc    = $msvc
        Missing = $missing.ToArray()
    }
}

function Get-VictoryToolchainWingetHint {
    @(
        'Optional installs (run in an elevated terminal if you want winget):',
        '  winget install --id Git.Git -e',
        '  winget install --id Microsoft.VisualStudio.2022.BuildTools -e',
        '  winget install --id Rustlang.Rustup -e'
    ) -join "`r`n"
}

# Quote for Start-Process -ArgumentList so paths with spaces (e.g. D:\GTA 6 inD3X) survive.
function Escape-VictoryArg {
    param([Parameter(Mandatory)][AllowEmptyString()][string]$Value)
    if ($Value -eq '') { return '""' }
    if ($Value -notmatch '[\s"]') { return $Value }
    return '"' + ($Value -replace '"', '\"') + '"'
}

function Start-VictoryPowershellScript {
    param(
        [Parameter(Mandatory)][string]$ScriptPath,
        [string[]]$ScriptArgs = @(),
        [string]$WorkingDirectory
    )
    $parts = @(
        '-NoExit',
        '-ExecutionPolicy', 'Bypass',
        '-File', (Escape-VictoryArg $ScriptPath)
    )
    foreach ($a in $ScriptArgs) { $parts += (Escape-VictoryArg $a) }
    $argLine = $parts -join ' '
    $wd = if ($WorkingDirectory) { $WorkingDirectory } else { Split-Path -Parent $ScriptPath }
    Start-Process -FilePath powershell.exe -ArgumentList $argLine -WorkingDirectory $wd
}