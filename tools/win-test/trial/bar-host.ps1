# Lot 4 of the widget surfaces, task 1: what WebView2 does with a view in a window never shown.
#
#   cargo build -p berth --example bar_host
#   .\tools\win-test\trial\bar-host.ps1 -Exe target\debug\examples\bar_host.exe -Dest trial-bar-host
#
# About 18 minutes. With -Memory, under 3 minutes: only the memory, then the memory once WebView2 is
# asked for less (MemoryUsageTargetLevel Low). -Views 3 puts three widgets in the window instead of
# one, each from its own address. Runs a program of its own, not Berth: no window, no mouse, no network, nothing
# of Berth's settings. Everything it writes is in -Dest, which must not exist yet. A computer that
# sleeps meanwhile spoils the numbers.
param(
  [Parameter(Mandatory)] [string] $Exe,
  [Parameter(Mandatory)] [string] $Dest,
  [int] $Minutes = 12,
  [ValidateRange(1, 3)] [int] $Views = 1,
  [switch] $Memory
)
$ErrorActionPreference = 'Stop'
if (Test-Path $Dest) { throw "$Dest already exists" }
$Dest = (New-Item -ItemType Directory $Dest).FullName
$notesFile = Join-Path $Dest 'notes.jsonl'

# Cargo gives its examples no manifest, and Tauri needs the version 6 of the common controls: Windows
# reads this one beside a program that has none.
$run = Join-Path $Dest 'bar_host.exe'
Copy-Item $Exe $run
@'
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
</assembly>
'@ | Set-Content -Encoding ascii "$run.manifest"

function Now { [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() }
function Notes { if (Test-Path $notesFile) { Get-Content -Encoding utf8 $notesFile | ForEach-Object { $_ | ConvertFrom-Json } } }

# The trial and what it started, by their parents: never another program's WebView2. A parent's
# number may be used again, so a child has to be younger.
function Tree($root) {
  $all = @(Get-CimInstance Win32_Process)
  $found = @($all | Where-Object { $_.ProcessId -eq $root })
  for ($i = 0; $i -lt $found.Count; $i++) {
    $parent = $found[$i]
    $found += @($all | Where-Object { $_.ParentProcessId -eq $parent.ProcessId -and $_.ProcessId -ne $parent.ProcessId -and $_.CreationDate -ge $parent.CreationDate })
  }
  $found
}

$process = Start-Process $run -ArgumentList "`"$Dest`"", $Minutes, $Views, $(if ($Memory) { 'memory' } else { 'all' }) -PassThru
$null = $process.Handle   # kept open, for the exit code
$deadline = (Get-Date).AddMinutes($(if ($Memory) { 8 } else { $Minutes + 12 }))
$samples = @()
while (-not $process.HasExited -and (Get-Date) -lt $deadline) {
  $tree = @(Tree $process.Id)
  $web = @($tree | Where-Object { $_.Name -eq 'msedgewebview2.exe' })
  # PrivatePageCount is in bytes, whatever its name says.
  $bytes = ($web | Measure-Object PrivatePageCount -Sum).Sum
  $samples += [pscustomobject]@{ at = Now; processes = $web.Count; mib = [math]::Round($bytes / 1MB, 1) }
  Start-Sleep 5
}
$late = -not $process.HasExited
if ($late) { Tree $process.Id | Sort-Object CreationDate -Descending | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue } }
$samples | ConvertTo-Json | Set-Content -Encoding utf8 (Join-Path $Dest 'memory.json')

$notes = @(Notes)
$lines = @()
function Say($text) { $script:lines += $text; Write-Host $text }
function Of($what) { $notes | Where-Object { $_.what -eq $what } | Select-Object -Last 1 }
function Memory($sample) {
  $mark = $notes | Where-Object { $_.what -eq 'memory' -and $_.sample -eq $sample } | Select-Object -Last 1
  if (-not $mark) { return $null }
  $in = @($samples | Where-Object { $_.at -ge $mark.at -and $_.at -le $mark.at + $mark.ms })
  if ($in.Count -eq 0) { return $null }
  [pscustomobject]@{ mib = [math]::Round(($in | Measure-Object mib -Average).Average, 1); processes = $in[-1].processes }
}

Say "WebView2 $((Of 'start').webview2), Windows $([Environment]::OSVersion.Version), $(if ($Memory) { 'memory only' } else { "$Minutes minutes" }), views: $Views"
if ($late) { Say 'FAILED: it did not end in time, and was stopped' }
elseif ($process.ExitCode -ne 0) { Say "FAILED: exit $($process.ExitCode), $((Of 'end').error)" }
$window = Of 'window'
if ($window) { Say "the frame ran $($window.loadedInMs) ms after its window was asked for; a window was visible: $($window.visible)" }
foreach ($what in $(if (-not $Memory) { 'ticks', 'rust-pings', 'low-memory', 'frozen', 'stopped' })) {
  $note = Of $what
  if (-not $note) { Say "$what`: nothing"; continue }
  foreach ($who in 'page', 'host', 'view') {
    $seen = $note.$who
    if (-not $seen) { Say "$what, $who`: no answer"; continue }
    Say "$what, $who`: $($seen.ticks) ticks in $($seen.seconds) s, longest wait $($seen.longest) ms, $($seen.late) over 2 s, state $($seen.states -join ' then ')"
    if ($what -in 'ticks', 'low-memory') { Say "    longest of each minute: $($seen.minutes -join ' ')" }
  }
  Say "    pings of the host: $($note.pings.answered) of $($note.pings.sent), slowest $($note.pings.slowest) ms"
  if ($what -eq 'rust-pings') { Say "    pings from Rust: $($note.rust.received) received, $($note.rust.answered) answered, $($note.rust.latest) ms late at most, slowest answer $($note.rust.slowest) ms" }
}
$stop = Of 'stop'
if ($stop) { Say "stop_frame_process: $($stop.gone) gone, $($stop.spared) spared, failures: $($stop.failures -join ', ')" }
$before = Memory 'before'; $after = Memory 'after'; $low = Memory 'low'
if ($before -and $after) {
  Say "private memory of WebView2: $($before.mib) MiB in $($before.processes) processes before, $($after.mib) MiB in $($after.processes) after: $([math]::Round($after.mib - $before.mib, 1)) MiB for the hidden window and its views: $Views"
}
if ($before -and $low) {
  Say "with less memory asked for: $($low.mib) MiB in $($low.processes) processes: $([math]::Round($low.mib - $before.mib, 1)) MiB for the hidden window and its views: $Views"
}
$refused = Of 'no-low-memory'
if ($refused) { Say "less memory could not be asked for: $($refused.error)" }
$ticks = Of 'ticks'
if ($ticks -and $ticks.view) {
  $longest = ($ticks.page.longest, $ticks.host.longest, $ticks.view.longest | Measure-Object -Maximum).Maximum
  Say $(if ($longest -le 2000) { 'VERDICT: the timers hold, the pings stay in the page' } else { 'VERDICT: the timers are slowed down, the pings come from Rust' })
}
$lines | Set-Content -Encoding utf8 (Join-Path $Dest 'result.txt')
if ($late -or $process.ExitCode -ne 0) { exit 1 }
