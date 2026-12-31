# Phase 5, with debugging: the programs of widgets (ADR 0022). Nothing starts without an agreement;
# with it, the example works; nothing of a program outlives Berth, a change or an uninstall; one that
# floods, never reads and starts a child that flees costs Berth neither its memory nor its time.

$kept = Split-Path (Split-Path $log)
$disk = 'view=widget&id=2 >> disque-widget\.localhost/$'
$programTiles = @(@('clock', 'small', 0, 0), @('disque', 'large', 0, 1))

$programChecks = 'program-waits', 'program-waits-card', 'program-asked', 'program-data', 'program-action', 'program-changed', 'program-changed-back'
$programChecks += 'program-killed', 'control-program-killed', 'program-quit', 'program-exe-replaced', 'program-exe-new'
$programChecks += 'program-flood-child', 'program-flood-data', 'program-flood-memory', 'program-flood-views', 'program-flood-clock', 'program-flood-log', 'program-flood-deaf', 'program-flood-gone', 'program-uninstalled'

# --- what runs, and what is kept

# The processes that a widget's program is or started, by their command lines.
# Always as `@(Programs-Of ...)`: PowerShell 5.1 unrolls the list, and one process has no `Count`.
function Programs-Of($mark) { @(Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID -and $_.CommandLine -match $mark }) }
function Said($found) { ($found | ForEach-Object { "$($_.ProcessId) $($_.Name)" }) -join ', ' }
function None-Left($mark, $seconds) { Wait-Until { @(Programs-Of $mark).Count -eq 0 } $seconds }
function Text-Of($page) { try { [string](Eval $page 'document.body.innerText') } catch { '' } }
function Shows-Text($page, $pattern, $seconds) { Wait-Until { (Text-Of $page) -match $pattern } $seconds }
function Call($page, $command, $with) { Eval $page "window.__TAURI_INTERNALS__.invoke('$command', $with).then((v) => 'answered ' + JSON.stringify(v), (e) => 'refused ' + e)" }

# Writes settings where `$who` (kind, program, and what its settings ask, if anything) were allowed,
# in the version installed now, as the question leaves them.
function Allow-In-Settings($tiles, $who) {
  Write-Settings $tiles; $s = Settings; $given = [pscustomobject]@{}
  foreach ($one in $who) {
    $version = ([IO.File]::ReadAllText("$widgets\$($one[0])\widget.json") | ConvertFrom-Json).version
    $given | Add-Member $one[0] ([pscustomobject]@{ program = $one[1]; settings = @($one[2] | Where-Object { $_ }); version = $version; confirmed = $true })
  }
  $s | Add-Member externalAccess $given -Force
  [IO.File]::WriteAllText($file, ($s | ConvertTo-Json -Depth 20))
}
function Install-Example { Remove-Item "$widgets\disque" -Recurse -Force -ErrorAction SilentlyContinue; Copy-Item "$PSScriptRoot\..\..\..\examples\widgets\disque" $widgets -Recurse }

# --- the example, from the question to its data

