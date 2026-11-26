# GAME_DIR contract for VIctory-Best.
# Dot-source: . (Join-Path $PSScriptRoot 'GameDir.ps1')
#
# Valid GameDir = folder with title exe AND payload (MicrosoftGame.Config | *.rpf | gameos.xvd).

function Test-VictoryGamePayload([string]$Dir) {
    if (-not (Test-Path -LiteralPath $Dir -PathType Container)) { return $false }
    if (Test-Path -LiteralPath (Join-Path $Dir 'MicrosoftGame.Config')) { return $true }
    if (Test-Path -LiteralPath (Join-Path $Dir 'gameos.xvd')) { return $true }
    if (Get-ChildItem -LiteralPath $Dir -Filter '*.rpf' -File -ErrorAction SilentlyContinue | Select-Object -First 1) {
        return $true
    }
    return $false
}

function Get-VictoryTitleExeName([string]$GameDir) {
    $cfg = Join-Path $GameDir 'MicrosoftGame.Config'
    if (Test-Path -LiteralPath $cfg) {
        try {
            [xml]$xml = Get-Content -LiteralPath $cfg -Raw
            # Multiple <Executable> nodes → .Name is an Object[]; [string]$arr joins with spaces
            # and produces an invalid LinkExe destination (e.g. "a.exe b.exe").
            foreach ($node in @($xml.Game.ExecutableList.Executable)) {
                if (-not $node) { continue }
                $n = [string]$node.Name
                if (-not [string]::IsNullOrWhiteSpace($n)) { return $n.Trim() }
            }
        } catch {}
    }
    return 'game_scarlett_master.exe'
}

function Find-VictoryTitleExe([string]$GameDir) {
    $name = Get-VictoryTitleExeName $GameDir
    $at = Join-Path $GameDir $name
    if (Test-Path -LiteralPath $at) { return (Resolve-Path -LiteralPath $at).Path }
    $any = Get-ChildItem -LiteralPath $GameDir -Filter 'game_scarlett*.exe' -File -ErrorAction SilentlyContinue |
        Select-Object -First 1
    if ($any) { return $any.FullName }
    return $null
}

<#
.SYNOPSIS
  Resolve a canonical GameDir + absolute exe path.

.PARAMETER GameDir
  Folder that should hold exe + payload.

.PARAMETER Exe
  Optional path to title exe (may live outside GameDir; will be linked/copied in).

.PARAMETER LinkExe
  If exe is outside GameDir, create a hardlink (fallback: copy) named as the title exe.
#>
function Resolve-VictoryGameDir {
    param(
        [string]$GameDir,
        [string]$Exe,
        [switch]$LinkExe
    )

    if (-not $GameDir -and -not $Exe) {
        throw "Provide -GameDir and/or -Exe."
    }

    if ($Exe) {
        if (-not (Test-Path -LiteralPath $Exe -PathType Leaf)) {
            throw "Executable not found: $Exe"
        }
        $Exe = (Resolve-Path -LiteralPath $Exe).Path
    }

    if (-not $GameDir) {
        $GameDir = Split-Path -Parent $Exe
    }
    if (-not (Test-Path -LiteralPath $GameDir -PathType Container)) {
        throw "GameDir not found: $GameDir"
    }
    $GameDir = (Resolve-Path -LiteralPath $GameDir).Path

    if (-not (Test-VictoryGamePayload $GameDir)) {
        throw @"
GameDir lacks title payload (need MicrosoftGame.Config, gameos.xvd, or *.rpf):
  $GameDir
If your exe sits beside a dump folder, pass -GameDir <dump> -Exe <exe> so the exe can be linked in.
"@
    }

    $wantName = Get-VictoryTitleExeName $GameDir
    $inDir = Find-VictoryTitleExe $GameDir

    if (-not $inDir) {
        if (-not $Exe) {
            throw "GameDir has payload but no title exe. Pass -Exe path to $wantName (will link/copy into GameDir)."
        }
        if (-not $LinkExe) {
            throw "Exe is outside GameDir and GameDir has no exe. Re-run with -LinkExe to hardlink/copy into GameDir."
        }
        $dest = Join-Path $GameDir $wantName
        Write-Host "Placing title exe into GameDir as $wantName ..."
        try {
            New-Item -ItemType HardLink -Path $dest -Target $Exe -Force | Out-Null
            Write-Host "  hardlink: $dest"
        } catch {
            Copy-Item -LiteralPath $Exe -Destination $dest -Force
            Write-Host "  copied: $dest (hardlink failed: $($_.Exception.Message))"
        }
        $inDir = $dest
    } elseif ($Exe -and ((Resolve-Path -LiteralPath $inDir).Path -ne $Exe)) {
        Write-Host "Using exe already in GameDir: $inDir"
        Write-Host "  (ignoring external -Exe for launch path; GameDir contract wins)"
    }

    [pscustomobject]@{
        GameDir = $GameDir
        Exe     = (Resolve-Path -LiteralPath $inDir).Path
        ExeName = Split-Path -Leaf $inDir
    }
}
