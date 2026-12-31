# Phase 7, with debugging: the views that installed widgets run for the top bar, in the hidden window
# `external-bar` (ADR 0022). A view may freeze, flood or lie: the bar keeps its clock, its menus and the
# other lines, and nothing of the view is left when it goes. First without any tile, so that nothing
# but the bar runs a view. Never Eval in a view that is frozen: it would not answer either.

$barPage = 'view=bar&'
$hostPage = 'view=bar-host'
$barChecks = 'bar-line', 'bar-setting', 'bar-no-webrtc', 'control-bar-webrtc', 'bar-focus', 'control-bar-focus'
$barChecks += 'control-bar-hang-burns', 'bar-hang-gone', 'bar-hang-stopped', 'bar-hang-others', 'bar-hang-clock', 'bar-hang-menus', 'bar-hang-log', 'bar-hang-reload'
$barChecks += 'bar-html', 'bar-large', 'control-bar-flood', 'bar-flood-memory', 'bar-flood-answers', 'bar-flood-log', 'bar-flood-over'
$barChecks += 'bar-again', 'bar-again-log', 'bar-page-killed', 'bar-page-log', 'bar-empty'
$barChecks += 'bar-tile-shares', 'control-bar-tile-burns', 'bar-tile-hang', 'bar-tile-others', 'bar-tile-reload'
$barChecks += 'control-bar-leave-burns', 'bar-leave-process', 'bar-leave-window', 'bar-leave-folder'

# --- the widgets and what the bar says of them

function View-Of($id, $around = $hostPage) { "$around >> $id-widget\.localhost/$" }

