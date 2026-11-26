# GUI over product entry Play.ps1 (GameDir contract).
# Double-click or: powershell -ExecutionPolicy Bypass -File .\scripts\Best-Launcher.ps1

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

. (Join-Path $PSScriptRoot 'Best-Launcher-Helpers.ps1')
. (Join-Path $PSScriptRoot 'GameDir.ps1')

$Best = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$play = Join-Path $PSScriptRoot 'Play.ps1'
$build = Join-Path $PSScriptRoot 'build-best.ps1'

$form = New-Object Windows.Forms.Form
$form.Text = 'VIctory-Best'
$form.Size = New-Object Drawing.Size(620, 520)
$form.StartPosition = 'CenterScreen'
$form.Font = New-Object Drawing.Font('Segoe UI', 10)

function L([string]$t, [int]$x, [int]$y) {
    $c = New-Object Windows.Forms.Label
    $c.Text = $t; $c.Location = New-Object Drawing.Point($x, $y); $c.AutoSize = $true
    $form.Controls.Add($c) | Out-Null
    $c
}
function T([int]$x, [int]$y, [int]$w) {
    $c = New-Object Windows.Forms.TextBox
    $c.Location = New-Object Drawing.Point($x, $y); $c.Width = $w
    $form.Controls.Add($c) | Out-Null
    $c
}

L 'GameDir (dump folder with .rpf / MicrosoftGame.Config)' 20 16 | Out-Null
$gameDir = T 20 40 360
$browseDir = New-Object Windows.Forms.Button
$browseDir.Text = 'Folder…'; $browseDir.Location = New-Object Drawing.Point(390, 38); $browseDir.Width = 90
$browseDir.Add_Click({
    $d = New-Object Windows.Forms.FolderBrowserDialog
    $d.Description = 'Select GameDir (title dump)'
    if ($d.ShowDialog() -eq 'OK') {
        $gameDir.Text = $d.SelectedPath
        $found = Find-VictoryTitleExe $d.SelectedPath
        if ($found) { $exe.Text = $found }
        Update-GameFilePanel
    }
})
$form.Controls.Add($browseDir)

L 'Title exe (optional if already inside GameDir)' 20 68 | Out-Null
$exe = T 20 92 360
$browse = New-Object Windows.Forms.Button
$browse.Text = 'Browse…'; $browse.Location = New-Object Drawing.Point(390, 90); $browse.Width = 90
$browse.Add_Click({
    $d = New-Object Windows.Forms.OpenFileDialog
    $d.Filter = 'Executable (*.exe)|*.exe|All|*.*'
    if ($d.ShowDialog() -eq 'OK') {
        $exe.Text = $d.FileName
        if (-not $gameDir.Text) { $gameDir.Text = Split-Path -Parent $d.FileName }
        Update-GameFilePanel
    }
})
$form.Controls.Add($browse)

$findGame = New-Object Windows.Forms.Button
$findGame.Text = 'Find game'; $findGame.Location = New-Object Drawing.Point(490, 38); $findGame.Width = 100
$findGame.Add_Click({
    $findGame.Enabled = $false
    $prev = [Windows.Forms.Cursor]::Current
    [Windows.Forms.Cursor]::Current = [Windows.Forms.Cursors]::WaitCursor
  try {
        Say 'Searching drives C–Z (depth 3)…'
        $folder = Search-VictoryGameOnDrives
        if ($folder) {
            $gameDir.Text = $folder
            $foundExe = Find-VictoryTitleExe $folder
            if ($foundExe) {
                $exe.Text = $foundExe
                Say "Found: $folder"
            } else {
                $exe.Text = ''
                Say "Found payload GameDir: $folder (browse to title exe; keep Link exe checked)"
            }
            Update-GameFilePanel
        } else {
            [Windows.Forms.MessageBox]::Show(
                'The game was not found on any drive. Choose GameDir with Folder…',
                'Find game',
                [Windows.Forms.MessageBoxButtons]::OK,
                [Windows.Forms.MessageBoxIcon]::Information
            ) | Out-Null
            Say 'Find game: not found.'
        }
    } finally {
        [Windows.Forms.Cursor]::Current = $prev
        $findGame.Enabled = $true
    }
})
$form.Controls.Add($findGame)

L 'Game files (GameDir)' 20 120 | Out-Null
$filePanel = New-Object Windows.Forms.FlowLayoutPanel
$filePanel.Location = New-Object Drawing.Point(20, 142)
$filePanel.Size = New-Object Drawing.Size(570, 52)
$filePanel.WrapContents = $true
$filePanel.AutoScroll = $true
$form.Controls.Add($filePanel)

$toolchainLabel = L 'Toolchain: checking…' 20 200
$toolchainLabel.ForeColor = [Drawing.Color]::DimGray