function Phase-Program {
  Remove-Item $widgets -Recurse -Force -ErrorAction SilentlyContinue; [void](New-Item -ItemType Directory -Force $widgets)
  Install-Example; Write-Settings $programTiles; Start-Berth $true; $tile = 'view=widget&id=2'
  [void](Cdp wait $tile); [void](Shows-Text $tile 'attend votre accord' 30)
  # The very words of a program that is not there (NO_REPLY), told apart in the page: a wrong
  # argument is refused too. The restart always answers: the processes below judge it.
  $asked = Eval $tile "window.__TAURI_INTERNALS__.invoke('external_action', { name: 'measure', payload: null }).then(() => 'answered', (e) => (e === 'Le programme n\u2019a pas r\u00e9pondu.' ? 'no program' : 'refused ' + e))"
  [void](Call $tile 'external_restart_tile' '{}')
  Start-Sleep 4; $running = @(Programs-Of 'widget-run\\')
  Check 'program-waits' ($running.Count -eq 0 -and $asked -eq 'no program' -and -not (Test-Path "$kept\widget-run\disque\*")) "running: $(Said $running); the tile asked: $asked"
  $card = Text-Of $tile; Check 'program-waits-card' ($card -match 'Disques' -and $card -match 'attend votre accord' -and $card -match 'Autoriser') $card
  Shot '5-waits'

  # The tile leads to the question in the settings; the last button says yes.
  Start-Sleep 2; Close-Dialogs; Click-Text $tile '^Autoriser'
  [void](Cdp wait 'view=settings'); [void](Shows-Text 'view=settings' 'Il lance un programme sur ce PC' 20)
  $question = Text-Of 'view=settings'; $before = @(Programs-Of 'widget-run\\').Count; Start-Sleep 1; Shot '5-question'
  Click-Text 'view=settings' '^Autoriser$'
  $ran = Wait-Until { @(Programs-Of 'widget-run\\disque').Count -gt 0 } 20
  Check 'program-asked' ($question -match 'disque\.ps1' -and $before -eq 0 -and $ran) "names its program: $($question -match 'disque\.ps1'), running before the answer: $before, after: $ran"
  Check 'program-data' (Shows-Text $disk '(?s)C:.*Go' 30) (Text-Of $disk)
  Close-Settings; Start-Sleep 1; Shot '5-data'
  [void](Eval $disk "document.querySelector('button').click(); 0")
  Check 'program-action' (Shows-Text $disk 'jour\s*$' 15) (Text-Of $disk)

  # Another program in its folder: nobody agreed to that one.
  Copy-Item "$widgets\disque\disque.ps1" "$widgets\disque\autre.ps1"
  $manifest = [IO.File]::ReadAllText("$widgets\disque\widget.json")
  [IO.File]::WriteAllText("$widgets\disque\widget.json", ($manifest -replace 'disque\.ps1', 'autre.ps1'))
  $waits = Shows-Text $tile 'Ce widget a .{1,2}t.{1,2} remplac.{1,2}\. Autoriser .{1,2} nouveau \?' 20; $gone = None-Left 'widget-run\\' 5; Start-Sleep 3; $running = @(Programs-Of 'widget-run\\')
  Check 'program-changed' ($waits -and $gone -and $running.Count -eq 0) "waits $waits, running: $(Said $running)"
  [IO.File]::WriteAllText("$widgets\disque\widget.json", $manifest)
  Check 'program-changed-back' (Shows-Text $disk '(?s)C:.*Go' 30) (Text-Of $disk)
  Still-Alive 'after the example'
}

# --- what is left when Berth goes

function Phase-ProgramEnds {
  # Berth runs since the phase before. Killed, it can end nothing itself: Windows does.
  $had = @(Programs-Of 'widget-run\\').Count
  Check 'control-program-killed' ($had -gt 0) "running before: $had"
  & taskkill /F /IM berth.exe | Out-Null
  $gone = None-Left 'widget-run\\' 2; Check 'program-killed' $gone "2 s after: $(Said (Programs-Of 'widget-run\\'))"
  Stop-Berth

  Allow-In-Settings $programTiles @(, @('disque', 'disque.ps1')); Start-Berth $true
  [void](Cdp wait 'view=widget&id=2'); $ran = Shows-Text $disk '(?s)C:.*Go' 40
  # Its answer never comes: Berth goes meanwhile.
  [void](Eval 'view=widget&id=1' "setTimeout(() => window.__TAURI_INTERNALS__.invoke('quit'), 100); 0")
  $closed = Wait-Until { $script:berth.Refresh(); $script:berth.HasExited } 20
  $gone = None-Left 'widget-run\\' 2
  Check 'program-quit' ($ran -and $closed -and $gone) "ran $ran, Berth closed $closed, 2 s after: $(Said (Programs-Of 'widget-run\\'))"
  Stop-Berth
}

# --- the author's program, built again while it runs

