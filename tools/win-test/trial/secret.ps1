# Phase 6, with debugging: the keys and accounts of widgets (ADR 0022). A secret is in Windows'
# Credential Manager and in memory, and in no file of Berth's or WebView2's, even when the program
# writes it on its error output, fails, and Berth is killed; no view gets it; an uninstall deletes it.
# It never prints a secret, and touches only the names of its own widget, new at each run.

$safe = 'coffre-' + [guid]::NewGuid().ToString('N').Substring(0, 12)
# A debug build has its own names, apart from an installed Berth's.
$safeNames = "Berth-dev/widget/$safe/"
$secretChecks = 'secret-none-before', 'secret-set', 'secret-signed-in', 'secret-named', 'secret-program', 'secret-log', 'secret-crash', 'secret-views', 'secret-commands', 'control-secret-commands'
$secretChecks += 'control-secret-search', 'secret-files', 'secret-again', 'secret-gone'

# The names in the Credential Manager that belong to this trial's widget.
function Safe-Targets { @(& cmdkey /list | ForEach-Object { if ($_ -match ([regex]::Escape($safeNames) + '\S+')) { $Matches[0] } }) }

# Which of `$needles` (name = text) are in the files under `$folders`, in UTF-8 or UTF-16.
function Find-Secrets($folders, $needles) {
  $latin = [Text.Encoding]::GetEncoding(28591); $found = @(); $files = 0; $unread = @()
  $forms = foreach ($name in $needles.Keys) {
    foreach ($encoding in [Text.Encoding]::UTF8, [Text.Encoding]::Unicode) {
      [pscustomobject]@{ Name = "$name in $($encoding.WebName)"; Text = $latin.GetString($encoding.GetBytes($needles[$name])) }
    }
  }
  foreach ($one in Get-ChildItem $folders -Recurse -File -Force -ErrorAction SilentlyContinue) {
    try {
      $stream = New-Object IO.FileStream $one.FullName, 'Open', 'Read', 'ReadWrite, Delete'
      try { $all = New-Object IO.MemoryStream; $stream.CopyTo($all) } finally { $stream.Dispose() }
      $files++; $text = $latin.GetString($all.ToArray())
      foreach ($form in $forms) { if ($text.IndexOf($form.Text, [StringComparison]::Ordinal) -ge 0) { $found += "$($form.Name): $($one.FullName)" } }
    } catch { $unread += $one.FullName }
  }
  [pscustomobject]@{ Found = $found; Files = $files; Unread = $unread }
}

