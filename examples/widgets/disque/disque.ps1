# Berth starts this script once the person has allowed it, and ends it some seconds after its last
# tile left and it is out of the bar. It reads one JSON object per line on its input, and writes
# one per line on its output; what goes to the error output is in the widget's log.
#
# Keep this file in ASCII, or save it as UTF-8 with a mark: Windows PowerShell misreads the rest.

# [Console]::In would wait for a line without ever letting the script measure again.
$utf8 = New-Object Text.UTF8Encoding $false
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), $utf8

function Say($message) { [Console]::Out.WriteLine((ConvertTo-Json $message -Depth 5 -Compress)) }

# The latest data goes to every tile, as `data` in render(), and to the top bar, in bar().
function Send-Disks {
  $drives = [IO.DriveInfo]::GetDrives() | Where-Object { $_.DriveType -eq 'Fixed' -and $_.IsReady }
  $disks = @($drives | ForEach-Object { @{ name = $_.Name.TrimEnd('\'); free = $_.AvailableFreeSpace; total = $_.TotalSize } })
  Say @{ type = 'data'; data = @{ disks = $disks } }
  # For its page in the settings: the list 'disks' and the line 'measured'.
  $names = @($disks | ForEach-Object { @{ value = $_.name; label = $_.name } })
  Say @{ type = 'options'; values = @{ disks = $names } }
  Say @{ type = 'info'; values = @{ measured = @{ text = (Get-Date -Format 'HH:mm'); tone = 'soft' } } }
}

Send-Disks
$next = $reader.ReadLineAsync()
while ($true) {
  # Every minute, or as soon as Berth says something.
  if (-not $next.Wait(60000)) { Send-Disks; continue }
  $line = $next.Result
  # Berth closed the input: it is time to end.
  if ($null -eq $line) { break }
  $next = $reader.ReadLineAsync()
  $message = $line | ConvertFrom-Json
  # `start` and `settings` bring the settings, which only the view needs here.
  if ($message.type -ne 'action') { continue }
  if ($message.name -eq 'measure') {
    Send-Disks
    Say @{ type = 'reply'; id = $message.id; result = $true }
  } else {
    Say @{ type = 'reply'; id = $message.id; error = 'Action inconnue.' }
  }
}
