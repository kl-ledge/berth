# Phase 2: a view that never ends. First with debugging, to read what the tile says and where its
# button is; then without any, since a debugger may change how processes are made and ended. There
# the evidence is the screen, the processes and Berth's log.

$pair = @(@('clock', 'small', 0, 0), @('calm', 'large', 0, 1), @('hostile', 'large', 4, 1))
$three = @(@('clock', 'small', 0, 0), @('calm', 'large', 0, 1), @('hostile', 'large', 4, 1), @('hostile', 'large', 7, 1))

function Phase-Card {
  Install-Widget hostile; Write-Settings $pair; Start-Berth $true; Await-Tiles $pair
  $hang = Hang 4 1; Note "with debugging: $($hang.said)"; Shot '2-card'
  Start-Sleep 3; Still-Alive 'after the card'
  $said = Eval 'view=widget&id=3' "document.querySelector('.berth-tile-message')?.textContent ?? ''"
  # (the accents are lost between node and PowerShell)
  Check 'hang-card-text' ($said -like 'Hostile*Ce widget a rencontr*erreur*Recharger') $said
  Find-Reload; Note "Recharger is at $($reload.X),$($reload.Y) in the card"
  Stop-Berth
}

# Where the button of the card is, for the runs without debugging too.
function Find-Reload {
  $at = Cdp rect 'view=widget&id=3' '^Recharger$'; $c = Card 4 1
  $script:reload = [pscustomobject]@{ X = $at.x - $c.X; Y = $at.y - $c.Y }
}

# Hangs the view at a cell and follows its process until the card shows.
function Hang($col, $row) {
  $colour = $colours | Where-Object { Shows $col $row $_ } | Select-Object -First 1
  $before = Renderers; Push $col $row 'hang'; $clock = [Diagnostics.Stopwatch]::StartNew(); Away
  $use = @(Usage 2); $burning = $use[0]
  $beats = Calm-Beats 0 1
  $gone = Wait-Until { -not (Shows $col $row $colour) } 15; $after = [math]::Round($clock.Elapsed.TotalSeconds, 1)
  [pscustomobject]@{ Burning = $burning.Id; Core = $burning.Core; Before = $before; Card = $gone; Beats = $beats
    said = "process $($burning.Id) used $($burning.Core) of a core; card $gone after $after s; the calm widget beat meanwhile: $beats"
  }
}
function Click-Reload($col, $row) { $c = Card $col $row; Click ($c.X + $reload.X) ($c.Y + $reload.Y); Away }

function Phase-Hang {
  Install-Widget hostile; Write-Settings $pair; Start-Berth $false; Await-Tiles $pair
  $open = Test-NetConnection 127.0.0.1 -Port $port -InformationLevel Quiet -WarningAction SilentlyContinue
  Check 'hang-no-debugger' (-not $open) "debugging port open: $open"
  Close-Dialogs; $rest = @(Usage 5); $stopped = @(Log-Lines 'is stuck in tile').Count
  $hang = Hang 4 1; Note $hang.said; Shot '2-hang'
  Check 'control-hang-burns' ($hang.Core -ge 0.6) "before it is stopped, $($hang.Core) of a core"
  Check 'hang-card' $hang.Card 'the view left the screen'
  Check 'hang-others-live' $hang.Beats 'the calm widget beats while the view hangs'
  Start-Sleep 5
  $use = @(Usage 5); $now = Renderers
  Still-Alive 'after a view was stopped'
  Check 'hang-process-gone' (-not $now.ContainsKey($hang.Burning)) "process $($hang.Burning)"
  Check 'hang-quiet' ($use[0].Core -lt 0.2) "5 s later the greediest view uses $($use[0].Core) of a core; at rest $($rest[0].Core)"
  $lost = @($hang.Before.Keys | Where-Object { -not $now.ContainsKey($_) })
  Check 'hang-only-one' ($lost.Count -eq 1) "$($hang.Before.Count) renderers before, lost: $($lost -join ', ')"
  $line = @(Log-Lines 'is stuck in tile')[-1]
  Check 'hang-log' (@(Log-Lines 'is stuck in tile').Count -eq $stopped + 1 -and $line -match 'hostile is stuck in tile 3, 1 process ended$') $line
  Check 'hang-others-answer' ((Calm-Beats 0 1) -and (Calm-Answers 0 1)) 'the calm widget beats and answers'
  $clock = Card 0 0; RightClick ($clock.X + 70) ($clock.Y + 70); $menu = Wait-Until { Menu-Shown } 3; Shot '2-clock-menu'; Close-Menu
  $c = Card 4 1; RightClick ($c.X + 150) ($c.Y + 200); $own = Wait-Until { Menu-Shown } 3; Close-Menu
  Check 'hang-berth-answers' ($menu -and $own) "menu of the clock $menu, of the hung tile $own"

  Click-Reload 4 1
  $back = Wait-Until { Shows 4 1 $colours[0] } 15; Check 'reload-button' ($back -and (Answers 4 1)) 'Recharger brings the view back, and it answers'
  $rounds = 0; $good = 0
  foreach ($delay in 0.5, 3, 5, 7) {
    $rounds++; $colour = $colours[$rounds % 4]
    Push 4 1 'hang'; Start-Sleep -Milliseconds ($delay * 1000); Repair $colour
    $back = (Wait-Until { Shows 4 1 $colour } 25) -and (Answers 4 1); if ($back) { $good++ } else { Shot "2-revision-$rounds" }
    Note "revision written $delay s into the hang: back $back"
    if (-not $back) { Click-Reload 4 1; [void](Wait-Until { Shows 4 1 $colour } 20) }
  }
  $use = @(Usage 5)
  Still-Alive 'after four more'
  Check 'reload-revision' ($good -eq $rounds -and $use[0].Core -lt 0.2) "$good of $rounds came back by themselves; then the greediest view uses $($use[0].Core) of a core"
  Stop-Berth
}

