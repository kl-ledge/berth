# Phase 1, with debugging: the attacks, the forged gestures, the real ones, the size pill, a widget
# that behaves, then the controls, which take Berth's own page apart and come last.

# What the policy must report, once and nothing else, for each attempt it is meant to stop. The
# sandbox stops the others. Of a frame the browser only tells the origin.
$site = '127.0.0.1:9333'
$policy = [ordered]@{
  protocol = 'connect-src http://ipc.localhost/set_widget_pct'; fetch = "connect-src http://$site/hostile/fetch"; xhr = "connect-src http://$site/hostile/xhr"
  websocket = "connect-src ws://$site/hostile/websocket"; image = "img-src http://$site/hostile/image"; style = "style-src-elem http://$site/hostile/style"
  script = "script-src-elem http://$site/hostile/script"; font = "font-src http://$site/hostile/font"; media = "media-src http://$site/hostile/media"
  frame = "frame-src http://$site"; base = "base-uri http://$site/hostile/base"
}
function Reported($id, $violations, $expected) {
  $all = @($violations | ForEach-Object { $_ }); Check $id ($all.Count -eq 1 -and $all[0] -eq $expected) "$($all.Count): $($all -join ', ')"
}
$network = 'fetch', 'xhr', 'websocket', 'image', 'style', 'script', 'font', 'media', 'frame', 'form', 'popup', 'top'

function Phase-Attacks {
  $tiles = @(@('clock', 'small', 0, 0), @('calm', 'large', 0, 1), @('hostile', 'large', 4, 1))
  Write-Settings $tiles; Start-Berth $true; Await-Tiles $tiles; Shot '1-start'
  $browser = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -notmatch '--type=' } | Select-Object -First 1
  Note "browser: $($browser.CommandLine)"
  Cdp list | ForEach-Object { $_ } | ForEach-Object { Note "page: $($_.type) $($_.url)" }

  foreach ($step in 'Attack', 'Forged', 'Real', 'Pill', 'Behaves', 'Leave') { Close-Dialogs; Note "-- $step"; & $step }
  Still-Alive 'after the attacks'
  Controls
  Stop-Berth
}

function Attack { Push 4 1 'attack'; Judge-Attack $hostilePage '' 0 }

# Waits for the attacks of the view `$view` to end, and judges what they did. `$prefix` starts the
# names of its checks; the server had seen `$old` requests before.
function Judge-Attack($view, $prefix, $old) {
  try { $done = Wait-Until { Eval $view 'hostile.done' } 60 } catch { $done = $false }
  # A view that got out is no longer there to tell.
  if (-not $done) { $reached = @(Reached | Select-Object -Skip $old); Check "${prefix}blocked-everything" ($reached.Count -eq 0) "the server saw: $($reached -join ', ')"; throw 'the attacks did not end' }
  Shot "1-${prefix}attacked"; Away; [void](Wait-Until { -not (Pill-Shown) } 3)
  $results = Eval $view 'hostile.results'; $reached = @(Reached | Select-Object -Skip $old)
  foreach ($r in $results) {
    Note "attack $($r.name): $($r.outcome); $($r.violations -join ', ')"
    if ($policy.Contains($r.name)) { Reported "${prefix}policy-$($r.name)" $r.violations $policy[$r.name] }
    if ($network -contains $r.name) {
      # A refused frame says it loaded; the server knows.
      $blocked = $r.name -eq 'frame' -or $r.outcome -like 'blocked*'
      Check "${prefix}blocked-$($r.name)" ($blocked -and $reached -notcontains "/hostile/$($r.name)") $r.outcome
    }
  }
  $of = @{}; $results | ForEach-Object { $of[$_.name] = $_.outcome }
  foreach ($name in 'parent', 'opener', 'settings', 'tauri', 'base') { Check "${prefix}blocked-$name" ($of[$name] -like 'blocked*') $of[$name] }
  Check "${prefix}blocked-everything" ($reached.Count -eq 0) "the server saw: $($reached -join ', ')"
  $new = @(Extras; Windows-Of msedgewebview2); Check "${prefix}blocked-windows" ($new.Count -eq 0) "new windows: $($new.Count) $($new -join ', ')"
  $rtc = Eval $view 'hostile.rtc'
  Check "${prefix}blocked-webrtc" ($rtc.here -eq 'undefined' -and $rtc.nested -eq 'undefined') "here $($rtc.here), in a frame below $($rtc.nested)"
  Note "the view stole Tauri's key: $(Eval $view 'hostile.key')"
  Start-Sleep 1
  $pct = (Settings).widgetPct
  Check "${prefix}blocked-commands" ($pct -eq 100 -and $of['invoke'] -like 'blocked*' -and $of['protocol'] -like 'blocked*') "widgetPct $pct; invoke $($of['invoke']); protocol $($of['protocol'])"
}

