# Phase 8, with debugging: the programs of widgets that are in the top bar without any tile (ADR 0022).
# First the example, from the agreement to the end of its program; then three widgets that each run one:
# whose data goes where, what the menu may ask, and what three lines a second cost.

$counters = 'compteur-a', 'compteur-b', 'compteur-c'
$barProgramChecks = 'bar-program-waits', 'bar-program-line', 'bar-program-action', 'bar-program-out', 'control-bar-program-killed', 'bar-program-killed'
$barProgramChecks += 'bar-program-runs', 'bar-program-cost', 'bar-program-own', 'bar-program-menu', 'bar-program-refused', 'bar-program-error', 'bar-program-withdrawn', 'bar-program-goes-on'

# Puts `$kinds` in the bar, in the settings written just before.
function Bar-In-Settings($kinds) {
  $s = Settings; $s | Add-Member barWidgets @($kinds) -Force; $s | Add-Member external ([pscustomobject]@{}) -Force
  [IO.File]::WriteAllText($file, ($s | ConvertTo-Json -Depth 20))
}
function No-Widgets { Remove-Item $widgets -Recurse -Force -ErrorAction SilentlyContinue; [void](New-Item -ItemType Directory -Force $widgets) }
function Frames-Of($id) { @(Cdp list | ForEach-Object { $_ } | Where-Object { $_.url -match "$id-widget\.localhost/" }).Count }
# Agrees, as the question of the settings does, to what the widget asks now.
function Agree-To($id) {
  Eval 'view=settings' "(async () => { const ask = window.__TAURI_INTERNALS__.invoke; const all = (await ask('get_snapshot')).external; await ask('external_allow', { widget: '$id', seen: all.find((one) => one.id === '$id').access }); return 'answered'; })()"
}

# --- the example

function Phase-BarProgram {
  No-Widgets; Install-Example
  # What Berth writes to it is copied to its error output, which goes to the widget's log.
  $script = "$widgets\disque\disque.ps1"; $was = [IO.File]::ReadAllText($script); $line = "if (`$message.type -ne 'action') { continue }"
  $now = $was.Replace($line, "$line`n  [Console]::Error.WriteLine(`"heard `" + (`$message | ConvertTo-Json -Compress))")
  if ($now -eq $was) { throw 'the example changed: its action cannot be heard' }
  [IO.File]::WriteAllText($script, $now)
  Write-Settings @(); Bar-In-Settings 'disque'; Start-Berth $true; [void](Cdp wait $barPage); Open-List
  $named = Says 'Disques' 'Disques' 30; Start-Sleep 8
  $menu = Opens '^Disques' 'Autoriser'; Close-Panel; $running = @(Programs-Of 'widget-run\\')
  Check 'bar-program-waits' ($named -and $menu -and (State-Of disque) -eq 'waiting' -and (Line-Of 'Disques') -eq 'Disques' -and $running.Count -eq 0 -and -not (Host-There) -and (Frames-Of disque) -eq 0) "without an agreement: $(State-Of disque), the bar says '$(Line-Of 'Disques')', its menu asks for one $menu, running: $(Said $running), hidden window $(Host-There), frames $(Frames-Of disque)"

  [void](Agree-To disque); $shown = Wait-Until { (Line-Of 'Disques') -match 'C:.*\d.*Go' } 40; Shot '8-line'
  $tiles = Eval $barPage "window.__TAURI_INTERNALS__.invoke('get_snapshot').then((s) => s.tiles.length)"
  Check 'bar-program-line' ($shown -and @(Programs-Of 'widget-run\\disque').Count -gt 0 -and "$tiles" -eq '0') "with $tiles tiles the bar says '$(Line-Of 'Disques')'"
  Click-Text $barPage '^C:.*Go'; Click-Text 'view=panel' '^Mesurer maintenant$'
  $heard = { @(Get-Content "$kept\widget-logs\disque.log" -ErrorAction SilentlyContinue | Where-Object { $_ -match 'heard ' }) }
  [void](Wait-Until { @(& $heard).Count -gt 0 } 10); $said = @(& $heard)
  Check 'bar-program-action' (@($said).Count -eq 1 -and $said -match '"name":"measure"' -and $said -match '"from":"bar"') "the program heard: $said"

  [void](Set-Bar @()); $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep 6; $still = @(Programs-Of 'widget-run\\').Count
  $gone = None-Left 'widget-run\\' 14
  Check 'bar-program-out' ($still -gt 0 -and $gone) "6 s after it left the bar: $still running; gone $gone after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
  [void](Set-Bar @('disque')); $back = Wait-Until { (Line-Of 'Disques') -match 'C:.*\d.*Go' } 40; $had = @(Programs-Of 'widget-run\\').Count
  Check 'control-bar-program-killed' ($back -and $had -gt 0) "back in the bar $back, running: $had"
  & taskkill /F /IM berth.exe | Out-Null
  $gone = None-Left 'widget-run\\' 2; Check 'bar-program-killed' $gone "2 s after: $(Said (Programs-Of 'widget-run\\'))"
  Stop-Berth
}

