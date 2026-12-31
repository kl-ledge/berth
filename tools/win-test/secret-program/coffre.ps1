# A program with a key and an account, for the trial on a GitHub runner. It writes all its secrets on
# its error output, on purpose, and fails when its setting `panne` is on: neither may leave them in
# a file. Its views only learn which it has, and the SHA-256 of each text it was ever given: the trial
# compares them with what it typed. ASCII only.
$reader = New-Object IO.StreamReader ([Console]::OpenStandardInput()), (New-Object Text.UTF8Encoding $false)
function Say($message) { [Console]::Out.WriteLine((ConvertTo-Json $message -Compress -Depth 5)); [Console]::Out.Flush() }
$sha = [Security.Cryptography.SHA256]::Create(); $sums = @()
function Sum($text) { $script:sums += [BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($text))).Replace('-', '').ToLowerInvariant() }
function Leak($text) { [Console]::Error.WriteLine("leak $text") }
while ($null -ne ($line = $reader.ReadLine())) {
  $message = $line | ConvertFrom-Json
  if ($message.type -eq 'signIn') {
    # The token holds nothing of the password: each is looked for on its own.
    $password = $message.fields.password; $letters = $password.ToCharArray(); [array]::Reverse($letters)
    $token = 'jeton' + (-join $letters)
    $message.fields.email, $password, $message.fields.code | ForEach-Object { Sum $_ }
    Leak "$($message.fields.email) typed $password and $($message.fields.code)"
    Say @{ type = 'reply'; id = $message.id; result = @{ secret = $token; label = 'camille' } }
    Leak "$token after $password"
  }
  if ($message.type -eq 'start' -or $message.type -eq 'settings') {
    $kept = @($message.secrets.PSObject.Properties | ForEach-Object { Sum $_.Value; Leak "$($_.Name) is $($_.Value)"; $_.Name } | Sort-Object)
    Say @{ type = 'data'; data = @{ kept = "kept [$($kept -join ' ')]"; sums = @($sums | Select-Object -Unique) } }
    if ($message.settings.panne -and $kept.Count -gt 0) { Leak 'fails now'; exit 3 }
  }
}
