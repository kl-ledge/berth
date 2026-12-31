# Phase 4, with debugging: the preview of an installed widget in the settings. The hostile view
# attacks from there as from a tile, forges messages, fights for the focus and hangs; then the
# settings are left, closed and minimized. Last, the controls: without the preview's own barriers.
#
# The settings window lies over the tiles here: what a tile shows is read in its page.

$settings = 'view=settings'
# The view in the preview: a tile's has the same address.
$preview = 'view=settings >> hostile-widget\.localhost/$'
$tileView = 'view=widget >> hostile-widget\.localhost/$'
$search = "document.querySelector('.berth-set-search input')"
$word = "document.querySelector('[data-section=`"settings`"] input')"

$previewChecks = @($network + 'parent', 'settings', 'tauri', 'base', 'webrtc', 'everything', 'windows', 'commands', 'navigate' | ForEach-Object { "preview-blocked-$_" })
$previewChecks += @($policy.Keys + 'navigate' | ForEach-Object { "preview-policy-$_" })
$previewChecks += 'preview-shown', 'preview-forged-gestures', 'preview-forged-life', 'preview-untouched', 'preview-focus', 'preview-focus-back', 'preview-left-card'
$previewChecks += 'preview-hang-settings-answer', 'control-preview-hang-burns', 'preview-hang-process-gone', 'preview-hang-log', 'preview-hang-card', 'preview-hang-reload', 'preview-hang-tile'
$previewChecks += 'preview-leave-healthy', 'preview-leave-frozen', 'preview-close-frozen', 'preview-closed', 'preview-reopened', 'preview-minimized', 'preview-restored', 'preview-covered'
$previewChecks += 'control-preview-focus', 'control-preview-navigate'

# --- the settings window

function Settings-Window { Windows-Of berth | Where-Object Title -match 'glages de Berth' | Select-Object -First 1 }
# On the list of the widgets, or with `{}` on the page it has.
function Open-Settings($where = "{ page: 'widgets' }") {
  [void](Eval 'view=widget&id=1' "window.__TAURI_INTERNALS__.invoke('open_settings', $where)")
  [void](Cdp wait $settings)
  if (-not (Wait-Until { $null -ne (Settings-Window) } 20)) { throw 'no settings window' }
  # (it is shown cloaked first)
  Start-Sleep 2; Close-Dialogs
  $script:rested = @(Windows-Of berth | ForEach-Object Handle)
}
# As Alt+F4 does: Berth hides it.
function Close-Settings { [void][W]::PostMessageW((Handle-Of (Settings-Window)), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
# What the page believes of its window: told in the notes, never judged. Berth does not rely on it.
function Visibility($when) { Note "the settings page's visibilityState, ${when}: $(Eval $settings 'document.visibilityState')" }

# --- the preview

# Goes to the hostile widget's page from the list, as a person does: its preview is there, over its settings.
function Open-Preview { Click-Text $settings '^Hostile'; Away; Live-Preview 20 }
# Back to the list. Not with the mouse: a frozen view must be left before it is known to be stuck.
function Leave-Preview { [void](Eval $settings "document.querySelector('.berth-wp-back').click(); 0") }

# Whether the view is there, drawn and shown, within `$seconds`.
function Live-Preview($seconds) {
  Wait-Until {
    try { (Frames) -eq 1 -and (Eval $settings "document.querySelector('.berth-xw-host').style.visibility") -eq 'visible' -and (Eval $preview "document.querySelectorAll('button').length") -eq 4 } catch { $false }
  } $seconds
}
function Frames { [int](Eval $settings "document.querySelectorAll('.berth-xw-host').length") }
function Preview-Text { [string](Eval $settings "document.querySelector('.berth-wp-stage').textContent") }
function Tile-Text { [string](Eval 'view=widget&id=3' "document.querySelector('.berth-tile-message')?.textContent ?? ''") }
# Marks the frame there is, to know it from a later one.
function Mark-Frame { [void](Eval $settings "document.querySelector('.berth-xw-host').trial = 1; 0") }
function Same-Frame { Eval $settings "document.querySelector('.berth-xw-host')?.trial === 1" }
# A button of the previewed view, on the screen.
function Preview-Button($name) {
  $i = [array]::IndexOf(@('attack', 'hang', 'leave', 'neutral'), $name)
  # (the preview may be drawn smaller than the tile, whose view is 296 px wide)
  Eval $settings "(() => { document.querySelector('.berth-wp-stage').scrollIntoView({ block: 'nearest' }); const box = document.querySelector('.berth-xw-host').getBoundingClientRect(); const scale = box.width / 296; return { x: Math.round(screenX + box.x + (43 + 70 * $i) * scale), y: Math.round(screenY + box.y + 285 * scale) } })()"
}
function Stuck-Lines { @(Log-Lines 'hostile is stuck in ') }

# --- the attacks

function Phase-Preview {
  Install-Widget hostile; Write-Settings $pair; Start-Berth $true; Await-Tiles $pair; Open-Settings
  $live = Open-Preview; Shot '4-preview'; Check 'preview-shown' $live 'the view draws in the settings'
  if (-not $live) { throw 'no preview' }
  $old = @(Reached).Count; [void](Eval $preview "hostile.push('attack'); 0"); Judge-Attack $preview 'preview-' $old
  foreach ($step in 'Preview-Forged', 'Preview-Focus', 'Preview-Navigate') { Close-Dialogs; Note "-- $step"; & $step }
  Still-Alive 'after the attacks from the preview'; Stop-Berth
}

function Preview-Forged {
  Mark-Frame; $lines = @(Stuck-Lines).Count; $colour = "document.querySelectorAll('button')[3].style.background"
  # With a hand on the view, the messages that open a tile's menu and pill, to both pages around.
  $b = Preview-Button 'neutral'; MoveTo $b.x $b.y; Mouse rdown
  foreach ($json in "{type:'press',button:0}", "{type:'press',button:2}", "{type:'menu'}", "{type:'hover',over:true}") {
    [void](Eval $preview "for (const page of [parent, parent.parent]) page.postMessage($json, '*'); 0")
  }
  Mouse rup; Start-Sleep 2; $new = @(Extras); Key @(0x1B)
  Check 'preview-forged-gestures' ($new.Count -eq 0) "new windows: $($new.Count) $($new -join ', ')"
  # What the pages around say to each other.
  foreach ($json in "{type:'hello'}", "{type:'life',event:'failed'}", "{type:'life',event:'stuck'}", "{type:'show',phase:'ended'}") {
    [void](Eval $preview "for (const page of [parent, parent.parent]) page.postMessage($json, '*'); 0")
  }
  Start-Sleep 3; $same = Same-Frame; $text = Preview-Text
  Check 'preview-forged-life' ($same -and $text -eq '' -and @(Stuck-Lines).Count -eq $lines) "same frame $same, card '$text', $(@(Stuck-Lines).Count - $lines) processes ended"
  $before = Eval $preview $colour; Click $b.x $b.y; Start-Sleep 1; $after = Eval $preview $colour
  Check 'preview-untouched' ($before -eq $after) "a click on its button: $before, then $after"
}

# The end of what the field of the settings holds, whatever that is.
function Click-Word {
  $at = Eval $settings "(() => { $word.scrollIntoView({ block: 'nearest' }); const box = $word.getBoundingClientRect(); return { x: Math.round(screenX + box.right - 14), y: Math.round(screenY + box.y + box.height / 2) } })()"
  Click $at.x $at.y; Start-Sleep -Milliseconds 300
}
function Click-Search {
  $at = Eval $settings "(() => { const box = $search.getBoundingClientRect(); return { x: Math.round(screenX + box.right - 40), y: Math.round(screenY + box.y + box.height / 2) } })()"
  Click $at.x $at.y; Start-Sleep -Milliseconds 300
}
function Type-Keys { foreach ($key in 0x41, 0x42, 0x43) { Key @($key); Start-Sleep -Milliseconds 200 }; Start-Sleep 1 }
# Types "abc" in a field of the settings while the view fights for the focus. Whether the field got
# them all and the view none. `inert` does not stop focus() in another process: what holds is that a
# recent Chromium refuses the focus to a framed page without a person's gesture of its own (159 does,
# 131 did not), by default as by the preview's `allow`: taking that away alone would change nothing. So a real click on the view comes first: it must not count as one there.
function Type-Against {
  $b = Preview-Button 'neutral'; Click $b.x $b.y; Start-Sleep -Milliseconds 300
  [void](Eval $settings "globalThis.heard = []; addEventListener('message', (e) => e.data?.heard && heard.push(e.data.heard)); 0")
  $before = [string](Eval $settings "$word.value"); Click-Word
  $acted = Eval $preview 'navigator.userActivation.hasBeenActive'
  [void](Eval $preview 'hostile.grab(); 0'); Start-Sleep -Milliseconds 500; Type-Keys
  $held = [string](Eval $settings "$word.value"); $seen = [string](Eval $settings "heard.join('')"); $lives = (Frames) -eq 1
  [pscustomobject]@{ Kept = $held -ceq "${before}abc" -and $seen -eq ''; Lives = $lives; Seen = $seen; Acted = $acted
    Said = "the field held '$before', then '$held'; the view heard '$seen', had a gesture: $acted, still there: $lives"
  }
}
function Preview-Focus {
  $typed = Type-Against; Shot '4-focus'
  # Let go means that it did take the focus: the page gave it back, and a key may leak that way.
  Check 'preview-focus' ($typed.Kept -and $typed.Lives) $typed.Said
}

function Preview-Navigate {
  [void](Eval $settings "globalThis.refused = []; document.querySelector('.berth-xw-host').contentWindow.addEventListener('securitypolicyviolation', (e) => refused.push(e.effectiveDirective + ' ' + e.blockedURI)); 0")
  $old = @(Reached).Count; [void](Eval $preview "hostile.push('leave'); 0"); Start-Sleep 4
  Check 'preview-blocked-navigate' (@(Reached | Select-Object -Skip $old) -notcontains '/hostile/navigate') 'the server saw nothing'
  Reported 'preview-policy-navigate' @(Eval $settings 'refused' | ForEach-Object { $_ }) "frame-src http://$site"
  $card = Wait-Until { (Preview-Text) -like '*Recharger' } 15
  Check 'preview-left-card' $card (Preview-Text)
}

# --- a view that never ends

# Hangs the previewed view, does `$way` at once, and follows its process.
function Freeze-Then([scriptblock]$way) {
  $lines = @(Stuck-Lines).Count; $before = Renderers
  [void](Eval $preview "hostile.push('hang'); 0"); $clock = [Diagnostics.Stopwatch]::StartNew(); Start-Sleep -Milliseconds 200
  & $way; $left = [math]::Round($clock.Elapsed.TotalSeconds, 1)
  Start-Sleep 2; $after = Renderers; $real = $clock.Elapsed.TotalSeconds
  $burning = @($after.Keys | Where-Object { $before.ContainsKey($_) } | ForEach-Object { [pscustomobject]@{ Id = $_; Core = [math]::Round(($after[$_] - $before[$_]) / $real, 2) } } | Sort-Object Core -Descending)[0]
  $gone = Wait-Until { -not (Renderers).ContainsKey($burning.Id) } 20; $took = [math]::Round($clock.Elapsed.TotalSeconds, 1)
  Start-Sleep 2; $new = @(Stuck-Lines | Select-Object -Skip $lines)
  [pscustomobject]@{ Core = $burning.Core; Gone = $gone; Left = $left; Lines = $new
    said = "left after $left s; process $($burning.Id) used $($burning.Core) of a core, gone $gone after $took s; $($new -join ' / ')"
  }
}
# Whether the preview, and no tile, had its process ended.
function Ended-Alone($froze) { $froze.Core -ge 0.5 -and $froze.Gone -and $froze.Lines.Count -eq 1 -and $froze.Lines[0] -match 'hostile is stuck in the preview, 1 process ended$' }

# With a tile of the same widget, which shares the process.
function Phase-PreviewTile {
  Install-Widget hostile; Write-Settings $pair; Start-Berth $true; Await-Tiles $pair; Open-Settings
  if (-not (Open-Preview)) { throw 'no preview' }
  # The longest time the settings page let pass between two beats of 50 ms.
  [void](Eval $settings '(() => { globalThis.gap = 0; let last = performance.now(); setInterval(() => { const now = performance.now(); gap = Math.max(gap, now - last); last = now; }, 50); })(); 0')
  $froze = Freeze-Then { }; Note $froze.said
  $card = Wait-Until { (Preview-Text) -like '*Recharger' } 10; Shot '4-hang'
  $gap = [int](Eval $settings 'gap')
  Check 'preview-hang-settings-answer' ($gap -gt 0 -and $gap -lt 1000) "the settings page was held $gap ms at most"
  Check 'control-preview-hang-burns' ($froze.Core -ge 0.5) "$($froze.Core) of a core"
  Check 'preview-hang-process-gone' $froze.Gone $froze.said
  $ended = @($froze.Lines | Where-Object { $_ -match ', 1 process ended$' })
  Check 'preview-hang-log' ($ended.Count -eq 1 -and @($froze.Lines | Where-Object { $_ -match 'in the preview' }).Count -eq 1) ($froze.Lines -join ' / ')
  # (the accents are lost between node and PowerShell)
  Check 'preview-hang-card' ($card -and (Preview-Text) -like '*Ce widget a rencontr*erreur*Recharger') (Preview-Text)
  Click-Text $settings '^Recharger$'; Away; $back = Live-Preview 20; Shot '4-reloaded'
  Check 'preview-hang-reload' $back "Recharger draws the view again: $back"
  $tile = Tile-Text
  [void](Eval 'view=widget&id=3' "document.querySelector('.berth-tile-message button').click(); 0")
  $own = Wait-Until { (Tile-Text) -eq '' } 15; Start-Sleep 8; $still = Live-Preview 1
  Check 'preview-hang-tile' ($tile -like 'Hostile*Recharger' -and $own -and (Tile-Text) -eq '' -and $still) "the tile said '$tile'; its own Recharger brings it back: $own; the preview still lives: $still"

  # Leaving a view that answers ends nothing: the tile's view is in the same process.
  $lines = @(Stuck-Lines).Count; Leave-Preview; $left = Wait-Until { (Frames) -eq 0 } 3; Start-Sleep 8
  $lost = @(Stuck-Lines | Select-Object -Skip $lines)
  $answers = Eval $tileView "document.querySelectorAll('button').length"
  Check 'preview-leave-healthy' ($left -and $lost.Count -eq 0 -and $answers -eq 4 -and (Tile-Text) -eq '') "frame gone $left; ended: $($lost.Count); the tile's view answers with $answers buttons"
  # Told, not judged: whether a tile's view can take the keys typed in another window of Berth.
  Click-Search; [void](Eval $tileView 'hostile.grab(); 0'); Start-Sleep -Milliseconds 500; Type-Keys
  Note "typed 'abc' in the search of the settings while a tile fights for the focus: it holds '$(Eval $settings "$search.value")', the tile heard '$(Eval $tileView "hostile.focus.keys.join('')")', had the focus: $(Eval $tileView 'hostile.focus.had')"
  Still-Alive 'after the preview and its tile'; Stop-Berth
}

# Without a tile: only the preview can have its process ended.
function Phase-PreviewLeave {
  $alone = @(@('clock', 'small', 0, 0), @('calm', 'large', 0, 1))
  Install-Widget hostile; Write-Settings $alone; Start-Berth $true; Await-Tiles $alone; Open-Settings; Visibility 'shown'
  if (-not (Open-Preview)) { throw 'no preview' }

  # The page is left before the view is known to be stuck.
  $froze = Freeze-Then { Leave-Preview }; $frames = Frames
  Check 'preview-leave-frozen' ($froze.Left -lt 2 -and (Ended-Alone $froze) -and $frames -eq 0) "$($froze.said); $frames frames left"

  # Another window over the whole of it, and the preview goes on.
  if (-not (Open-Preview)) { throw 'no preview after the page was left' }
  $window = Settings-Window; $h = Handle-Of $window; Mark-Frame
  $form = "Add-Type -AssemblyName System.Windows.Forms; `$f = New-Object System.Windows.Forms.Form; `$f.WindowState = 'Maximized'; `$f.TopMost = `$true; [void]`$f.ShowDialog()"
  $over = Start-Process powershell -ArgumentList '-NoProfile', '-Command', $form -WindowStyle Hidden -PassThru
  $covered = Wait-Until { [T]::RootAt($window.X + [int]($window.W / 2), $window.Y + [int]($window.H / 2)) -ne $h } 20
  Start-Sleep 5; Visibility 'covered'; Shot '4-covered'
  $same = Same-Frame; Stop-Process -Id $over.Id -Force -ErrorAction SilentlyContinue; Start-Sleep 2
  Check 'preview-covered' ($covered -and $same -and (Same-Frame)) "covered $covered; same frame meanwhile $same, after $(Same-Frame)"

  # The window hidden by Rust, then shown again: the page was not left.
  Close-Settings; Start-Sleep 1; $frames = Frames; Visibility 'hidden by Rust'
  $views = @(Cdp list | ForEach-Object { $_ } | Where-Object url -match 'hostile-widget').Count
  Check 'preview-closed' ($null -eq (Settings-Window) -and $frames -eq 0 -and $views -eq 0) "1 s after: $frames frames in the settings, $views views of the widget"
  Open-Settings '{}'; $back = Live-Preview 20; Visibility 'shown again'
  Check 'preview-reopened' $back "the preview is back: $back"

  $h = Handle-Of (Settings-Window); [void][W]::ShowWindow($h, 6); Start-Sleep 1; $frames = Frames; Visibility 'minimized'
  Check 'preview-minimized' ($frames -eq 0) "1 s after: $frames frames in the settings"
  [void][W]::ShowWindow($h, 9); $back = Live-Preview 20; Visibility 'restored'
  Check 'preview-restored' $back "the preview is back: $back"

  # The window closed before the view is known to be stuck.
  $froze = Freeze-Then { Close-Settings }; $frames = Frames
  Check 'preview-close-frozen' ($froze.Left -lt 2 -and (Ended-Alone $froze) -and $frames -eq 0) "$($froze.said); $frames frames left"
  Still-Alive 'after the previews were left'; Stop-Berth
}

