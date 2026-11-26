# Minimal GUI wrapper around play-best.ps1 (no kelvaroq dependency).
# Double-click or: powershell -ExecutionPolicy Bypass -File .\scripts\Best-Launcher.ps1

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing

. (Join-Path $PSScriptRoot 'Best-Launcher-Helpers.ps1')

$Best = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$play = Join-Path $PSScriptRoot 'play-best.ps1'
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

L 'Game executable' 20 16 | Out-Null
$exe = T 20 40 360
$browse = New-Object Windows.Forms.Button
$browse.Text = 'Browse…'; $browse.Location = New-Object Drawing.Point(390, 38); $browse.Width = 90
$browse.Add_Click({
    $d = New-Object Windows.Forms.OpenFileDialog
    $d.Filter = 'Executable (*.exe)|*.exe|All|*.*'
    if ($d.ShowDialog() -eq 'OK') {
        $exe.Text = $d.FileName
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
            $exe.Text = Join-Path $folder $Script:VictoryGameExeName
            Say "Found: $folder"
            Update-GameFilePanel
        } else {
            [Windows.Forms.MessageBox]::Show(
                'The game was not found on any drive. Choose its folder with Browse.',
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

L 'Game files (folder of selected .exe)' 20 72 | Out-Null
$filePanel = New-Object Windows.Forms.FlowLayoutPanel
$filePanel.Location = New-Object Drawing.Point(20, 94)
$filePanel.Size = New-Object Drawing.Size(570, 52)
$filePanel.WrapContents = $true
$filePanel.AutoScroll = $true
$form.Controls.Add($filePanel)

$toolchainLabel = L 'Toolchain: checking…' 20 152
$toolchainLabel.ForeColor = [Drawing.Color]::DimGray

L 'Vendor' 20 178 | Out-Null
$vendor = New-Object Windows.Forms.ComboBox
$vendor.Location = New-Object Drawing.Point(20, 202); $vendor.Width = 120
[void]$vendor.Items.AddRange(@('auto', 'nvidia', 'amd'))
$vendor.SelectedItem = 'auto'
$form.Controls.Add($vendor)

L 'Build' 150 178 | Out-Null
$buildProfile = New-Object Windows.Forms.ComboBox
$buildProfile.Location = New-Object Drawing.Point(150, 202); $buildProfile.Width = 100
[void]$buildProfile.Items.AddRange(@('diag', 'release'))
$buildProfile.SelectedItem = 'diag'
$form.Controls.Add($buildProfile)

$safe = New-Object Windows.Forms.CheckBox
$safe.Text = 'Safe'; $safe.Location = New-Object Drawing.Point(270, 204); $safe.AutoSize = $true
$safe.Checked = $true
$safeTip = New-Object Windows.Forms.ToolTip
$safeTip.SetToolTip($safe, 'Default on. ASYNC_SUBMIT=0, FILL_WAIT=1, no QUEUE2 / watch reservation. Uncheck (= -Unsafe) for aggressive mid-risk until pin rewrite.')
$form.Controls.Add($safe)

$port = New-Object Windows.Forms.CheckBox
$port.Text = 'PORT_*'; $port.Location = New-Object Drawing.Point(340, 204); $port.AutoSize = $true
$form.Controls.Add($port)

$residency = New-Object Windows.Forms.CheckBox
$residency.Text = 'Residency'; $residency.Location = New-Object Drawing.Point(410, 204); $residency.AutoSize = $true
$resTip = New-Object Windows.Forms.ToolTip
$resTip.SetToolTip($residency, 'VICTORY_RESIDENCY=1 + BAKE_UPLOAD + REBAR 2048 + LEVELS_ON_DEMAND. Helps 32 GiB hosts; critical commit halves REBAR.')
$form.Controls.Add($residency)

$rt = New-Object Windows.Forms.CheckBox
$rt.Text = 'Ray tracing'; $rt.Location = New-Object Drawing.Point(500, 204); $rt.AutoSize = $true
$rtTip = New-Object Windows.Forms.ToolTip
$rtTip.SetToolTip($rt, 'Off by default. Enables BVH_BUILDER. Device-removal / VICTORY_RAYS issues need a dump — leave unchecked for long sessions.')
$form.Controls.Add($rt)

$log = New-Object Windows.Forms.TextBox
$log.Multiline = $true; $log.ScrollBars = 'Vertical'
$log.Location = New-Object Drawing.Point(20, 238); $log.Size = New-Object Drawing.Size(570, 200)
$log.ReadOnly = $true
$form.Controls.Add($log)

function Say([string]$m) { $log.AppendText("$m`r`n") }

function Update-GameFilePanel {
    $filePanel.Controls.Clear()
    $folder = Get-VictoryGameFolder -PathOrExe $exe.Text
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
    if ($check.AllPresent -and $folder) {
        $master = Join-Path $folder $Script:VictoryGameExeName
        if ($exe.Text -ne $master) { $exe.Text = $master }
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

$run = New-Object Windows.Forms.Button
$run.Text = 'Play'; $run.Location = New-Object Drawing.Point(20, 452); $run.Width = 120
$run.Add_Click({
    if (-not (Test-Path -LiteralPath $exe.Text)) {
        [Windows.Forms.MessageBox]::Show('Select a valid game .exe (or use Find game).') | Out-Null
        return
    }
    $folder = Get-VictoryGameFolder -PathOrExe $exe.Text
    $check = Test-VictoryGameFolderFiles -Folder $folder
    if (-not $check.AllPresent) {
        $r = [Windows.Forms.MessageBox]::Show(
            'Some expected game files are missing in this folder. Play anyway?',
            'Game files',
            [Windows.Forms.MessageBoxButtons]::YesNo,
            [Windows.Forms.MessageBoxIcon]::Warning
        )
        if ($r -ne 'Yes') { return }
    }
    $args = @('-Exe', $exe.Text, '-Vendor', [string]$vendor.SelectedItem, '-Build', [string]$buildProfile.SelectedItem)
    if ($safe.Checked) { $args += '-Safe' } else { $args += '-Unsafe' }
    if ($port.Checked) { $args += '-Port' }
    if ($residency.Checked) { $args += '-Residency' }
    if ($rt.Checked) { $args += '-RayTracing' }
    Say "Starting: play-best.ps1 $($args -join ' ')"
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