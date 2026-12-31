# A program for the trial on a GitHub runner: it says who it is, how far it counted and what it was asked
# last. It counts each second while the setting `mot` is "vite". ASCII only.
$who = Split-Path (Split-Path $PSScriptRoot) -Leaf
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), (New-Object Text.UTF8Encoding $false)
$n = 0; $asked = 0; $last = 'rien'; $fast = $false
function Say($message) { [Console]::Out.WriteLine((ConvertTo-Json $message -Depth 5 -Compress)) }
function Tell { Say @{ type = 'data'; data = @{ who = $who; n = $n; asked = $asked; last = $last } } }

Tell; $next = $reader.ReadLineAsync(); $clock = [Diagnostics.Stopwatch]::StartNew()
while ($true) {
  if (-not $next.Wait([int][math]::Max(0, 1000 - $clock.ElapsedMilliseconds))) { $clock.Restart(); if ($fast) { $n++; Tell }; continue }
  $line = $next.Result; if ($null -eq $line) { break }
  $next = $reader.ReadLineAsync(); $message = $line | ConvertFrom-Json
  if ($message.type -ne 'action') { $fast = $message.settings.mot -eq 'vite'; continue }
  $asked++; $last = "$($message.name) $($message.from) $($message.payload.de)"; Tell
  if ($message.name -eq 'fail') { Say @{ type = 'reply'; id = $message.id; error = 'Non.' } } else { Say @{ type = 'reply'; id = $message.id; result = $true } }
}
