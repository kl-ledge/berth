# Phase 6, with debugging: the keys and accounts of widgets (ADR 0022). A secret is in Windows'
# Credential Manager and in memory, and in no file of Berth's or WebView2's: typed with the keyboard in
# the settings page, written by the program on its error output as it fails, with Berth killed, closed,
# then the widget uninstalled. No view gets it; the uninstall deletes it. It never prints a secret, and touches only the names of its own widget, new at each run.

$safe = 'coffre-' + [guid]::NewGuid().ToString('N').Substring(0, 12)
# A debug build has its own names, apart from an installed Berth's.
$safeNames = "Berth-dev/widget/$safe/"
$secretChecks = 'secret-none-before', 'secret-typed', 'secret-exact', 'secret-set', 'secret-signed-in', 'secret-named', 'secret-program', 'secret-log', 'secret-crash', 'secret-views', 'secret-commands', 'control-secret-commands'
$secretChecks += 'secret-running', 'control-secret-search', 'secret-files-killed', 'secret-again', 'secret-files-closed', 'secret-gone', 'secret-files-gone'
$secretChecks += 'secret-files-killed', 'secret-files-closed', 'secret-files-gone' | ForEach-Object { "$_-logins" }

# The names in the Credential Manager that belong to this trial's widget.
function Safe-Targets { @(& cmdkey /list | ForEach-Object { if ($_ -match ([regex]::Escape($safeNames) + '\S+')) { $Matches[0] } }) }

# Which of `$needles` (name = text) are in the files under `$folders` changed `$since` then, in UTF-8 or
# UTF-16. What could not be read, a folder included, is in Unread.
function Find-Secrets($folders, $needles, $since = [DateTime]::MinValue) {
  $latin = [Text.Encoding]::GetEncoding(28591); $found = @(); $files = 0; $unread = @()
  $forms = foreach ($name in $needles.Keys) {
    foreach ($encoding in [Text.Encoding]::UTF8, [Text.Encoding]::Unicode) {
      [pscustomobject]@{ Name = "$name in $($encoding.WebName)"; Text = $latin.GetString($encoding.GetBytes($needles[$name])) }
    }
  }
  $all = @(Get-ChildItem $folders -Recurse -File -Force -ErrorAction SilentlyContinue -ErrorVariable refused)
  $unread += @($refused | ForEach-Object { "$($_.TargetObject)" })
  foreach ($one in $all | Where-Object { $_.LastWriteTime -ge $since }) {
    try {
      $stream = New-Object IO.FileStream $one.FullName, 'Open', 'Read', 'ReadWrite, Delete'
      try { $bytes = New-Object IO.MemoryStream; $stream.CopyTo($bytes) } finally { $stream.Dispose() }
      $files++; $text = $latin.GetString($bytes.ToArray())
      foreach ($form in $forms) { if ($text.IndexOf($form.Text, [StringComparison]::Ordinal) -ge 0) { $found += "$($form.Name): $($one.FullName)" } }
    } catch { $unread += $one.FullName }
  }
  [pscustomobject]@{ Found = $found; Files = $files; Unread = $unread }
}

# The SHA-256 of `$text`, as the program gives it.
function Sum-Of($text) { [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($text))).Replace('-', '').ToLowerInvariant() }