L 'Vendor' 20 226 | Out-Null
$vendor = New-Object Windows.Forms.ComboBox
$vendor.Location = New-Object Drawing.Point(20, 250); $vendor.Width = 120
[void]$vendor.Items.AddRange(@('auto', 'nvidia', 'amd'))
$vendor.SelectedItem = 'auto'
$form.Controls.Add($vendor)

L 'Build' 150 226 | Out-Null
$buildProfile = New-Object Windows.Forms.ComboBox
$buildProfile.Location = New-Object Drawing.Point(150, 250); $buildProfile.Width = 100
[void]$buildProfile.Items.AddRange(@('diag', 'release'))
$buildProfile.SelectedItem = 'diag'
$form.Controls.Add($buildProfile)

$safe = New-Object Windows.Forms.CheckBox
$safe.Text = 'Safe'; $safe.Location = New-Object Drawing.Point(270, 252); $safe.AutoSize = $true
$safe.Checked = $true
$safeTip = New-Object Windows.Forms.ToolTip
$safeTip.SetToolTip($safe, 'Product default. Uncheck = -Unsafe (ASYNC_SUBMIT mid-risk).')
$form.Controls.Add($safe)

$port = New-Object Windows.Forms.CheckBox
$port.Text = 'PORT_*'; $port.Location = New-Object Drawing.Point(340, 252); $port.AutoSize = $true
$form.Controls.Add($port)

$residency = New-Object Windows.Forms.CheckBox
$residency.Text = 'Residency'; $residency.Location = New-Object Drawing.Point(410, 252); $residency.AutoSize = $true
$residency.Checked = $true
$resTip = New-Object Windows.Forms.ToolTip
$resTip.SetToolTip($residency, 'Product default. Memory pressure / pareto-residency knobs.')
$form.Controls.Add($residency)

$rt = New-Object Windows.Forms.CheckBox
$rt.Text = 'Ray tracing'; $rt.Location = New-Object Drawing.Point(500, 252); $rt.AutoSize = $true
$rtTip = New-Object Windows.Forms.ToolTip
$rtTip.SetToolTip($rt, 'Off by default. Device-removal risk — leave unchecked for long sessions.')
$form.Controls.Add($rt)

L 'FSR 4K' 20 280 | Out-Null
$fsr = New-Object Windows.Forms.ComboBox
$fsr.Location = New-Object Drawing.Point(78, 276); $fsr.Width = 120
$fsr.DropDownStyle = 'DropDownList'
[void]$fsr.Items.AddRange(@('off', 'quality', 'balanced', 'performance'))
$fsr.SelectedItem = 'off'
$fsrTip = New-Object Windows.Forms.ToolTip
$fsrTip.SetToolTip($fsr, 'Opt-in AMD upscale. Needs VICTORY_FIDELITYFX_DIR. Off keeps Safe defaults.')
$form.Controls.Add($fsr)

$seriesS = New-Object Windows.Forms.CheckBox
$seriesS.Text = 'Series S'; $seriesS.Location = New-Object Drawing.Point(270, 278); $seriesS.AutoSize = $true
$ssTip = New-Object Windows.Forms.ToolTip
$ssTip.SetToolTip($seriesS, 'Console profile series-s (pareto FPS). Default is Series X (title-correct).')
$form.Controls.Add($seriesS)

$linkExe = New-Object Windows.Forms.CheckBox
$linkExe.Text = 'Link exe into GameDir'; $linkExe.Location = New-Object Drawing.Point(360, 278); $linkExe.AutoSize = $true
$linkExe.Checked = $true
$linkTip = New-Object Windows.Forms.ToolTip
$linkTip.SetToolTip($linkExe, 'If exe is outside GameDir, hardlink/copy it in (required for split dumps).')
$form.Controls.Add($linkExe)

$log = New-Object Windows.Forms.TextBox
$log.Multiline = $true; $log.ScrollBars = 'Vertical'
$log.Location = New-Object Drawing.Point(20, 308); $log.Size = New-Object Drawing.Size(570, 130)
$log.ReadOnly = $true
$form.Controls.Add($log)

function Say([string]$m) { $log.AppendText("$m`r`n") }

function Update-GameFilePanel {
    $filePanel.Controls.Clear()
    $folder = $null
    if ($gameDir.Text) { $folder = Get-VictoryGameFolder -PathOrExe $gameDir.Text }
    if (-not $folder) { $folder = Get-VictoryGameFolder -PathOrExe $exe.Text }
    $check = Test-VictoryGameFolderFiles -Folder $folder
    foreach ($name in $Script:VictoryRequiredGameFiles) {
        $chip = New-Object Windows.Forms.Label
        $present = $false
        if ($check.Files.ContainsKey($name)) { $present = $check.Files[$name] }
        $chip.Text = " $name "
        $chip.AutoSize = $true
        $chip.Margin = New-Object Windows.Forms.Padding(2)
        $chip.BackColor = if ($present) { [Drawing.Color]::FromArgb(40, 120, 70) } else { [Drawing.Color]::FromArgb(140, 50, 50) }
        $chip.ForeColor = [Drawing.Color]::White
        $filePanel.Controls.Add($chip)
    }
}