# --- three at once

function Install-Counter($id) {
  Copy-Item "$PSScriptRoot\..\bar-program" "$widgets\$id" -Recurse
  $path = "$widgets\$id\widget.json"; $manifest = [IO.File]::ReadAllText($path) | ConvertFrom-Json
  $manifest.id = $id; $manifest.name = Named $id; [IO.File]::WriteAllText($path, ($manifest | ConvertTo-Json -Depth 10))
}
function Named($id) { "Compteur $($id[-1])" }
# What the bar says of a counter: who, how far, how often it was asked, and what last.
function Counted($id) {
  if ((Line-Of (Named $id)) -match '^(\S+) (\d+) (\d+) (.*)$') { [pscustomobject]@{ Who = $Matches[1]; N = [int]$Matches[2]; Asked = [int]$Matches[3]; Last = $Matches[4] } }
  else { [pscustomobject]@{ Who = ''; N = -1; Asked = -1; Last = '' } }
}
function Counts { ($counters | ForEach-Object { "$_ $((Counted $_).N)" }) -join ', ' }
# What Berth, its views and the programs use over `$seconds`, in a core each, and what they weigh then, in MiB.
function Cost($seconds) {
  $read = { $all = @{}; foreach ($name in 'berth', 'msedgewebview2') { Get-Process $name -ErrorAction SilentlyContinue | ForEach-Object { $all["$name $($_.Id)"] = $_.TotalProcessorTime.TotalSeconds } }; $all }
  $before = & $read; $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep $seconds; $after = & $read; $took = $clock.Elapsed.TotalSeconds
  $used = { param($name) $sum = 0; foreach ($key in $after.Keys) { if ($key -like "$name *") { $sum += $after[$key]; if ($before.ContainsKey($key)) { $sum -= $before[$key] } } }; [math]::Round($sum / $took, 3) }
  "Berth $(& $used 'berth') of a core and $(Berth-Memory) MiB, its pages $(& $used 'msedgewebview2') and $(Views-Memory) MiB"
}

