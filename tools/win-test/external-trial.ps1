# Attacks Berth from a hostile external widget, on a GitHub runner, and exits 1 when a barrier does
# not hold, when a control fails, or when a check did not run (ADR 0022, docs/recette/). Never run
# it on somebody's PC: it takes the mouse, replaces the settings of the debug Berth and kills it.
#
# Usage: external-trial.ps1 -Exe <a debug berth.exe> -Dest <folder for the captures and logs>
param([Parameter(Mandatory)][string]$Exe, [Parameter(Mandatory)][string]$Dest)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { Write-Host 'only on a GitHub runner'; exit 2 }
New-Item -ItemType Directory -Force $Dest | Out-Null; $Dest = (Resolve-Path $Dest).Path; $Exe = (Resolve-Path $Exe).Path
. "$PSScriptRoot\bt.ps1" none
. "$PSScriptRoot\trial\lib.ps1"
. "$PSScriptRoot\trial\attacks.ps1"
. "$PSScriptRoot\trial\hang.ps1"
. "$PSScriptRoot\trial\install.ps1"
. "$PSScriptRoot\trial\preview.ps1"
. "$PSScriptRoot\trial\program.ps1"
. "$PSScriptRoot\trial\secret.ps1"
. "$PSScriptRoot\trial\bar.ps1"
. "$PSScriptRoot\trial\bar-program.ps1"
. "$PSScriptRoot\trial\share.ps1"
$notes = @()

# Every check there must be: one that did not run is a failure.
$names = $network + 'navigate'
$expected = @($names | ForEach-Object { "blocked-$_"; "control-$_" })
$expected += @($policy.Keys + 'navigate' | ForEach-Object { "policy-$_" })
$expected += 'blocked-settings', 'control-settings', 'blocked-tauri', 'control-tauri', 'blocked-parent', 'control-parent', 'blocked-opener', 'control-opener', 'blocked-base', 'control-base', 'blocked-webrtc', 'control-webrtc', 'blocked-everything', 'blocked-windows', 'blocked-commands', 'left-card'
$expected += 'berth-lives'
$expected += 'invoke', 'ipc', 'webview', 'protocol' | ForEach-Object { "control-command-$_" }
$expected += 'forged-menu', 'forged-hover', 'forged-press', 'control-forged-menu', 'control-forged-hover', 'control-forged-press'
$expected += 'real-right-click-120', 'real-right-click-80', 'real-right-click-button', 'calm-placed', 'calm-images', 'calm-dragged', 'calm-resized'
$expected += 'pill-calm', 'pill-hostile', 'pill-silent', 'control-pill-silent'
$expected += 'hang-card-text', 'hang-no-debugger', 'control-hang-burns', 'hang-card', 'hang-others-live', 'hang-process-gone', 'hang-quiet', 'hang-only-one'
$expected += 'hang-log', 'hang-others-answer', 'hang-berth-answers', 'reload-button', 'reload-revision', 'two-revision', 'two-reload', 'two-late-stop', 'control-two-late-stop'
$expected += 'install-settings-new', 'install-dialog-new', 'install-installed', 'install-dialog-again', 'install-cancelled', 'install-uninstalled'
$expected += $previewChecks
$expected += $programChecks
$expected += $secretChecks
$expected += $barChecks
$expected += $barProgramChecks
$expected += $shareChecks

$failures = @()
function Phase($name) {
  Note "== $name"
  try { & $name } catch {
    Note "$name stopped: $_ $($_.InvocationInfo.PositionMessage)"; $script:failures += "$name stopped: $_"
    Mouse up; try { Shot "stopped-$name" } catch { Note "no capture: $_" }; Stop-Berth
  }
}

$server = Start-Process node -ArgumentList "`"$PSScriptRoot\trial\server.mjs`"" -WindowStyle Hidden -PassThru
try {
  # What it says is not text the log can show; what it did is read back.
  try { Set-DisplayResolution -Width 1920 -Height 1080 -Force *> $null } catch { Note "resolution: $_" }
  Start-Sleep 2
  $screen = "$([W]::GetSystemMetrics(0)) x $([W]::GetSystemMetrics(1))"; Note "screen: $screen"
  if ($screen -ne '1920 x 1080') { throw 'the screen has not the size the trial needs' }
  # The runner's own terminal covers the tiles: put it down, never close it.
  (New-Object -ComObject Shell.Application).MinimizeAll(); Start-Sleep 1

  # First start: Berth writes its own settings, and the first tile, at 0,0, gives the grid.
  Start-Berth $false
  if (-not (Wait-Until { Test-Path $file } 60)) { throw 'no settings written' }
  Start-Sleep 5; Stop-Berth; $base = Settings
  Install-Widget calm; Install-Widget hostile
  Write-Settings @(, @('clock', 'small', 0, 0)); Start-Berth $false
  $origin = $null
  [void](Wait-Until { $script:origin = Windows-Of berth | Where-Object { $_.W -eq 154 -and $_.H -eq 162 } | Select-Object -First 1; $null -ne $script:origin } 60)
  Start-Sleep 3; Shot '0-first'
  if ($null -eq $origin) { Windows-Of berth | ForEach-Object { Note "window: $_" }; throw 'no tile found' }
  $origin = Windows-Of berth | Where-Object { $_.W -eq 154 -and $_.H -eq 162 } | Select-Object -First 1
  Note "first tile at $($origin.X),$($origin.Y)"; Stop-Berth

  Phase Phase-Attacks
  Phase Phase-Card
  Phase Phase-Hang
  Phase Phase-Two
  Phase Phase-Late
  Phase Phase-Install
  # (the phase before took every widget away)
  Install-Widget calm
  Phase Phase-Preview
  Phase Phase-PreviewTile
  Phase Phase-PreviewLeave
  Phase Phase-PreviewControl
  Phase Phase-Program
  Phase Phase-ProgramEnds
  Phase Phase-ProgramExe
  Phase Phase-ProgramHostile
  Phase Phase-ProgramRemoved
  Phase Phase-Secrets
  Phase Phase-SecretsGone
  Phase Phase-Bar
  Phase Phase-BarTile
  Phase Phase-BarLeave
  Phase Phase-BarProgram
  Phase Phase-BarPrograms
  Phase Phase-Share
} catch {
  Note "stopped: $_ $($_.InvocationInfo.PositionMessage)"; $failures += "stopped: $_"
} finally {
  Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue
  Clear-Safe
  if (Test-Path $log) { Copy-Item $log $Dest }
  # What Windows says of a Berth that crashed.
  Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Application Error' } -ErrorAction SilentlyContinue | Where-Object Message -match 'berth' | ForEach-Object { Note "crash: $($_.Message)" }
}

$failures += @($checks.Keys | Where-Object { -not $checks[$_].ok } | ForEach-Object { "$_ : $($checks[$_].detail)" })
$missing = @($expected | Where-Object { -not $checks.Contains($_) })
if ($missing.Count -gt 0) { $failures += "$($missing.Count) checks did not run: $($missing -join ', ')" }
Note "== $($checks.Count) checks, $($failures.Count) failures"
$failures | ForEach-Object { Note "FAIL $_" }
$notes | Set-Content "$Dest\notes.txt" -Encoding UTF8
if ($failures.Count -gt 0) { exit 1 }
exit 0