# Two tiles of one widget share its process, and each asks for its end: the later one must not end
# the view the other has just loaded again. A tile asks at a second of its own, counted from when its
# view was loaded: the rounds load the two apart by more and more.
function Phase-Two {
  Install-Widget hostile; Write-Settings $three; Start-Berth $false; Await-Tiles $three
  $rounds = 0; $good = 0; $colour = $colours[0]
  foreach ($round in @(@(0, 0.5), @(0, 5.5), @(300, 2), @(600, 2), @(900, 2))) {
    if ($berth.HasExited) { Still-Alive "round $rounds"; throw 'Berth is gone' }
    if ($rounds -ge 2 -and -not (Both-Reload $colour $round[0])) { throw 'the two tiles do not come back' }
    $rounds++; $colour = $colours[$rounds % 4]; $lines = @(Log-Lines 'is stuck in tile').Count
    Push 4 1 'hang'; Start-Sleep -Milliseconds ($round[1] * 1000); Repair $colour
    [void](Wait-Until { (Shows 4 1 $colour) -and (Shows 7 1 $colour) } 25); Start-Sleep 8
    $both = (Shows 4 1 $colour) -and (Shows 7 1 $colour) -and (Answers 4 1) -and (Answers 7 1)
    if ($both) { $good++ } else { Shot "2-two-$rounds" }
    Note "two tiles loaded $($round[0]) ms apart, revision $($round[1]) s into the hang: both back $both"
    Log-Lines 'is stuck in tile' | Select-Object -Skip $lines | ForEach-Object { Note "  $_" }
    if (-not $both) {
      foreach ($col in 4, 7) { if (-not (Shows $col 1 $colour)) { Click-Reload $col 1 } }
      if (-not (Wait-Until { (Shows 4 1 $colour) -and (Shows 7 1 $colour) } 25)) { throw 'the two tiles do not come back' }
    }
  }
  Still-Alive 'after the rounds of two tiles'
  Check 'two-revision' ($good -eq $rounds) "both tiles back by themselves in $good of $rounds rounds"
  $back = Both-Reload $colour 500; Start-Sleep 8
  Check 'two-reload' ($back -and (Answers 4 1) -and (Answers 7 1)) "Recharger brings both back: $back"
  Shot '2-two-end'; Stop-Berth
}

# The same, at the worst moment: a tile asks for the end of its view after the other one is back.
function Phase-Late {
  Install-Widget hostile; Write-Settings $three; Start-Berth $true; Await-Tiles $three
  Push 4 1 'hang'
  if (-not (Wait-Until { -not (Shows 4 1 $colours[0]) -and -not (Shows 7 1 $colours[0]) } 20)) { throw 'no cards' }
  Start-Sleep 3; Find-Reload; Click-Reload 4 1; [void](Wait-Until { Shows 4 1 $colours[0] } 15); Start-Sleep 2
  $stop = 'window.__TAURI_INTERNALS__.invoke("external_stop", { id: ID })'
  $before = @(Log-Lines 'is stuck in tile 4').Count
  [void](Eval 'view=widget&id=4' $stop.Replace('ID', '4')); Start-Sleep 1; $late = @(Log-Lines 'is stuck in tile 4' | Select-Object -Skip $before)
  Start-Sleep 8; $lives = (Shows 4 1 $colours[0]) -and (Answers 4 1); Shot '2-late'
  # (the stop took place, and found nothing of this tile to end)
  Check 'two-late-stop' ($lives -and $late.Count -eq 1 -and $late[0] -match ', 0 process ended$') "the other tile's view lives: $lives; $($late -join ' / ')"
  # Control: the tile's own request ends that view.
  [void](Eval 'view=widget&id=3' $stop.Replace('ID', '3')); Start-Sleep 1; $own = @(Log-Lines 'is stuck in tile 3')[-1]
  Check 'control-two-late-stop' ($own -match '1 process ended$') $own
  Stop-Berth
}

# Hangs both tiles, waits for their cards, then loads them again, the second `$apart` ms later.
function Both-Reload($colour, $apart) {
  Push 4 1 'hang'
  if (-not (Wait-Until { -not (Shows 4 1 $colour) -and -not (Shows 7 1 $colour) } 20)) { return $false }
  Start-Sleep 3; Click-Reload 4 1; Start-Sleep -Milliseconds $apart; Click-Reload 7 1
  Wait-Until { (Shows 4 1 $colour) -and (Shows 7 1 $colour) } 15
}
