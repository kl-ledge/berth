# Phase 3, with debugging: installing from the gallery, through Windows' file dialog, and removing.

# From the clock's menu to the dialog. Gives the dialog's window.
function Open-Dialog($name) {
  $c = Card 0 0; RightClick ($c.X + 70) ($c.Y + 70); [void](Wait-Until { Menu-Shown } 5)
  Click-Text 'view=menu' '^Ajouter un widget'
  Click-Text 'view=gallery' '^Installer'
  $script:dialog = $null
  [void](Wait-Until { $script:dialog = Windows-Of berth | Where-Object Class -eq '#32770' | Select-Object -First 1; $null -ne $script:dialog } 25)
  if ($null -eq $dialog) { Shot "3-$name-none"; throw 'no file dialog' }
  Start-Sleep 2; Shot "3-$name"
  $h = Handle-Of $dialog; $front = [W]::GetForegroundWindow() -eq $h
  # Seen, not only active: no window lies over its middle.
  $seen = [T]::RootAt($dialog.X + [int]($dialog.W / 2), $dialog.Y + [int]($dialog.H / 2)) -eq $h
  $owner = [W]::Desc([T]::GetWindow($h, 4))
  Check "install-dialog-$name" ($front -and $seen -and $owner -match 'glages de Berth') "active $front, seen $seen, owner $owner"
}

function Phase-Install {
  $tiles = @(, @('clock', 'small', 0, 0)); $gift = "$widgets\cadeau"
  $from = "$Dest\cadeau"; Copy-Item "$PSScriptRoot\..\calm" $from -Recurse
  $manifest = [IO.File]::ReadAllText("$from\widget.json") -replace '"calm"', '"cadeau"' -replace '"Calme"', '"Cadeau"'
  [IO.File]::WriteAllText("$from\widget.json", $manifest); Compress-Archive "$from\*" "$Dest\cadeau.zip" -Force
  Remove-Item $widgets -Recurse -Force; Write-Settings $tiles; Start-Berth $true
  if (-not (Wait-Until { try { @(Cdp list | ForEach-Object { $_ } | Where-Object url -match 'view=widget').Count -gt 0 } catch { $false } } 60)) { throw 'no tile' }
  Start-Sleep 6; Await-Tiles @()

  $made = @(Cdp list | ForEach-Object { $_ } | Where-Object url -match 'view=settings').Count
  Check 'install-settings-new' ($made -eq 0) "settings windows before the first dialog: $made"
  Open-Dialog 'new'
  [System.Windows.Forms.SendKeys]::SendWait("$Dest\cadeau.zip{ENTER}")
  $there = Wait-Until { Test-Path "$gift\widget.json" } 15; Start-Sleep 2; Shot '3-installed'
  $said = Eval 'view=settings' "document.querySelector('.berth-xw-said')?.textContent ?? ''"
  Check 'install-installed' ($there -and $said -match 'Cadeau.*install') "folder $there, the settings say $said"

  Open-Dialog 'again'
  Key @(0x1B); $closed = Wait-Until { -not (Windows-Of berth | Where-Object Class -eq '#32770') } 5
  Check 'install-cancelled' ($closed -and (Test-Path "$gift\widget.json")) "dialog closed $closed"

  Click-Text 'view=settings' '^D.sinstaller$'; Start-Sleep 1; Shot '3-uninstall'
  Click-Text 'view=settings' '^D.sinstaller$'
  $gone = Wait-Until { -not (Test-Path $gift) } 10; Start-Sleep 2; Shot '3-uninstalled'
  $left = @(Get-ChildItem $widgets -Force | Where-Object Name -match 'cadeau').Count
  Check 'install-uninstalled' ($gone -and $left -eq 0) "folder gone $gone, $left of its names left"
  Stop-Berth
}