# Every place where Berth, WebView2 or the program may have written. The temporary folder belongs to
# every program: only what changed during this trial, and a file held by another is told, not counted.
function Search-Secrets($id) {
  $folders = @($env:LOCALAPPDATA, $env:APPDATA | ForEach-Object { "$_\Berth-dev"; "$_\dev.berth.app.dev" }) + "$env:LOCALAPPDATA\CrashDumps", $Dest | Where-Object { Test-Path $_ }
  $search = Find-Secrets $folders $secrets; $web = @(Get-ChildItem $folders -Recurse -Directory -Filter 'EBWebView' -ErrorAction SilentlyContinue).Count
  $temp = Find-Secrets @($env:TEMP) $secrets $secretsBegan; $found = @($search.Found) + @($temp.Found)
  if ($temp.Unread.Count -gt 0) { Note "not read in the temporary folder: $($temp.Unread -join ', ')" }
  Check $id ($search.Files -gt 50 -and $web -gt 0 -and $search.Unread.Count -eq 0 -and $found.Count -eq 0) "$($search.Files) files in $($folders -join ', '), $($temp.Files) in the temporary folder, WebView2 folders $web, unread: $($search.Unread -join ', '), found: $($found -join ', ')"
  # A password that WebView2 kept would be encrypted, but beside the address of its page.
  $logins = @(Get-ChildItem $folders -Recurse -File -Force -Filter 'Login Data*' -ErrorAction SilentlyContinue | ForEach-Object FullName)
  $page = [pscustomobject]@{ Found = @(); Files = 0; Unread = @() }
  if ($logins.Count -gt 0) { $page = Find-Secrets $logins @{ page = $secretsPage } } else { Note "${id}: WebView2 has no Login Data file" }
  Check "$id-logins" ("$secretsPage" -ne '' -and $page.Files -eq $logins.Count -and $page.Found.Count -eq 0) "$secretsPage in $($page.Files) of $($logins.Count) files ($($logins -join ', ')): $($page.Found -join ', ')"
}

# Types `$text` with the keyboard in the field `$which` of the settings page, clicked first, and
# returns whether that field holds as many characters. The text goes through no script of the page.
function Type-In($which, $text) {
  $field = "document.querySelector('$which')"; $settings = 'view=settings'
  if (-not (Wait-Until { Eval $settings "$field !== null" } 15)) { throw "no field $which" }
  [void](Eval $settings "$field.scrollIntoView({ block: 'center', behavior: 'instant' }), 0"); Start-Sleep -Milliseconds 400
  $at = Eval $settings "(() => { const box = $field.getBoundingClientRect(); return { x: Math.round(screenX + box.x + box.width / 2), y: Math.round(screenY + box.y + box.height / 2) }; })()"
  Click $at.x $at.y; Start-Sleep -Milliseconds 300
  if (-not (Eval $settings "document.hasFocus() && document.activeElement === $field")) { return $false }
  [Windows.Forms.SendKeys]::SendWait($text); Start-Sleep -Milliseconds 500
  (Eval $settings "$field.value.length") -eq $text.Length
}

# Closes Berth as the person does, by its own command: WebView2 then writes what it kept in memory.
function Quit-Berth {
  try { [void](Eval 'view=widget&id=1' "setTimeout(() => window.__TAURI_INTERNALS__.invoke('quit'), 200), 0") } catch { Note "quit: $_" }
  # Its browser too, which another program's is not.
  $closed = None-Left 'berth\.exe|dev\.berth\.app' 30
  if (-not $closed) { Stop-Berth }
  $closed
}

function Open-SafePage {
  [void](Eval 'view=widget&id=1' "window.__TAURI_INTERNALS__.invoke('open_settings', { page: 'widgets', highlight: false, target: { external: '$safe' } })")
  [void](Cdp wait 'view=settings'); Start-Sleep 3; Close-Dialogs
}