function Build-Program($version) {
  $code = "using System; public static class M$version { public static void Main() { Console.WriteLine(`"{\`"type\`":\`"data\`",\`"data\`":{\`"version\`":$version}}`"); while (Console.ReadLine() != null) { } } }"
  Add-Type -TypeDefinition $code -OutputAssembly "$Dest\moteur-$version.exe" -OutputType ConsoleApplication
}
function Phase-ProgramExe {
  Build-Program 1; Build-Program 2; $engine = "$widgets\moteur"
  Remove-Item $widgets -Recurse -Force; [void](New-Item -ItemType Directory -Force "$engine\bin")
  [IO.File]::WriteAllText("$engine\widget.json", '{ "format": 4, "id": "moteur", "name": "Moteur", "description": "Un programme .exe", "sizes": ["large"], "program": "bin/moteur.exe" }')
  [IO.File]::WriteAllText("$engine\view.js", 'export function render(tile, { data }) { tile.textContent = "version " + data.version; }')
  Copy-Item "$Dest\moteur-1.exe" "$engine\bin\moteur.exe"
  Allow-In-Settings @(@('clock', 'small', 0, 0), @('moteur', 'large', 0, 1)) @(, @('moteur', 'bin/moteur.exe')); Start-Berth $true
  $view = 'view=widget&id=2 >> moteur-widget\.localhost/$'
  [void](Cdp wait 'view=widget&id=2'); $first = Shows-Text $view 'version 1' 40; $running = @(Programs-Of 'moteur\.exe').Count
  $said = 'written'; try { Copy-Item "$Dest\moteur-2.exe" "$engine\bin\moteur.exe" -Force } catch { $said = "$_" }
  Check 'program-exe-replaced' ($first -and $running -gt 0 -and $said -eq 'written') "version 1 shown $first, running $running, over it: $said"
  $second = Shows-Text $view 'version 2' 30; $running = @(Programs-Of 'moteur\.exe')
  Check 'program-exe-new' ($second -and $running.Count -eq 1) "version 2 shown $second, running: $(Said $running)"
  Stop-Berth
}

# --- a program that does everything wrong

# The private memory of all WebView2, whose processes are all Berth's on a runner, in MiB.
function Views-Memory { [math]::Round((Get-Process msedgewebview2 -ErrorAction SilentlyContinue | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB, 1) }
function Data-Count { if ((Text-Of $args[0]) -match 'data (\d+)') { [long]$Matches[1] } else { -1 } }
# The private memory of Berth itself, in MiB.
function Berth-Memory { $script:berth.Refresh(); [math]::Round($script:berth.PrivateMemorySize64 / 1MB, 1) }
# The clock has hands: the angle of the long one, against the minute it is, give or take one.
function Minute-Hand { [double](Eval 'view=widget&id=1' "document.querySelectorAll('svg line')[1].getAttribute('transform').match(/rotate\(([-0-9.]+)/)[1]") }
function Clock-Is-Right { $apart = [math]::Abs((Minute-Hand) / 6 - (Get-Date).Minute) % 60; [math]::Min($apart, 60 - $apart) -le 1.1 }

function Phase-ProgramHostile {
  Remove-Item $widgets -Recurse -Force; [void](New-Item -ItemType Directory -Force $widgets)
  $tiles = @(@('clock', 'small', 0, 0), @('pirate', 'large', 0, 1)); $view = 'view=widget&id=2 >> pirate-widget\.localhost/$'
  $mark = 'widget-run\\|berth-trial-child'
  # Berth first rests with the same tiles and no agreement: that is what the flood is compared with.
  Copy-Item "$PSScriptRoot\..\hostile-program" "$widgets\pirate" -Recurse; Write-Settings $tiles; Start-Berth $true
  [void](Cdp wait 'view=widget&id=2'); Start-Sleep 15; $rest = Berth-Memory; Stop-Berth

  Allow-In-Settings $tiles @(, @('pirate', 'pirate.ps1')); Start-Berth $true; [void](Cdp wait 'view=widget&id=2')
  $child = Wait-Until { @(Programs-Of 'berth-trial-child').Count -gt 0 } 60
  [void](Shows-Text $view 'data \d+' 30); $first = Data-Count $view
  # What the views weigh once the page of the widget is loaded: they must not grow from there.
  Start-Sleep 10; $views = Views-Memory; $mostViews = 0
  $most = 0; $right = $true; $hand = Minute-Hand
  # Over more than a minute: a clock that lives has to change.
  $end = (Get-Date).AddSeconds(75)
  while ((Get-Date) -lt $end) { $most = [math]::Max($most, (Berth-Memory)); $mostViews = [math]::Max($mostViews, (Views-Memory)); if (-not (Clock-Is-Right)) { $right = $false }; Start-Sleep 5 }
  $last = Data-Count $view; Check 'program-flood-data' ($first -ge 0 -and $last -gt $first) "data $first at first, $last at the end"
  Shot '5-flood'; $running = @(Programs-Of $mark)
  Check 'program-flood-child' ($child -and $running.Count -ge 2) "running: $(Said $running)"
  Check 'program-flood-memory' ($most - $rest -lt 50) "at rest $rest MiB, at most $most MiB"
  Check 'program-flood-views' ($mostViews - $views -lt 100) "at first $views MiB, at most $mostViews MiB"
  Check 'program-flood-clock' ($right -and (Minute-Hand) -ne $hand) "always right $right, the long hand was at $hand, is at $(Minute-Hand) degrees, at minute $((Get-Date).Minute)"
  # It never reads: asked for more than its pipe and Berth's queue hold, it is ended like one that
  # fails, and started again.
  $old = @(Programs-Of $mark | ForEach-Object ProcessId)
  $deaf = Wait-Until { [void](Eval $view 'askTooMuch(); 0'); Start-Sleep 1; [bool](Select-String -Path "$kept\widget-logs\pirate.log" -Pattern 'ne lit plus' -Quiet) } 60
  $again = $deaf -and (Wait-Until { $now = @(Programs-Of $mark | ForEach-Object ProcessId); $now.Count -ge 2 -and -not ($now | Where-Object { $old -contains $_ }) } 60)
  Check 'program-flood-deaf' $again "ended for not reading $deaf, then started again $again; Berth weighs $(Berth-Memory) MiB"
  $own = Get-Item "$kept\widget-logs\pirate.log" -ErrorAction SilentlyContinue
  if ($own) { Copy-Item $own.FullName $Dest }
  Check 'program-flood-log' ($own -and $own.Length -le 300KB) "$($own.Length) bytes"
  Still-Alive 'after the flood'
  & taskkill /F /IM berth.exe | Out-Null
  $gone = None-Left $mark 2; Check 'program-flood-gone' $gone "2 s after: $(Said (Programs-Of $mark))"
  Stop-Berth
}

# --- an uninstall leaves nothing

function Phase-ProgramRemoved {
  Remove-Item $widgets -Recurse -Force; [void](New-Item -ItemType Directory -Force $widgets); Install-Example
  Allow-In-Settings $programTiles @(, @('disque', 'disque.ps1')); Start-Berth $true
  [void](Cdp wait 'view=widget&id=2'); $ran = Shows-Text $disk '(?s)C:.*Go' 40
  $had = @('widget-run', 'widget-data', 'widget-logs' | Where-Object { Test-Path "$kept\$_\disque*" })
  [void](Eval 'view=widget&id=1' "window.__TAURI_INTERNALS__.invoke('open_settings', { page: 'widgets', highlight: false, target: { external: 'disque' } })")
  [void](Cdp wait 'view=settings'); Start-Sleep 3; Close-Dialogs
  Click-Text 'view=settings' '^D.sinstaller$'; Start-Sleep 1; Shot '5-uninstall'; Click-Text 'view=settings' '^D.sinstaller$'
  $gone = Wait-Until { -not (Test-Path "$widgets\disque") } 15
  $clean = Wait-Until { @('widget-run', 'widget-data', 'widget-logs' | Where-Object { Test-Path "$kept\$_\disque*" }).Count -eq 0 } 25
  $left = @('widget-run', 'widget-data', 'widget-logs' | Where-Object { Test-Path "$kept\$_\disque*" })
  $forgotten = -not ((Settings).externalAccess.PSObject.Properties.Name -contains 'disque')
  Check 'program-uninstalled' ($ran -and $had.Count -eq 3 -and $gone -and $clean -and $forgotten -and @(Programs-Of 'widget-run\\').Count -eq 0) "ran $ran, kept before: $($had -join ', '), folder gone $gone, left: $($left -join ', '), agreement forgotten $forgotten"
  Stop-Berth
}