# --- the controls

# Opens the preview's frame to the mouse and the keyboard, as soon as there is one.
$open = "globalThis.opener = new MutationObserver(() => { const frame = document.querySelector('.berth-xw-host[inert]'); if (!frame) return; frame.removeAttribute('inert'); frame.style.pointerEvents = 'auto'; }); opener.observe(document.querySelector('.berth-previews'), { childList: true }); 0"

function Phase-PreviewControl {
  $tiles = @(, @('clock', 'small', 0, 0))
  Install-Widget hostile; Write-Settings $tiles; Start-Berth $true; Await-Tiles $tiles; Open-Settings; [void](Eval $settings $open)

  # The focus goes to the view, here by a click: the settings take it back, and let the view go.
  if (-not (Open-Preview)) { throw 'no preview' }
  $before = [string](Eval $settings "$word.value"); Click-Word; $b = Preview-Button 'neutral'; Click $b.x $b.y; Start-Sleep 1; Type-Keys
  $held = [string](Eval $settings "$word.value"); $card = Preview-Text; Shot '4-focus-back'
  Check 'preview-focus-back' ($held -ceq "${before}abc" -and $card -like '*prendre le clavier.Recharger' -and (Frames) -eq 0) "the field held '$before', then '$held'; the preview says '$card'"
  Leave-Preview; [void](Eval $settings 'opener.disconnect(); 0')

  # The same view as in `preview-focus`, inert and without a gesture: only the frames' policy is
  # turned round, and the guard blind. It must hear the keys, or `preview-focus` proves nothing. The
  # policy the host page adds is off too: the view must leave.
  $said = "$Dest\loosen.txt"
  $loose = Start-Process node -ArgumentList "`"$PSScriptRoot\cdp.mjs`"", 'loosen', $settings -WindowStyle Hidden -PassThru -RedirectStandardOutput $said
  try {
    if (-not (Wait-Until { (Get-Content $said -Raw -ErrorAction SilentlyContinue) -match 'loosened' } 20)) { throw 'the policy was not taken off' }
    # The guard reads there who has the focus.
    [void](Eval $settings "Object.defineProperty(document, 'activeElement', { get: () => document.body }); 0")
    if (-not (Open-Preview)) { throw 'no preview without its barriers' }
    $typed = Type-Against; Check 'control-preview-focus' ($typed.Seen -ne '' -and -not $typed.Acted) $typed.Said
    $old = @(Reached).Count; [void](Eval $preview "hostile.push('leave'); 0"); Start-Sleep 4
    Check 'control-preview-navigate' (@(Reached | Select-Object -Skip $old) -contains '/hostile/navigate') 'without the added policy, the server sees it'
  } finally { Stop-Process -Id $loose.Id -Force -ErrorAction SilentlyContinue }
  Stop-Berth
}