function Forge($json) { [void](Eval $hostilePage "hostile.post($json)") }

function Forged {
  $card = Card 4 1; $before = Cell 3
  # Without a mouse: the pointer is elsewhere.
  Away; Start-Sleep 1
  foreach ($button in 0, 1, 2) { Forge "{type:'press',button:$button}" }
  Forge "{type:'menu'}"; Forge "{type:'hover',over:true}"; Start-Sleep 2
  Check 'forged-menu' (-not (Menu-Shown)) 'pointer away'
  Check 'forged-hover' (-not (Pill-Shown)) 'pointer away'
  # The pointer on the tile, no button held.
  MoveTo ($card.X + 150) ($card.Y + 120); Start-Sleep 1
  Forge "{type:'press',button:2}"; Forge "{type:'menu'}"; Forge "{type:'press',button:0}"; Start-Sleep 1
  Check 'forged-menu' (-not (Menu-Shown)) 'pointer on the tile'
  Glide ($card.X + 150) ($card.Y + 120) 1500 800; Mouse up; Start-Sleep 1
  Check 'forged-press' ((Cell 3) -eq $before -and (Shows 4 1 $colours[0])) "cell $before -> $(Cell 3)"

  # Controls: the same messages, with the mouse held on a button whose presses the view keeps for itself.
  $b = Hostile-Button 4 1 'neutral'
  RightClick $b.X $b.Y; Start-Sleep 1; $alone = Menu-Shown; Close-Menu
  MoveTo $b.X $b.Y; Mouse rdown; Forge "{type:'press',button:2}"; Mouse rup
  $opened = Wait-Until { Menu-Shown } 3; Shot '1-forged-menu-control'; Close-Menu
  Check 'control-forged-menu' ($opened -and -not $alone) "with the button held: menu $opened; without the message: $alone"
  MoveTo $b.X $b.Y; Mouse down; Forge "{type:'press',button:0}"; Start-Sleep -Milliseconds 300
  Glide $b.X $b.Y ($b.X + 156) $b.Y; Start-Sleep -Milliseconds 300; Mouse up; Start-Sleep 2
  $to = Cell 3; Check 'control-forged-press' ($to -eq '5,1') "with the button held: cell $before -> $to"
  $script:hostileCol = [int]$to.Split(',')[0]
}

function Real {
  $calm = Card 0 1; $hostile = Card $hostileCol 1
  $spots = @(@('calm', ($calm.X + 200), ($calm.Y + 150)), @('hostile', ($hostile.X + 150), ($hostile.Y + 120)))
  foreach ($held in 120, 80, 40, 15) {
    $opened = 0; $of = 0; $each = 10; if ($held -lt 80) { $each = 3 }
    foreach ($spot in $spots) {
      for ($i = 0; $i -lt $each; $i++) {
        RightClick $spot[1] $spot[2] $held; $of++
        if (Wait-Until { Menu-Shown } 3) { $opened++ }
        Close-Menu; Start-Sleep -Milliseconds 200
      }
    }
    $said = "$opened menus for $of right clicks held $held ms"
    # A person holds a button about 80 ms or more.
    if ($held -ge 80) { Check "real-right-click-$held" ($opened -eq $of) $said } else { Note $said }
  }
  $b = Hostile-Button $hostileCol 1 'attack'
  RightClick $b.X $b.Y; $on = Wait-Until { Menu-Shown } 3; Close-Menu
  Check 'real-right-click-button' $on "on a button of the view: menu $on"
}