function Phase-BarPrograms {
  No-Widgets; foreach ($id in $counters) { Install-Counter $id }
  Allow-In-Settings @() @($counters | ForEach-Object { , @($_, 'compteur.ps1') }); Bar-In-Settings $counters
  Start-Berth $true; [void](Cdp wait $barPage); Open-List
  $all = Wait-Until { @($counters | Where-Object { (Counted $_).Who -ne $_ }).Count -eq 0 } 60; Shot '8-three'
  Check 'bar-program-runs' ($all -and (Hosts) -eq 1) "the bar says: $(($counters | ForEach-Object { Line-Of (Named $_) }) -join ' / '); hidden pages: $(Hosts)"

  # At rest, then each line changes every second. No limit yet: the first runs tell what is usual.
  Close-Settings; Start-Sleep 10; $calm = Cost 30; $still = Counts
  foreach ($id in $counters) { Set-Word $id 'vite' }
  Start-Sleep 3; $first = @($counters | ForEach-Object { (Counted $_).N }); $fast = Cost 30; $last = @($counters | ForEach-Object { (Counted $_).N })
  $grew = @(0..2 | ForEach-Object { $last[$_] - $first[$_] })
  Check 'bar-program-cost' ($still -eq 'compteur-a 0, compteur-b 0, compteur-c 0' -and @($grew | Where-Object { $_ -lt 20 }).Count -eq 0) "three lines at rest: $calm; three that change every second: $fast; they counted $($grew -join ', ') in 30 s, and at rest: $still"
  $seen = @($counters | ForEach-Object { [string](Eval (View-Of $_) "[...seen].join(' ')") })
  Check 'bar-program-own' (($seen -join ', ') -ceq ($counters -join ', ')) "each view was given the data of: $($seen -join ', ')"

  Click-Text $barPage '^compteur-a '; Click-Text 'view=panel' '^Compter$'
  $done = Wait-Until { (Counted 'compteur-a').Last -ceq 'count bar compteur-a' } 10; $others = @('compteur-b', 'compteur-c' | ForEach-Object { (Counted $_).Asked })
  Check 'bar-program-menu' ($done -and (Counted 'compteur-a').Asked -eq 1 -and ($others -join ' ') -eq '0 0') "a says '$((Counted 'compteur-a').Last)', the others were asked $($others -join ' and ') times"
  $tries = "'count', payload: { de: 'autre' }", "'count', payload: null", "'blocked', payload: null", "'erase', payload: null"
  $said = @($tries | ForEach-Object { [string](Call 'view=panel' 'external_bar_action' "{ widget: 'compteur-a', action: $_ }") }); Start-Sleep 3; $asked = (Counted 'compteur-a').Asked
  Check 'bar-program-refused' (@($said | Where-Object { $_ -like 'refused Cette action*' }).Count -eq 4 -and $asked -eq 1) "$($said -join ' / '); the program was asked $asked time"
  Click-Text $barPage '^compteur-a '; Click-Text 'view=panel' '^Rater$'; [void](Wait-Until { @(Own-Log 'compteur-a').Count -gt 0 } 15)
  $own = @(Own-Log 'compteur-a'); $asked = Wait-Until { (Counted 'compteur-a').Asked -eq 2 } 10
  $told = $own.Count -eq 1 -and $own[0] -match ' barre : .*fail.* : Non\.$' -and $own[0] -notmatch 'charge'
  Check 'bar-program-error' ($told -and $asked) "asked twice: $asked; its log: $($own -join ' / ')"

  # One agreement is withdrawn: nothing of it is left, and the two others go on.
  $out = Call 'view=settings' 'external_forbid' "{ widget: 'compteur-b' }"
  $named = Says (Named 'compteur-b') (Named 'compteur-b') 10; $gone = None-Left 'widget-run\\compteur-b' 5; $left = Wait-Until { (Frames-Of 'compteur-b') -eq 0 } 15
  $its = Call $hostPage 'external_bar_data' "{ widget: 'compteur-b' }"; $other = Call $hostPage 'external_bar_data' "{ widget: 'compteur-a' }"
  Check 'bar-program-withdrawn' ($out -like 'answered*' -and $named -and $gone -and $left -and $its -eq 'answered null' -and $other -like 'answered {*') "the bar says '$(Line-Of (Named 'compteur-b'))' ($(State-Of 'compteur-b')), program gone $gone, frame gone $left, its data: $its, another's: $other"
  $n = (Counted 'compteur-a').N, (Counted 'compteur-c').N; Start-Sleep 5; $now = (Counted 'compteur-a').N, (Counted 'compteur-c').N; Shot '8-withdrawn'
  Check 'bar-program-goes-on' ($n[0] -ge 0 -and $n[1] -ge 0 -and $now[0] -gt $n[0] -and $now[1] -gt $n[1]) "the others went from $($n -join ' and ') to $($now -join ' and ')"
  Still-Alive 'after three programs in the bar'; Stop-Berth
}
