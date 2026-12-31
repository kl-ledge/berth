# The windows that share a renderer (ADR 0025): how many there are, and how they come back when it
# ends, freezes, or fails too often.

$shareChecks = 'share-one', 'share-back', 'share-frozen', 'share-apart'
$shared = @(@('clock', 'small', 0, 0), @('calm', 'large', 0, 1), @('network', 'small', 4, 0))

# The renderer of Berth's own pages: the calm widget's has a page of its own and less in it.
function Shared-Renderer {
  Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -match '--type=renderer' } |
    Sort-Object { -(Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue).PrivateMemorySize64 } | Select-Object -First 1
}
# Whether every page of Berth on the screen has drawn, asked to the pages themselves.
function All-Drawn {
  foreach ($page in 'view=bar&', 'view=dock&', 'view=widget&id=1', 'view=widget&id=2', 'view=widget&id=3') {
    try { if ((Eval $page "document.getElementById('root')?.childElementCount ?? 0") -lt 1) { return $false } } catch { return $false }
  }
  $true
}
# Does `$harm`, waits for a new line `$line` in the log, then for every page. The seconds it took.
function Comes-Back([scriptblock]$harm, $line, $within) {
  $lines = @(Log-Lines $line).Count; $clock = [Diagnostics.Stopwatch]::StartNew(); & $harm
  $said = Wait-Until { @(Log-Lines $line).Count -gt $lines } $within
  $drawn = Wait-Until { All-Drawn } $within; $after = [math]::Round($clock.Elapsed.TotalSeconds, 1)
  [pscustomobject]@{ Ok = $said -and $drawn -and (Calm-Beats 0 1); After = $after }
}

function Phase-Share {
  Install-Widget calm; Write-Settings $shared; Start-Berth $true; Await-Tiles $shared
  $count = (Renderers).Count
  Check 'share-one' ($count -eq 3) "$count renderers: Berth's pages, the calm widget's tile and its view"

  $end = { Stop-Process -Id (Shared-Renderer).ProcessId -Force }
  $back = Comes-Back $end 'windows: \d+ brought back' 10; Shot '9-share-back'
  Check 'share-back' ($back.Ok -and $back.After -lt 5) "every page after $($back.After) s; $((Renderers).Count) renderers"
  Still-Alive 'after its renderer ended'

  $freeze = { [void](Eval 'view=bar&' "setTimeout(() => { for (;;); }, 50); 1") }
  $back = Comes-Back $freeze 'windows: \d+ brought back' 20; Shot '9-share-frozen'
  Check 'share-frozen' ($back.Ok -and $back.After -lt 15) "every page after $($back.After) s; $(@(Log-Lines 'frozen process ended')[-1])"

  # The third failure: Berth starts again, each window with its own.
  $back = Comes-Back $end 'windows: a renderer each' 20; Shot '9-share-apart'; $count = (Renderers).Count
  Check 'share-apart' ($back.Ok -and $count -ge 5) "every page after $($back.After) s; $count renderers"
  Stop-Berth
}