function Refresh-ToolchainLabel {
    $st = Get-VictoryToolchainStatus
    if ($st.Ready) {
        $toolchainLabel.Text = 'Toolchain: Git, Rust, MSVC — OK'
        $toolchainLabel.ForeColor = [Drawing.Color]::FromArgb(40, 120, 70)
    } else {
        $toolchainLabel.Text = 'Toolchain missing: ' + ($st.Missing -join ', ')
        $toolchainLabel.ForeColor = [Drawing.Color]::FromArgb(180, 60, 60)
    }
    return $st
}

$exe.Add_Leave({ Update-GameFilePanel })
$gameDir.Add_Leave({ Update-GameFilePanel })

$run = New-Object Windows.Forms.Button
$run.Text = 'Play'; $run.Location = New-Object Drawing.Point(20, 452); $run.Width = 120
$run.Add_Click({
    if (-not $gameDir.Text -or -not (Test-Path -LiteralPath $gameDir.Text -PathType Container)) {
        [Windows.Forms.MessageBox]::Show('Select a GameDir (title dump folder).') | Out-Null
        return
    }
    $check = Test-VictoryGameFolderFiles -Folder $gameDir.Text
    if (-not $check.AllPresent) {
        $r = [Windows.Forms.MessageBox]::Show(
            'Some expected game files are missing in GameDir. Play anyway?',
            'Game files',
            [Windows.Forms.MessageBoxButtons]::YesNo,
            [Windows.Forms.MessageBoxIcon]::Warning
        )
        if ($r -ne 'Yes') { return }
    }
    $args = @(
        '-GameDir', $gameDir.Text,
        '-Vendor', [string]$vendor.SelectedItem,
        '-Build', [string]$buildProfile.SelectedItem
    )
    if ($exe.Text) { $args += @('-Exe', $exe.Text) }
    if ($linkExe.Checked) { $args += '-LinkExe' }
    if (-not $safe.Checked) { $args += '-Unsafe' }
    if ($port.Checked) { $args += '-Port' }
    if (-not $residency.Checked) { $args += '-NoResidency' }
    if ($rt.Checked) { $args += '-RayTracing' }
    if ($seriesS.Checked) { $args += '-SeriesS' }
    if ($fsr.SelectedItem -and [string]$fsr.SelectedItem -ne 'off') {
        $args += @('-Fsr4K', [string]$fsr.SelectedItem)
    }
    Say "Starting: Play.ps1 $($args -join ' ')"
    Start-VictoryPowershellScript -ScriptPath $play -ScriptArgs $args -WorkingDirectory $Best
})
$form.Controls.Add($run)

$bld = New-Object Windows.Forms.Button
$bld.Text = 'Build both engines'; $bld.Location = New-Object Drawing.Point(160, 452); $bld.Width = 160
$bld.Add_Click({
    $st = Refresh-ToolchainLabel
    if (-not $st.Ready) {
        $msg = "Missing: $($st.Missing -join ', ').`r`n`r`n$((Get-VictoryToolchainWingetHint))"
        $r = [Windows.Forms.MessageBox]::Show(
            $msg,
            'Toolchain preflight',
            [Windows.Forms.MessageBoxButtons]::OKCancel,
            [Windows.Forms.MessageBoxIcon]::Warning
        )
        if ($r -eq 'Cancel') {
            Say 'Build cancelled (toolchain incomplete).'
            return
        }
    }
    $prof = [string]$buildProfile.SelectedItem
    Say "Building ($prof) — opens new window…"
    Start-VictoryPowershellScript -ScriptPath $build -ScriptArgs @('-Vendor', 'both', '-Build', $prof) -WorkingDirectory $Best
})
$form.Controls.Add($bld)

$open = New-Object Windows.Forms.Button
$open.Text = 'Open folder'; $open.Location = New-Object Drawing.Point(340, 452); $open.Width = 120
$open.Add_Click({ Start-Process explorer.exe -ArgumentList (Escape-VictoryArg $Best) })
$form.Controls.Add($open)

$refreshTc = New-Object Windows.Forms.Button
$refreshTc.Text = 'Recheck tools'; $refreshTc.Location = New-Object Drawing.Point(480, 452); $refreshTc.Width = 110
$refreshTc.Add_Click({
    $st = Refresh-ToolchainLabel
    if ($st.Ready) { Say 'Toolchain OK.' } else { Say ('Missing: ' + ($st.Missing -join ', ')) }
})
$form.Controls.Add($refreshTc)

Say "Root: $Best"
[void](Refresh-ToolchainLabel)
Update-GameFilePanel
[Windows.Forms.Application]::Run($form)