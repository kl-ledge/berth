# The private memory of a Berth and of every process it started, by kind. Reads only.
#
# Usage: memory.ps1 -Exe <the berth.exe that runs> [-Every <seconds>] [-Times <n>]
param([Parameter(Mandatory)][string]$Exe, [int]$Every = 60, [int]$Times = 1)
$ErrorActionPreference = 'Stop'

# The Berth of `$Exe`, not its guard.
function Root {
  Get-CimInstance Win32_Process -Filter "Name='berth.exe'" | Where-Object { $_.ExecutablePath -eq $Exe -and $_.CommandLine -notmatch '--guard' } |
    Sort-Object CreationDate -Descending | Select-Object -First 1
}
# A process and those it started. An id may be used again: a child is younger than its parent.
function Family($root) {
  $all = Get-CimInstance Win32_Process; $family = @($root)
  for ($i = 0; $i -lt $family.Count; $i++) {
    $of = $family[$i]; $family += @($all | Where-Object { $_.ParentProcessId -eq $of.ProcessId -and $_.CreationDate -ge $of.CreationDate -and $_.ProcessId -ne $of.ProcessId })
  }
  $family
}
function Kind($process) {
  if ($process.CommandLine -match '--type=([\w-]+)') { return $matches[1] }
  if ($process.Name -eq 'msedgewebview2.exe') { return 'browser' }
  $process.Name
}

for ($n = 0; $n -lt $Times; $n++) {
  if ($n -gt 0) { Start-Sleep $Every }
  $root = Root; if (-not $root) { throw "no Berth runs from $Exe" }
  $sizes = Family $root | ForEach-Object {
    $live = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
    if ($live) { [pscustomobject]@{ Kind = Kind $_; MB = $live.PrivateMemorySize64 / 1MB } }
  }
  $total = ($sizes | Measure-Object MB -Sum).Sum
  $parts = $sizes | Group-Object Kind | Sort-Object Name | ForEach-Object { '{0} {1} = {2:n0}' -f $_.Count, $_.Name, ($_.Group | Measure-Object MB -Sum).Sum }
  '{0:HH:mm:ss} {1:n0} MB: {2}' -f (Get-Date), $total, ($parts -join ', ')
}
