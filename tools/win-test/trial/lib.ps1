# What the phases of external-trial.ps1 share: Berth, its windows, the mouse, the screen, its
# pages, its processes, and the list of checks. ASCII only: Windows PowerShell reads a file without
# a byte order mark as ANSI.
Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @"
using System; using System.Runtime.InteropServices;
public static class T {
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int x, y; }
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] public static extern IntPtr GetAncestor(IntPtr h, uint f);
  [DllImport("user32.dll")] public static extern IntPtr GetWindow(IntPtr h, uint c);
  public static IntPtr RootAt(int x, int y) { POINT p; p.x = x; p.y = y; return GetAncestor(WindowFromPoint(p), 2); }
}
"@

$file = "$env:APPDATA\Berth-dev\settings.json"
$log = "$env:LOCALAPPDATA\Berth-dev\run\berth.log"
$widgets = "$env:APPDATA\Berth-dev\widgets"
$port = 9222
# The magenta of the hostile view, and its other revisions.
$colours = 'ff00ff', 'ff8000', '8000ff', 'ff0080'

# --- checks

$checks = [ordered]@{}; $starts = 0
function Note($text) { Write-Host $text; $script:notes += "$text" }
function Check($id, $ok, $detail) {
  # Said twice, a check holds only if it held each time.
  if ($checks.Contains($id) -and -not $checks[$id].ok) { $ok = $false; $detail = "$($checks[$id].detail) | $detail" }
  $checks[$id] = [pscustomobject]@{ ok = [bool]$ok; detail = "$detail" }
  $word = 'FAIL'; if ($ok) { $word = 'ok' }
  Note "[$word] $id : $detail"
}
function Wait-Until([scriptblock]$what, $seconds) {
  $end = (Get-Date).AddSeconds($seconds)
  while ((Get-Date) -lt $end) { if (& $what) { return $true }; Start-Sleep -Milliseconds 100 }
  return $false
}

# --- the screen

function Shot($name) {
  $w = [W]::GetSystemMetrics(0); $h = [W]::GetSystemMetrics(1)
  $b = New-Object System.Drawing.Bitmap $w, $h; $g = [System.Drawing.Graphics]::FromImage($b)
  $g.CopyFromScreen(0, 0, 0, 0, $b.Size); $b.Save("$Dest\$name.png"); $g.Dispose(); $b.Dispose()
}
function Pixel($x, $y) {
  $b = New-Object System.Drawing.Bitmap 1, 1; $g = [System.Drawing.Graphics]::FromImage($b)
  $g.CopyFromScreen($x, $y, 0, 0, $b.Size); $c = $b.GetPixel(0, 0); $g.Dispose(); $b.Dispose()
  '{0:x2}{1:x2}{2:x2}' -f $c.R, $c.G, $c.B
}

# --- the mouse