function Phase-Secrets {
  $random = { [guid]::NewGuid().ToString('N') }; $script:secretsBegan = Get-Date
  $script:secrets = [ordered]@{ key = 'cle' + (& $random); email = (& $random) + '@essai.example'; password = 'mdp' + (& $random); code = 'code' + (& $random) }
  $letters = $secrets.password.ToCharArray(); [array]::Reverse($letters); $secrets.token = 'jeton' + (-join $letters)
  $settings = 'view=settings'; $tile = 'view=widget&id=2'; $view = "$tile >> $safe-widget\.localhost/$"; $own = "$kept\widget-logs\$safe.log"

  Remove-Item $widgets -Recurse -Force -ErrorAction SilentlyContinue; [void](New-Item -ItemType Directory -Force $widgets)
  Copy-Item "$PSScriptRoot\..\secret-program" "$widgets\$safe" -Recurse
  $manifest = [IO.File]::ReadAllText("$widgets\$safe\widget.json"); [IO.File]::WriteAllText("$widgets\$safe\widget.json", $manifest.Replace('"coffre"', "`"$safe`""))
  Allow-In-Settings @(@('clock', 'small', 0, 0), @($safe, 'large', 0, 1)) @(, @($safe, 'coffre.ps1', @('account:compte:code,email,password', 'secret:cle'))); Start-Berth $true
  [void](Cdp wait $tile); $ran = Shows-Text $view 'kept \[\]' 40
  Check 'secret-none-before' ($ran -and @(Safe-Targets).Count -eq 0) "ran without secrets $ran, names: $((Safe-Targets) -join ', ')"

  # By the person's own gestures, so that WebView2 sees a form filled in and sent.
  Open-SafePage; $script:secretsPage = Eval $settings 'location.host'; $typed = [ordered]@{ key = Type-In '.berth-key input' $secrets.key }
  [Windows.Forms.SendKeys]::SendWait('{ENTER}')
  Check 'secret-set' (Shows-Text $view 'kept \[cle\]' 15) "the program: $(Text-Of $view)"
  foreach ($name in 'email', 'password', 'code') { $typed[$name] = Type-In ".berth-account-field input[name=$name]" $secrets[$name] }
  [Windows.Forms.SendKeys]::SendWait('{ENTER}')
  Check 'secret-typed' (@($typed.Values | Where-Object { $_ }).Count -eq 4) (($typed.Keys | ForEach-Object { "$_ $($typed[$_])" }) -join ', ')
  Check 'secret-signed-in' (Shows-Text $settings 'camille' 20) "the page names the account: $((Text-Of $settings) -match 'camille')"
  Check 'secret-program' (Shows-Text $view 'kept \[cle compte\]' 15) (Text-Of $view)
  $names = @(Safe-Targets)
  Check 'secret-named' ($names.Count -eq 2 -and $names -contains "${safeNames}cle" -and $names -contains "${safeNames}compte") ($names -join ', ')

  # All that the views were given, then what they ask for.
  $given = Eval $view "JSON.stringify(received, (key, value) => (typeof value === 'function' ? undefined : value))"
  # As many characters are not the same ones: the keyboard may have another layout, or its capitals on.
  $other = @($secrets.Keys | Where-Object { -not "$given".Contains((Sum-Of $secrets[$_])) })
  Check 'secret-exact' ($other.Count -eq 0) "the program was given another text for: $($other -join ', ')"
  $seen = @($secrets.Keys | Where-Object { "$given".Contains($secrets[$_]) })
  Check 'secret-views' ("$given" -match 'kept \[cle compte\]' -and $seen.Count -eq 0) "$("$given".Length) characters given, secrets among them: $($seen -join ', ')"
  # A tile is refused by its permissions, for commands that would answer it otherwise. For the view, a
  # name that is not `send`'s is an action for its own program, which answers none.
  $with = [ordered]@{ external_secret_set = "key: 'cle', value: 'x'"; external_secret_clear = "key: 'cle'"; external_sign_in = "key: 'compte', fields: { email: 'x', password: 'x', code: 'x' }"; external_live = '' }
  $view_asks = @(Eval $view 'asks()' | ForEach-Object { $_ }); $tile_asks = @($with.Keys | ForEach-Object { "$_ $(Call $tile $_ "{ widget: '$safe', $($with[$_]) }")" })
  $barred = @($tile_asks | Where-Object { $_ -match ' refused .*not allowed' }); $answered = @($view_asks | Where-Object { $_ -match ' answered ' })
  Check 'secret-commands' ($view_asks.Count -eq 3 -and $answered.Count -eq 0 -and $barred.Count -eq 4 -and @(Safe-Targets).Count -eq 2) (($view_asks + $tile_asks) -join ' | ')
  $live = Call $settings 'external_live' "{ widget: '$safe' }"
  $told = @($secrets.Keys | Where-Object { "$live".Contains($secrets[$_]) })
  Check 'control-secret-commands' ($live -like 'answered*' -and $live -match 'camille' -and $told.Count -eq 0) "the settings: $(if ($told.Count -eq 0) { $live } else { $told -join ', ' })"

  # It fails with its secrets on its error output, then Berth is killed while it runs again.
  $broken = Call $settings 'external_set' "{ widget: '$safe', key: 'panne', value: true }"
  $crashed = Wait-Until { (Test-Path $own) -and [IO.File]::ReadAllText($own) -match '\(code 3\)' } 30
  Check 'secret-crash' $crashed "$broken, it ended with its code: $crashed"
  [void](Call $settings 'external_set' "{ widget: '$safe', key: 'panne', value: false }"); [void](Call $settings 'external_restart' "{ widget: '$safe' }")
  $lives = Wait-Until { @(Programs-Of "widget-run\\$safe").Count -gt 0 } 40; Start-Sleep 3; $running = @(Programs-Of "widget-run\\$safe")
  Check 'secret-running' ($lives -and $running.Count -gt 0 -and (Shows-Text $view 'kept \[cle compte\]' 10)) "as Berth is killed: $(Said $running)"
  & taskkill /F /IM berth.exe | Out-Null; [void](None-Left 'widget-run\\' 5); Stop-Berth
  $text = ''; if (Test-Path $own) { $text = [IO.File]::ReadAllText($own, [Text.Encoding]::UTF8) }
  $masked = [regex]::Matches($text, 'leak .*' + [char]0x2022 + '{3}').Count
  Check 'secret-log' ($masked -ge 4) "$masked lines of its log hide something"

  # The control first: the same search finds each secret, in both encodings, beside the others.
  $bait = "$env:LOCALAPPDATA\Berth-dev\trial-bait"; [void](New-Item -ItemType Directory -Force $bait); $count = 2 * $secrets.Count
  try {
    foreach ($name in $secrets.Keys) { [IO.File]::WriteAllText("$bait\$name-8", "x$($secrets[$name])x"); [IO.File]::WriteAllText("$bait\$name-16", "x$($secrets[$name])x", [Text.Encoding]::Unicode) }
    $control = Find-Secrets @($bait) $secrets
  } finally { Remove-Item $bait -Recurse -Force }
  Check 'control-secret-search' ($control.Found.Count -eq $count -and $control.Files -eq $count) "$($control.Found.Count) found in $($control.Files) files, of $count"
  Search-Secrets 'secret-files-killed'
}

# What was kept is there at the next start, and goes with the widget.
function Phase-SecretsGone {
  Start-Berth $true; [void](Cdp wait 'view=widget&id=2'); $view = "view=widget&id=2 >> $safe-widget\.localhost/$"
  $again = Shows-Text $view 'kept \[cle compte\]' 40; $had = @(Safe-Targets)
  Check 'secret-again' ($again -and $had.Count -eq 2) "the program: $(Text-Of $view), names: $($had -join ', ')"
  # A browser that is killed writes less than one that closes, which is what happens every day.
  $quit = Quit-Berth; if (-not $quit) { Note 'Berth did not close by itself' }
  Search-Secrets 'secret-files-closed'
  Start-Berth $true; [void](Cdp wait 'view=widget&id=2'); Open-SafePage
  $said = Call 'view=settings' 'external_uninstall' "{ id: '$safe' }"; $left = @(Safe-Targets)
  Check 'secret-gone' ($had.Count -eq 2 -and $said -like 'answered*' -and -not (Test-Path "$widgets\$safe") -and $left.Count -eq 0) "$said, names left: $($left -join ', ')"
  $quitAgain = Quit-Berth; Search-Secrets 'secret-files-gone'
  if (-not ($quit -and $quitAgain)) { throw 'Berth had to be killed: what it writes as it closes was not searched' }
}

# Whatever happened, nothing of this trial stays in the Credential Manager.
function Clear-Safe {
  foreach ($target in Safe-Targets) { & cmdkey "/delete:$target" | Out-Null }
  $left = @(Safe-Targets); if ($left.Count -gt 0) { Note "left in the Credential Manager: $($left -join ', ')" }
}