function Phase-Secrets {
  $secrets = [ordered]@{ key = 'cle' + [guid]::NewGuid().ToString('N'); password = 'mdp' + [guid]::NewGuid().ToString('N') }
  $letters = $secrets.password.ToCharArray(); [array]::Reverse($letters); $secrets.token = 'jeton' + (-join $letters)
  $settings = 'view=settings'; $tile = 'view=widget&id=2'; $view = "$tile >> $safe-widget\.localhost/$"; $own = "$kept\widget-logs\$safe.log"

  Remove-Item $widgets -Recurse -Force -ErrorAction SilentlyContinue; [void](New-Item -ItemType Directory -Force $widgets)
  Copy-Item "$PSScriptRoot\..\secret-program" "$widgets\$safe" -Recurse
  $manifest = [IO.File]::ReadAllText("$widgets\$safe\widget.json"); [IO.File]::WriteAllText("$widgets\$safe\widget.json", $manifest.Replace('"coffre"', "`"$safe`""))
  Allow-In-Settings @(@('clock', 'small', 0, 0), @($safe, 'large', 0, 1)) @(, @($safe, 'coffre.ps1', @('account:compte:password', 'secret:cle'))); Start-Berth $true
  [void](Cdp wait $tile); $ran = Shows-Text $view 'kept \[\]' 40
  Check 'secret-none-before' ($ran -and (Safe-Targets).Count -eq 0) "ran without secrets $ran, names: $((Safe-Targets) -join ', ')"

  # The settings' own commands, from its page: a sign-in is kept only while that page is open.
  [void](Eval 'view=widget&id=1' "window.__TAURI_INTERNALS__.invoke('open_settings', { page: 'widgets', highlight: false, target: { external: '$safe' } })")
  [void](Cdp wait $settings); Start-Sleep 3; Close-Dialogs
  $set = Call $settings 'external_secret_set' "{ widget: '$safe', key: 'cle', value: '$($secrets.key)' }"
  Check 'secret-set' ($set -like 'answered*' -and (Shows-Text $view 'kept \[cle\]' 15)) "$set, the program: $(Text-Of $view)"
  $signed = Call $settings 'external_sign_in' "{ widget: '$safe', key: 'compte', fields: { password: '$($secrets.password)' } }"
  Check 'secret-signed-in' ($signed -like 'answered*') $signed
  Check 'secret-program' (Shows-Text $view 'kept \[cle compte\]' 15) (Text-Of $view)
  $names = Safe-Targets
  Check 'secret-named' ($names.Count -eq 2 -and $names -contains "${safeNames}cle" -and $names -contains "${safeNames}compte") ($names -join ', ')

  # All that the views were given, then what they ask for.
  $given = Eval $view "JSON.stringify(received, (key, value) => (typeof value === 'function' ? undefined : value))"
  $seen = @($secrets.Keys | Where-Object { "$given".Contains($secrets[$_]) })
  Check 'secret-views' ("$given" -match 'kept \[cle compte\]' -and $seen.Count -eq 0) "$("$given".Length) characters given, secrets among them: $($seen -join ', ')"
  # A name that is not `send`'s is an action for its own program, which answers none: nothing else.
  $view_asks = @(Eval $view 'asks()'); $tile_asks = @('external_secret_set', 'external_secret_clear', 'external_sign_in', 'external_live' | ForEach-Object { "$_ $(Call $tile $_ "{ widget: '$safe', key: 'cle', value: 'x', fields: { password: 'x' } }")" })
  $answered = @($view_asks + $tile_asks | Where-Object { $_ -match ' answered ' })
  Check 'secret-commands' ($view_asks.Count -eq 3 -and $tile_asks.Count -eq 4 -and $answered.Count -eq 0) (($view_asks + $tile_asks) -join ' | ')
  $live = Call $settings 'external_live' "{ widget: '$safe' }"
  $told = @($secrets.Keys | Where-Object { "$live".Contains($secrets[$_]) })
  Check 'control-secret-commands' ($live -like 'answered*' -and $live -match 'camille' -and $told.Count -eq 0) "the settings: $(if ($told.Count -eq 0) { $live } else { $told -join ', ' })"

  # It fails with its secrets on its error output, then Berth is killed while it runs again.
  $broken = Call $settings 'external_set' "{ widget: '$safe', key: 'panne', value: true }"
  $crashed = Wait-Until { (Test-Path $own) -and [IO.File]::ReadAllText($own) -match '\(code 3\)' } 30
  Check 'secret-crash' $crashed "$broken, it ended with its code: $crashed"
  [void](Call $settings 'external_set' "{ widget: '$safe', key: 'panne', value: false }"); [void](Call $settings 'external_restart' "{ widget: '$safe' }")
  [void](Shows-Text $view 'kept \[cle compte\]' 40); Start-Sleep 2
  & taskkill /F /IM berth.exe | Out-Null; [void](None-Left 'widget-run\\' 5); Stop-Berth
  $text = ''; if (Test-Path $own) { $text = [IO.File]::ReadAllText($own, [Text.Encoding]::UTF8) }
  $masked = [regex]::Matches($text, 'leak .*' + [char]0x2022 + '{3}').Count
  Check 'secret-log' ($masked -ge 4) "$masked lines of its log hide something"

  # The control first: the same search finds each secret, in both encodings, beside the others.
  $folders = @($env:LOCALAPPDATA, $env:APPDATA | ForEach-Object { "$_\Berth-dev"; "$_\dev.berth.app.dev" } | Where-Object { Test-Path $_ }); $folders += $Dest
  $bait = "$env:LOCALAPPDATA\Berth-dev\trial-bait"; [void](New-Item -ItemType Directory -Force $bait)
  foreach ($name in $secrets.Keys) { [IO.File]::WriteAllText("$bait\$name-8", "x$($secrets[$name])x"); [IO.File]::WriteAllText("$bait\$name-16", "x$($secrets[$name])x", [Text.Encoding]::Unicode) }
  $control = Find-Secrets @($bait) $secrets; Remove-Item $bait -Recurse -Force
  Check 'control-secret-search' ($control.Found.Count -eq 6 -and $control.Files -eq 6) "$($control.Found.Count) found in $($control.Files) files"
  $search = Find-Secrets $folders $secrets; $web = @(Get-ChildItem $folders -Recurse -Directory -Filter 'EBWebView' -ErrorAction SilentlyContinue).Count
  Check 'secret-files' ($search.Files -gt 50 -and $web -gt 0 -and $search.Unread.Count -eq 0 -and $search.Found.Count -eq 0) "$($search.Files) files in $($folders -join ', '), WebView2 folders $web, unread: $($search.Unread -join ', '), found: $($search.Found -join ', ')"
}

# What was kept is there at the next start, and goes with the widget.
function Phase-SecretsGone {
  Start-Berth $true; [void](Cdp wait 'view=widget&id=2'); $view = "view=widget&id=2 >> $safe-widget\.localhost/$"
  $again = Shows-Text $view 'kept \[cle compte\]' 40; $had = Safe-Targets
  Check 'secret-again' ($again -and $had.Count -eq 2) "the program: $(Text-Of $view), names: $($had -join ', ')"
  [void](Eval 'view=widget&id=1' "window.__TAURI_INTERNALS__.invoke('open_settings', { page: 'widgets', highlight: false, target: { external: '$safe' } })")
  [void](Cdp wait 'view=settings'); Start-Sleep 2
  $said = Call 'view=settings' 'external_uninstall' "{ id: '$safe' }"; $left = Safe-Targets
  Check 'secret-gone' ($had.Count -eq 2 -and $said -like 'answered*' -and -not (Test-Path "$widgets\$safe") -and $left.Count -eq 0) "$said, names left: $($left -join ', ')"
  Stop-Berth
}

# Whatever happened, nothing of this trial stays in the Credential Manager.
function Clear-Safe { foreach ($target in Safe-Targets) { & cmdkey "/delete:$target" | Out-Null } }