function MoveTo($x, $y) { [void][W]::SetCursorPos($x, $y); [W]::mouse_event(1, 1, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 150 }
function Mouse($what) { $flags = @{ down = 2; up = 4; rdown = 8; rup = 16 }; [W]::mouse_event($flags[$what], 0, 0, 0, [UIntPtr]::Zero) }
function Click($x, $y) { MoveTo $x $y; Mouse down; Start-Sleep -Milliseconds 80; Mouse up }
function RightClick($x, $y, $held = 80) { MoveTo $x $y; Mouse rdown; Start-Sleep -Milliseconds $held; Mouse rup }
function Glide($x1, $y1, $x2, $y2) {
  for ($i = 1; $i -le 20; $i++) { [void][W]::SetCursorPos([int]($x1 + ($x2 - $x1) * $i / 20), [int]($y1 + ($y2 - $y1) * $i / 20)); Start-Sleep -Milliseconds 25 }
}
function Drag($x1, $y1, $x2, $y2) {
  MoveTo $x1 $y1; Mouse down; Start-Sleep -Milliseconds 300; Glide $x1 $y1 $x2 $y2
  Start-Sleep -Milliseconds 300; Mouse up; Start-Sleep -Milliseconds 1500
}
# Where nothing of Berth is.
function Away { MoveTo 1500 800 }

# --- Berth's windows

function Windows-Of($names) {
  $ids = [uint32[]]@(Get-Process -Name $names -ErrorAction SilentlyContinue | ForEach-Object Id)
  if ($ids.Count -eq 0) { return }
  [W]::List($ids) | ForEach-Object {
    if ($_ -match '(0x[0-9a-f]+) pid \d+ \[(-?\d+),(-?\d+) (\d+)x(\d+)\].*vis=True.*classe=(.*?) titre=(.*)$') {
      [pscustomobject]@{ Handle = $matches[1]; X = [int]$matches[2]; Y = [int]$matches[3]; W = [int]$matches[4]; H = [int]$matches[5]; Class = $matches[6]; Title = $matches[7] }
    }
  }
}
function Handle-Of($window) { [IntPtr][Convert]::ToInt64($window.Handle, 16) }
# The windows shown since Berth was ready: a menu, the size pill, the gallery...
function Extras { @(Windows-Of berth | Where-Object { $rested -notcontains $_.Handle }) }
# (the pill is a bar of about 40 px, no menu is that low)
function Pill-Shown { @(Extras | Where-Object { $_.H -lt 80 }).Count -gt 0 }
function Menu-Shown { @(Extras | Where-Object { $_.H -ge 80 }).Count -gt 0 }
function Close-Menu { Key @(0x1B); [void](Wait-Until { -not (Menu-Shown) } 4) }

# The corner of the card at a cell, from the first tile's window. A card's window has 6 px on its
# left, 2 above; a cell is 156 x 164 at 100 %.
function Card($col, $row) { [pscustomobject]@{ X = $origin.X + 6 + 156 * $col; Y = $origin.Y + 2 + 164 * $row } }
function Shows($col, $row, $colour) { $c = Card $col $row; (Pixel ($c.X + 150) ($c.Y + 200)) -eq $colour }
function Hostile-Button($col, $row, $name) {
  $c = Card $col $row; $i = [array]::IndexOf(@('attack', 'hang', 'leave', 'neutral'), $name)
  [pscustomobject]@{ X = $c.X + 12 + 31 + 70 * $i; Y = $c.Y + 295 }
}
function Push($col, $row, $name) { $b = Hostile-Button $col $row $name; Click $b.X $b.Y }
# Whether the hostile view at a cell answers: its neutral button changes its colour.
function Answers($col, $row) {
  $b = Hostile-Button $col $row 'neutral'; Away; $before = Pixel ($b.X - 26) $b.Y
  Click $b.X $b.Y; Away
  Wait-Until { (Pixel ($b.X - 26) $b.Y) -ne $before } 3
}
# Whether the calm widget at a cell lives and answers.
function Calm-Beats($col, $row) { $c = Card $col $row; $first = Pixel ($c.X + 40) ($c.Y + 40); Wait-Until { (Pixel ($c.X + 40) ($c.Y + 40)) -ne $first } 3 }
function Calm-Answers($col, $row) {
  $c = Card $col $row; $first = Pixel ($c.X + 100) ($c.Y + 40); Click ($c.X + 100) ($c.Y + 40)
  Wait-Until { (Pixel ($c.X + 100) ($c.Y + 40)) -ne $first } 3
}

# --- Berth

function Settings { Get-Content $file -Raw -Encoding UTF8 | ConvertFrom-Json }
function Tile-Of($id) { (Settings).instances | Where-Object id -eq $id }
function Cell($id) { $i = Tile-Of $id; "$($i.cell.col),$($i.cell.row)" }
# `$tiles`: kind, size, column, row; their ids are 1, 2...
function Write-Settings($tiles) {
  $s = $base | ConvertTo-Json -Depth 20 | ConvertFrom-Json; $script:nth = 0
  $s.instances = @($tiles | ForEach-Object {
      $script:nth++
      [pscustomobject]@{ id = $script:nth; kind = $_[0]; size = $_[1]; monitor = $base.instances[0].monitor; cell = [pscustomobject]@{ col = $_[2]; row = $_[3] } }
    })
  $s.nextId = $script:nth + 1; $s.widgetPct = 100; $s.theme = 'dark'; $s.motion = 'none'
  $s.transparency = [pscustomobject]@{ mode = 'together'; all = 0; topbar = 0; widgets = 0; dock = 0; windows = 0 }
  [IO.File]::WriteAllText($file, ($s | ConvertTo-Json -Depth 20))
}
function Install-Widget($name) { Remove-Item "$widgets\$name" -Recurse -Force -ErrorAction SilentlyContinue; New-Item -ItemType Directory -Force $widgets | Out-Null; Copy-Item "$PSScriptRoot\..\$name" $widgets -Recurse }
# A new revision of the hostile widget, which shows `$colour`, written while Berth runs.
function Repair($colour) {
  $text = [IO.File]::ReadAllText("$PSScriptRoot\..\hostile\view.js") -replace 'const COLOR = "#[0-9a-f]+"', "const COLOR = `"#$colour`""
  [IO.File]::WriteAllText("$widgets\hostile\view.js", $text)
}
function Stop-Berth {
  Get-Process berth -ErrorAction SilentlyContinue | Stop-Process -Force
  [void](Wait-Until { -not (Get-Process berth, msedgewebview2 -ErrorAction SilentlyContinue) } 10); Start-Sleep 1
}
# With `$debug`, WebView2 is told to answer the trial (cdp.mjs), and that the server on 127.0.0.1 is
# a public address, by the policy of the machine: Berth runs as administrator here, where WebView2
# does not read WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS. The public address: Chromium itself keeps public pages from the machine they run on, which would
# stop the attacks, and their controls, before Berth's own barriers.
$argumentsKey = 'HKLM:\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
function Start-Berth([bool]$debug) {
  Remove-Item $argumentsKey -Force -ErrorAction SilentlyContinue
  if ($debug) {
    [void](New-Item $argumentsKey -Force)
    [void](New-ItemProperty $argumentsKey -Name 'berth.exe' -Value "--remote-debugging-port=$port --remote-allow-origins=* --ip-address-space-overrides=127.0.0.1:9333=public")
  }
  $script:starts++
  $script:berth = Start-Process $Exe -PassThru -WindowStyle Hidden -RedirectStandardError "$Dest\stderr-$starts.txt" -RedirectStandardOutput "$Dest\stdout-$starts.txt"
}
# Berth must live until the trial ends it: a crash of its own is worse than the attack.
function Still-Alive($when) { $script:berth.Refresh(); Check 'berth-lives' (-not $script:berth.HasExited) $when }
# Waits until every tile of the hostile and calm widgets shows, then takes note of the windows.
function Await-Tiles($tiles) {
  $shown = Wait-Until {
    foreach ($t in $tiles) {
      if ($t[0] -eq 'hostile' -and -not ($colours | Where-Object { Shows $t[2] $t[3] $_ })) { return $false }
      if ($t[0] -eq 'calm') { $c = Card $t[2] $t[3]; if ('00ff00', '0000ff' -notcontains (Pixel ($c.X + 40) ($c.Y + 40))) { return $false } }
    }
    $true
  } 60
  Start-Sleep 4; Close-Dialogs
  $script:rested = @(Windows-Of berth | ForEach-Object Handle)
  if (-not $shown) { throw 'the tiles did not show' }
}
# The dialogs of the runner's Windows lie over the tiles, come late, and one opens another.
function Close-Dialogs {
  for ($i = 0; $i -lt 5; $i++) {
    $dialogs = @(Windows-Of @(Get-Process | Where-Object Name -ne 'berth' | ForEach-Object Name) | Where-Object Class -eq '#32770')
    if ($dialogs.Count -eq 0) { return }
    foreach ($d in $dialogs) { Note "dialog closed: $($d.Title)"; [void][W]::PostMessageW((Handle-Of $d), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
    Start-Sleep 2
  }
}
function Log-Lines($pattern) { @(Get-Content $log -Encoding UTF8 -ErrorAction SilentlyContinue | Where-Object { $_ -match $pattern }) }

# --- its pages, where debugging is on

$hostilePage = 'hostile-widget\.localhost/$'
function Cdp { $out = & node "$PSScriptRoot\cdp.mjs" @args; if ($LASTEXITCODE -ne 0) { throw "cdp $args" }; ($out | Out-String) | ConvertFrom-Json }
function Eval($page, $code) { $env:CDP_EXPR = $code; Cdp eval $page }
function Reached { @(Invoke-RestMethod 'http://127.0.0.1:9333/__log' | ForEach-Object { $_ }) }
# Clicks, with the mouse, the last button of a page that says `$text`.
function Click-Text($page, $text) {
  [void](Cdp wait $page); $script:at = $null
  [void](Wait-Until { $script:at = Cdp rect $page $text; $null -ne $script:at } 20)
  if ($null -eq $at) { throw "no button $text in $page" }
  Start-Sleep -Milliseconds 400; $script:at = Cdp rect $page $text; Click $at.x $at.y
}

# --- the processes of the views

function Renderers {
  $all = @{}
  Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -match '--type=renderer' } | ForEach-Object {
    $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
    if ($p) { $all["$($_.ProcessId)"] = $p.TotalProcessorTime.TotalSeconds }
  }
  $all
}
# The processor time each renderer uses over `$seconds`, the greediest first.
function Usage($seconds) {
  $before = Renderers; $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep $seconds; $after = Renderers; $real = $clock.Elapsed.TotalSeconds
  @($after.Keys | ForEach-Object { $old = 0; if ($before.ContainsKey($_)) { $old = $before[$_] }; [pscustomobject]@{ Id = $_; Core = [math]::Round(($after[$_] - $old) / $real, 2) } } | Sort-Object Core -Descending)
}