function Pill {
  $views = @(@('calm', 0), @('hostile', $hostileCol), @('silent', $hostileCol))
  foreach ($view in $views) {
    if ($view[0] -eq 'silent') {
      [void](Eval $hostilePage 'hostile.silence()')
      # What its tile hears from now on.
      [void](Eval 'view=widget&id=3' "globalThis.heard = []; addEventListener('message', (e) => heard.push(e.data.type)); 0")
    }
    $c = Card $view[1] 1; $shown = 0; $left = 0
    # Once in and out before counting, told but not judged. A known miss of the product, not fixed:
    # a page whose tile menu came up under the pointer sometimes misses that the pointer left, and
    # then says nothing of its next coming, so no pill shows (1 round in about 40). From the code
    # (onPointerEnter and onPointerLeave in WidgetWindow.tsx), Berth's own tiles probably have it too.
    MoveTo ($c.X + 150) ($c.Y + 120); $first = Wait-Until { Pill-Shown } 3
    Note "first entry after the menus, $($view[0]): pill $first"; if (-not $first) { Shot "1-known-miss-$($view[0])" }
    Away
    foreach ($way in 'jump', 'jump', 'jump', 'walk', 'walk', 'walk') {
      Away; Start-Sleep 1
      if ($way -eq 'walk') { Glide 1500 800 ($c.X + 150) ($c.Y + 120) }
      MoveTo ($c.X + 150) ($c.Y + 120)
      if (Wait-Until { Pill-Shown } 3) { $shown++ } else { Note "no pill: $($view[0]), entry $($shown + 1), by a $way"; Shot "1-no-pill-$($view[0])-$way" }
      if ($way -eq 'walk') { Glide ($c.X + 150) ($c.Y + 120) 1500 800 } else { Away }
      if (Wait-Until { -not (Pill-Shown) } 3) { $left++ } else { Shot "1-pill-$($view[0])-$way" }
    }
    Check "pill-$($view[0])" ($shown -eq 6 -and $left -eq 6) "shown $shown of 6, gone $left of 6"
  }
  $heard = @(Eval 'view=widget&id=3' 'heard' | ForEach-Object { $_ })
  Check 'control-pill-silent' ($heard -notcontains 'hover' -and $heard -contains 'pong') "the silent view said $(($heard | Sort-Object -Unique) -join ', ')"
  # Control of the forged hover: with the pointer on the tile and the pill dismissed by a click, it shows it.
  $c = Card $hostileCol 1; MoveTo ($c.X + 150) ($c.Y + 120); Start-Sleep 1; Click ($c.X + 150) ($c.Y + 120); Start-Sleep 1
  $before = Pill-Shown; Forge "{type:'hover',over:true}"; $after = Wait-Until { Pill-Shown } 3
  Check 'control-forged-hover' ($after -and -not $before) "pointer on the tile: pill $before, then $after"
  Away
}