# Installs a widget of the trial with its line of the bar, which the other phases do without.
function Install-BarWidget($id, $word) {
  Install-Widget $id; $folder = "$widgets\$id"
  $manifest = [IO.File]::ReadAllText("$folder\widget.json") | ConvertFrom-Json
  $manifest.format = 5
  $manifest | Add-Member bar ([pscustomobject]@{ hint = 'Essai de la barre' }) -Force
  $manifest | Add-Member settings @([pscustomobject]@{ id = 'mot'; label = 'Mot'; type = 'text'; default = $word }) -Force
  # (without a byte order mark)
  [IO.File]::WriteAllText("$folder\widget.json", ($manifest | ConvertTo-Json -Depth 10))
  [IO.File]::AppendAllText("$folder\view.js", "`nexport { bar } from `"./bar.js`";`n")
}
# Starts Berth on `$tiles` with the widgets `$kinds` in its bar and nothing else installed.
function Start-Bar($tiles, $kinds) {
  Remove-Item $widgets -Recurse -Force -ErrorAction SilentlyContinue
  foreach ($id in $kinds) { Install-BarWidget $id 'un' }
  Write-Settings $tiles; $s = Settings
  $s | Add-Member barWidgets @($kinds) -Force; $s | Add-Member external ([pscustomobject]@{}) -Force
  [IO.File]::WriteAllText($file, ($s | ConvertTo-Json -Depth 20))
  Start-Berth $true; [void](Cdp wait $barPage)
}
function Set-Bar($kinds) { $list = ($kinds | ForEach-Object { "'$_'" }) -join ', '; Call $barPage 'set_bar_widgets' "{ kinds: [$list] }" }
# What Berth knows of a widget's line: waiting, shown, hidden, stopped, or none.
function State-Of($id) { try { [string](Eval $barPage "window.__TAURI_INTERNALS__.invoke('get_snapshot').then((s) => s.external.find((one) => one.id === '$id')?.bar?.state.kind ?? 'none')") } catch { 'no answer' } }
function Becomes($id, $state, $seconds) { Wait-Until { (State-Of $id) -eq $state } $seconds }
# The text the bar draws for the widget of that name.
function Line-Of($name) { try { [string](Eval $barPage "[...document.querySelectorAll('.berth-bar-widget')].find((one) => one.getAttribute('aria-label') === '$name')?.textContent ?? ''") } catch { '' } }
function Says($name, $line, $seconds) { Wait-Until { (Line-Of $name) -eq $line } $seconds }
function Set-Word($id, $word) { $said = Call 'view=settings' 'external_set' "{ widget: '$id', key: 'mot', value: '$word' }"; if ($said -notlike 'answered*') { throw "external_set $word : $said" } }
function Open-List { [void](Eval $barPage "window.__TAURI_INTERNALS__.invoke('open_settings', { page: 'widgets' })"); [void](Cdp wait 'view=settings'); Start-Sleep 3; Close-Dialogs }
function Hosts { @(Cdp list | ForEach-Object { $_ } | Where-Object { $_.url -match $hostPage }).Count }
function Host-There { (Hosts) -gt 0 }
function Bar-Log { @(Log-Lines 'external widgets: bar: ') }
# What the log of the widget itself says of its lines.
function Own-Log($id) { $path = "$kept\widget-logs\$id.log"; if (Test-Path $path) { @([IO.File]::ReadAllLines($path) | Where-Object { $_ -match ' barre : ' }) } }
function New-Lines($before) { @(Bar-Log | Select-Object -Skip $before) }
function Process-Gone($id, $seconds) { Wait-Until { $null -eq (Get-Process -Id $id -ErrorAction SilentlyContinue) } $seconds }

# The process that runs `$page`: it works for 4 s, less than what makes a view stuck.
function Burner($page) {
  [void](Eval $page 'setTimeout(() => { const end = performance.now() + 4000; while (performance.now() < end); }, 300), 0')
  Start-Sleep -Milliseconds 700; $use = @(Usage 2)[0]; Start-Sleep 3
  if ($use.Core -lt 0.6) { throw "no process burns for ${page}: $($use.Core) of a core" }
  $use.Id
}
# Whether the menu of the bar's button that says `$button` opens and says `$text`. Its window too: the
# page of a closed menu may keep its text.
function Opens($button, $text) {
  $before = @(Windows-Of berth | ForEach-Object Handle); Click-Text $barPage $button
  $shown = Wait-Until { @(Windows-Of berth | Where-Object { $before -notcontains $_.Handle }).Count -gt 0 } 5
  (Shows-Text 'view=panel' $text 5) -and $shown
}
function Close-Panel { Key @(0x1B); Start-Sleep 1 }
# Has the view that runs in `$process` freeze by `$freeze`, and runs `$read` meanwhile. Good when that is
# true and the process burned until its end: Berth ends it after 5 s, and what is read later proves nothing.
function While-Frozen($process, $freeze, $read) {
  $who = Get-Process -Id $process; [void]$who.Handle; [void](& $freeze); Start-Sleep -Milliseconds 700
  $used = $who.TotalProcessorTime.TotalSeconds; $since = [Diagnostics.Stopwatch]::StartNew()
  $seen = [bool]@(& $read)[-1]; $took = $since.Elapsed.TotalSeconds; $who.Refresh(); $there = $who.HasExited -eq $false
  $core = 0; if ($there) { $core = [math]::Round(($who.TotalProcessorTime.TotalSeconds - $used) / $took, 2) }
  $held = $there -and $core -ge 0.5
  [pscustomobject]@{ Good = $seen -and $held; Held = $held; Said = "seen $seen in $([math]::Round($took, 1)) s, while process $process was there: $there, on $core of a core" }
}
# Gives the stopped widget `$word`, which it must not say by itself, then loads it again. Returns its state before that.
function Reload-Hostile($word) {
  Set-Word hostile $word; Start-Sleep 2; $still = State-Of hostile
  Click-Text $barPage '^Hostile'; Click-Text 'view=panel' '^Recharger$'
  [void](Says 'Hostile' "Hostile $word" 20); $still
}

# Types in the search of the settings while the hidden view asks for the focus without end: neither the
# keys nor the window in front may change hands. The view must ask while the keys come, or this proves nothing.
function Type-Against-Bar {
  $view = View-Of hostile; $before = [string](Eval $settings "$search.value"); Click-Search
  [void](Eval $view 'globalThis.asked = 0; globalThis.real ??= window.focus.bind(window); window.focus = () => { asked += 1; real(); }; hostile.grab(); 0')
  $acted = Eval $view 'navigator.userActivation.hasBeenActive'; Start-Sleep -Milliseconds 300; $first = [int](Eval $view 'asked')
  $front = 0; $steps = 0
  foreach ($round in 1, 2) {
    foreach ($key in 0x41, 0x42, 0x43) {
      Key @($key); Start-Sleep -Milliseconds 500; $steps++
      if ([W]::GetForegroundWindow() -eq (Handle-Of (Settings-Window))) { $front++ }
    }
  }
  $held = [string](Eval $settings "$search.value"); $heard = [string](Eval $view "hostile.focus.keys.join('')"); $asked = [int](Eval $view 'asked') - $first
  [pscustomobject]@{ Good = $held -ceq "${before}abcabc" -and $heard -eq '' -and $front -eq $steps; Asked = $asked; Acted = $acted; Said = "the field held '$before', then '$held'; the view heard '$heard', believes it had the focus: $(Eval $view 'hostile.focus.had'); the settings were in front $front of $steps times; it asked $asked times meanwhile, had a gesture: $acted" }
}

# --- without a tile

function Phase-Bar {
  Start-Bar @() @('calm', 'hostile'); Open-List; $page = $barPage
  Check 'bar-line' ((Says 'Calme' 'Calme un' 40) -and (Says 'Hostile' 'Hostile un' 20)) "the bar says: $(Line-Of 'Calme') / $(Line-Of 'Hostile')"
  Set-Word calm 'deux'; Check 'bar-setting' (Says 'Calme' 'Calme deux' 10) (Line-Of 'Calme'); Shot '7-lines'
  $rtc = Eval (View-Of calm) 'typeof window.RTCPeerConnection'; $own = Eval $hostPage 'typeof window.RTCPeerConnection'
  Check 'bar-no-webrtc' ($rtc -eq 'undefined') "in the view: $rtc"
  Check 'control-bar-webrtc' ($own -eq 'function') "in the page around: $own"
  $typed = Type-Against-Bar; Shot '7-focus'; Check 'bar-focus' $typed.Good $typed.Said
  # (a timer of a hidden page may go down to one a second)
  Check 'control-bar-focus' ($typed.Asked -ge 2 -and -not $typed.Acted) "it asked $($typed.Asked) times while the keys came, had a gesture: $($typed.Acted)"
  # With a gesture, which nobody can make in a window never shown: told, not judged.
  $env:CDP_GESTURE = '1'; try { $typed = Type-Against-Bar } finally { $env:CDP_GESTURE = $null }
  Note "the same after a gesture in the hidden view: holds $($typed.Good), $($typed.Said)"; Shot '7-focus-gesture'

  # Its `bar` never returns. Each freeze lasts 5 s: one per thing read meanwhile.
  $lines = @(Log-Lines 'hostile is stuck in the bar').Count; $freeze = { Set-Word hostile 'fige' }; $frozen = @()
  $process = Burner (View-Of hostile); $clock = [Diagnostics.Stopwatch]::StartNew()
  $line = While-Frozen $process $freeze { Set-Word calm 'trois'; Says 'Calme' 'Calme trois' 4 }; $frozen += $line
  $gone = Process-Gone $process ([math]::Max(1, 10 - $clock.Elapsed.TotalSeconds)); $after = [math]::Round($clock.Elapsed.TotalSeconds, 1)
  Check 'bar-hang-others' $line.Good "a new line of the other widget: $($line.Said); $(State-Of calm): $(Line-Of 'Calme')"
  Check 'bar-hang-gone' $gone "gone $gone after $after s"
  Check 'bar-hang-stopped' (Becomes hostile stopped 5) (State-Of hostile)
  Start-Sleep 1; $said = @(Log-Lines 'hostile is stuck in the bar' | Select-Object -Skip $lines)
  Check 'bar-hang-log' ($said.Count -eq 1 -and $said[0] -match '1 process ended$') ($said -join ' / ')
  Shot '7-stopped'; $still = Reload-Hostile 'deux'
  Check 'bar-hang-reload' ($still -eq 'stopped' -and (Line-Of 'Hostile') -eq 'Hostile deux') "before: $still, then $(State-Of hostile): $(Line-Of 'Hostile')"

  $own = While-Frozen (Burner (View-Of hostile)) $freeze { Opens '^Calme' 'Retirer de la barre' }; $frozen += $own
  Close-Panel; [void](Becomes hostile stopped 10); [void](Reload-Hostile 'trois')
  $menu = While-Frozen (Burner (View-Of hostile)) $freeze { Opens '\d\d:\d\d$' "$((Get-Date).Year)" }; $frozen += $menu
  Close-Panel; [void](Becomes hostile stopped 10); [void](Reload-Hostile 'quatre')
  Check 'bar-hang-menus' ($own.Good -and $menu.Good) "a widget's: $($own.Said); the clock's: $($menu.Said)"

  # The minute turns while it is frozen.
  $time = { [regex]::Match([string](Eval $page 'document.body.innerText'), '\b\d\d:\d\d\b').Value }
  $process = Burner (View-Of hostile); [void](Wait-Until { (Get-Date).Second -eq 56 } 65); $first = & $time
  $turn = While-Frozen $process $freeze { $script:begun = Get-Date -Format 'HH:mm'; Wait-Until { (& $time) -ne $first } 5 }; $frozen += $turn
  $now = & $time; $real = Get-Date -Format 'HH:mm'
  Check 'bar-hang-clock' ($turn.Good -and $begun -eq $first -and $now -eq $real) "from $first to $now, Windows says $real; it froze at ${begun}: $($turn.Said)"
  Check 'control-bar-hang-burns' (@($frozen | Where-Object { -not $_.Held }).Count -eq 0) (($frozen | ForEach-Object Said) -join ' / ')
  [void](Becomes hostile stopped 10); [void](Reload-Hostile 'cinq'); Set-Word calm 'deux'; [void](Says 'Calme' 'Calme deux' 10)

  # What it says is text, and never too much of it.
  Set-Word hostile 'html'; $shown = Wait-Until { (Line-Of 'Hostile') -like '<b id=*</b><img*' } 10
  $made = [int](Eval $page "document.querySelectorAll('#evil, .berth-bar-widgets :is(b, i, img, iframe)').length")
  $title = [string](Eval $page "[...document.querySelectorAll('.berth-bar-widget')].find((one) => one.getAttribute('aria-label') === 'Hostile').querySelector('.berth-line').title")
  Check 'bar-html' ($shown -and $made -eq 0 -and $title -clike '<b id=*, <i>titre</i>') "shown as text $shown, elements made: $made, the tooltip: $title"
  $rest = Berth-Memory; $views = Views-Memory; $logged = @(Own-Log hostile).Count
  Set-Word hostile 'mio'; $told = Wait-Until { @(Own-Log hostile | Select-Object -Skip $logged | Where-Object { $_ -match 'la ligne est trop grande$' }).Count -eq 1 } 10
  Check 'bar-large' ($told -and (Line-Of 'Hostile') -like '<b id=*') "told once $told; the last good line stays: $((Line-Of 'Hostile').Length) characters"
  $logged = @(Bar-Log).Count; $own = @(Own-Log hostile).Count; $most = $rest; $mostViews = $views; $seen = @{}; $slowest = 0
  Set-Word hostile 'flot'; $end = (Get-Date).AddSeconds(20)
  while ((Get-Date) -lt $end) {
    $asked = [Diagnostics.Stopwatch]::StartNew(); $line = Line-Of 'Hostile'; $slowest = [math]::Max($slowest, $asked.Elapsed.TotalSeconds)
    $seen[$line] = 1; $most = [math]::Max($most, (Berth-Memory)); $mostViews = [math]::Max($mostViews, (Views-Memory)); Start-Sleep -Milliseconds 500
  }
  # A forged line that guesses the number of the call under way is the view's own answer, and most often comes
  # first. Both say how many calls there were: another number is another answer of the flood.
  $new = @($seen.Keys | ForEach-Object { if ($_ -match '^(flot|force) (\d+)') { $Matches[2] } } | Sort-Object -Unique); Note "forged lines shown: $(@($seen.Keys | Where-Object { $_ -match '^force ' }) -join ', ')"
  Check 'control-bar-flood' ($new.Count -ge 3) "calls whose line was seen in 20 s: $($new.Count)"
  Check 'bar-flood-memory' ($most - $rest -le 50 -and $mostViews - $views -le 500) "Berth: at rest $rest MiB, at most $most MiB; its pages: from $views to $mostViews MiB"
  # Its last line stays when a flood ends: it must say another one.
  $flood = { $line = Line-Of 'Hostile'; if ($line -match '^(flot|force) \d+' -and $line -ne $first) { $script:flot = $line; $true } else { $false } }
  $first = ''; $script:flot = ''; [void](Wait-Until $flood 5); $first = $flot
  Set-Word calm 'quatre'; $other = Says 'Calme' 'Calme quatre' 10; $menu = Opens '^Calme' 'Retirer de la barre'; Close-Panel
  $floods = $first -ne '' -and (Wait-Until $flood 5); Set-Word calm 'deux'; [void](Says 'Calme' 'Calme deux' 10)
  Check 'bar-flood-answers' ($slowest -lt 3 -and $other -and $menu -and $floods) "the slowest answer of the bar took $([math]::Round($slowest, 1)) s; a new line of the other widget: $other; its menu: $menu; the flood went on: $floods, from '$first' to '$flot'"
  $own = @(Own-Log hostile).Count - $own; Check 'bar-flood-log' (@(New-Lines $logged).Count -eq 0 -and $own -le 25) "$(@(New-Lines $logged).Count) lines in Berth's log, $own in the widget's"
  Set-Word hostile 'trois'; Check 'bar-flood-over' (Says 'Hostile' 'Hostile trois' 30) "$(State-Of hostile): $(Line-Of 'Hostile')"

  # The only widget, taken out and put back at once: its window goes, or not, and there are never two pages at a time.
  [void](Set-Bar @('calm')); Start-Sleep 5; $logged = @(Bar-Log).Count; $good = 0; $rounds = 0; $pages = 0
  foreach ($wait in 0, 30, 100, 200, 400, 800, 1500, 3000) {
    $rounds++
    [void](Eval $page "globalThis.put = false; void (async () => { const set = (kinds) => window.__TAURI_INTERNALS__.invoke('set_bar_widgets', { kinds }); await set([]); await new Promise((done) => setTimeout(done, $wait)); await set(['calm']); put = true; })(), 0")
    $end = (Get-Date).AddMilliseconds($wait + 2000); while ((Get-Date) -lt $end) { $pages = [math]::Max($pages, (Hosts)) }
    $back = (Eval $page 'put') -and (Becomes calm shown 15) -and (Says 'Calme' 'Calme deux' 5); if ($back) { $good++ }; $pages = [math]::Max($pages, (Hosts)); Note "put back after $wait ms: $back"
  }
  Check 'bar-again' ($good -eq $rounds -and $pages -eq 1) "$good of $rounds times its line came back; hidden pages at a time: at most $pages"
  Check 'bar-again-log' (@(New-Lines $logged).Count -eq 0) "the log has: $((New-Lines $logged) -join ' / ')"

  # The page of the hidden window dies.
  $logged = @(Bar-Log).Count; $host_id = Burner $hostPage; $bar_id = Burner $page
  Note "the hidden page is process $host_id, the bar's $bar_id"
  Stop-Process -Id $host_id -Force; $left = Wait-Until { (State-Of calm) -eq 'waiting' } 5
  $back = (Becomes calm shown 30) -and (Host-There) -and (Line-Of 'Calme') -eq 'Calme deux'
  Check 'bar-page-killed' ($host_id -ne $bar_id -and $left -and $back) "its line left $left, came back $back"
  $said = @(New-Lines $logged); Check 'bar-page-log' ($said.Count -eq 1 -and $said[0] -match 'its page died, again in 1 s$') ($said -join ' / ')

  [void](Set-Bar @()); Check 'bar-empty' (Wait-Until { -not (Host-There) } 40) "with nothing left in the bar, the hidden window is there: $(Host-There)"
  Still-Alive 'after the bar without a tile'; Stop-Berth
}

# --- beside a tile of the same widget

function Phase-BarTile {
  Start-Bar @(, @('hostile', 'large', 0, 1)) @('calm', 'hostile'); $tile = View-Of hostile 'view=widget&id=1'
  if (-not ((Becomes calm shown 40) -and (Becomes hostile shown 20))) { throw 'the lines did not come' }
  [void](Cdp wait $tile); Start-Sleep 3; Close-Dialogs; Open-List
  $inBar = Burner (View-Of hostile); $inTile = Burner $tile; $other = Burner (View-Of calm)
  Check 'bar-tile-shares' ($inBar -eq $inTile -and $other -ne $inBar) "the hostile view is process $inBar in the bar and $inTile in its tile; the calm one is $other"
  $line = While-Frozen $inTile { Eval $tile "hostile.push('hang'), 0" } { Set-Word calm 'deux'; Says 'Calme' 'Calme deux' 4 }
  Check 'control-bar-tile-burns' $line.Held $line.Said
  $stopped = Becomes hostile stopped 20; $gone = Process-Gone $inTile 5; Shot '7-tile'
  Check 'bar-tile-hang' ($stopped -and $gone) "in the bar: $(State-Of hostile); its process gone $gone"
  Check 'bar-tile-others' ($line.Good -and (State-Of calm) -eq 'shown' -and $null -ne (Get-Process -Id $other -ErrorAction SilentlyContinue)) "a new line of the other widget: $($line.Said); $(State-Of calm): $(Line-Of 'Calme')"
  Click-Text $barPage '^Hostile'; Click-Text 'view=panel' '^Recharger$'
  Check 'bar-tile-reload' (Says 'Hostile' 'Hostile un' 20) "$(State-Of hostile): $(Line-Of 'Hostile')"
  Still-Alive 'after the bar beside a tile'; Stop-Berth
}

# --- taken out while it is frozen, then uninstalled

function Phase-BarLeave {
  Start-Bar @() @(, 'hostile'); Open-List
  if (-not (Becomes hostile shown 40)) { throw 'the line did not come' }
  Set-Word hostile 'fige'; $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep -Milliseconds 500
  # (taken out first: Berth ends it by itself after 5 s)
  $state = State-Of hostile; $out = Set-Bar @(); $burning = @(Usage 1)[0]; $removed = Call 'view=settings' 'external_uninstall' "{ id: 'hostile' }"
  Check 'control-bar-leave-burns' ($burning.Core -ge 0.6 -and $state -eq 'shown') "process $($burning.Id) used $($burning.Core) of a core once out; $state as it left"
  $left = { [math]::Max(1, 40 - $clock.Elapsed.TotalSeconds) }
  $gone = Process-Gone $burning.Id (& $left); Check 'bar-leave-process' $gone "process gone $gone after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
  $window = Wait-Until { -not (Host-There) } (& $left); Check 'bar-leave-window' $window "hidden window gone $window after $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
  Check 'bar-leave-folder' ($out -like 'answered*' -and $removed -like 'answered*' -and -not (Test-Path "$widgets\hostile")) "taken out: $out, uninstalled: $removed"
  Still-Alive 'after a frozen view left the bar'; Stop-Berth
}