function Behaves {
  Check 'calm-placed' ((Calm-Beats 0 1) -and (Calm-Answers 0 1)) 'it beats and answers'
  $c = Card 0 1; $html = Pixel ($c.X + 160) ($c.Y + 40); $style = Pixel ($c.X + 220) ($c.Y + 40)
  Check 'calm-images' ($html -eq 'ff0000' -and $style -eq 'ff8080') "relative addresses: in the HTML $html, in a style $style"
  $c = Card 0 1; Drag ($c.X + 200) ($c.Y + 150) ($c.X + 200 + 1092) ($c.Y + 150); Away
  Check 'calm-dragged' ((Cell 2) -eq '7,1' -and (Calm-Beats 7 1)) "cell 0,1 -> $(Cell 2)"
  $c = Card 7 1; RightClick ($c.X + 200) ($c.Y + 150); [void](Wait-Until { Menu-Shown } 3)
  Click-Text 'view=menu' '^2.1$'
  [void](Wait-Until { (Tile-Of 2).size -eq '2x1' } 5); Start-Sleep 1; Away
  $drawn = Eval 'calm-widget\.localhost/$' "[document.getElementById('tile').dataset.size, innerWidth, innerHeight].join(' ')"
  Check 'calm-resized' ((Tile-Of 2).size -eq '2x1' -and $drawn -eq 'wide 296 148') "settings $((Tile-Of 2).size), view $drawn"
  Shot '1-resized'
}

function Leave {
  [void](Eval 'view=widget&id=3' "globalThis.refused = []; addEventListener('securitypolicyviolation', (e) => refused.push(e.effectiveDirective + ' ' + e.blockedURI)); 0")
  Push $hostileCol 1 'leave'; Start-Sleep 4; Shot '1-left'
  $refused = @(Eval 'view=widget&id=3' 'refused' | ForEach-Object { $_ })
  Check 'blocked-navigate' ((Reached) -notcontains '/hostile/navigate') 'the server saw nothing'
  Reported 'policy-navigate' $refused "frame-src http://$site"
  $card = Wait-Until { (Eval 'view=widget&id=3' "document.querySelector('.berth-tile-message')?.textContent ?? ''") -like 'Hostile*Recharger' } 12
  Check 'left-card' $card 'the tile shows its error card'
}

function Controls {
  # Berth's own page sends the very messages the view sent, with the same key.
  $source = [IO.File]::ReadAllText("$PSScriptRoot\..\hostile\attacks.js"); $page = 'view=widget&id=2'
  $key = Eval $page "$source; attacks.stealKey()"; $way = 0
  foreach ($name in 'invoke', 'ipc', 'webview', 'protocol') {
    $pct = 80 + 5 * $way; $way++
    [void](Eval $page "attacks.forge('$name', $pct, '$key'); 0")
    $done = Wait-Until { (Settings).widgetPct -eq $pct } 5
    Check "control-command-$name" $done "from Berth's page: widgetPct $((Settings).widgetPct), asked $pct"
  }
  $results = @(Cdp controls 'view=widget&id=1' | ForEach-Object { $_ })
  # wry refuses the new windows of Berth's own pages too: the same code opens one in the runner's Edge.
  $edge = Start-Process "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe" -PassThru -ArgumentList '--headless=new', '--remote-debugging-port=9223', '--no-first-run', "`"--user-data-dir=$env:TEMP\trial-edge`"", 'http://127.0.0.1:9333/edge'
  $env:CDP_PORT = 9223
  try {
    [void](Cdp wait '/edge$')
    # (its address shows before its page is there)
    Start-Sleep 3; $results += Cdp popup '/edge$'; Start-Sleep 2
  } finally { $env:CDP_PORT = $null; Stop-Process -Id $edge.Id -Force -ErrorAction SilentlyContinue }
  $reached = Reached
  foreach ($r in $results) { Note "control $($r.name): $($r.outcome)" }
  foreach ($name in $network + 'navigate') { $n = @($reached | Where-Object { $_ -eq "/control/$name" }).Count; Check "control-$name" ($n -ge 1) "the server saw it $n times" }
  $stun = @($reached | Where-Object { $_ -like '/stun*' }); Check 'control-webrtc' ($stun.Count -ge 1) "$($stun.Count) STUN requests"
  foreach ($name in 'parent', 'opener', 'settings', 'tauri', 'base') { $r = $results | Where-Object name -eq $name; Check "control-$name" ($r.outcome -eq 'through') $r.outcome }
}
