# slide.ps1 <name> <action> <test hwnd> <dock hwnd> <plate hwnd|0> [cursor x y]
# action: max | restore | cursor | none. Then 30 frames: rects of dock and plate, and a crop.
param($name, $action, $test, $dock, $plate, $cx = -1, $cy = -1)
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace P -Name W -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(System.IntPtr c);
[DllImport("user32.dll")] public static extern bool MoveWindow(System.IntPtr h, int x, int y, int w, int ht, bool r);
[DllImport("user32.dll")] public static extern bool ShowWindow(System.IntPtr h, int c);
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(System.IntPtr h);
[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr h);
[DllImport("user32.dll")] public static extern bool GetWindowRect(System.IntPtr h, out RECT r);
[StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
'@
[void][P.W]::SetProcessDpiAwarenessContext([IntPtr]-4)
$h = { param($s) [IntPtr][Convert]::ToInt64($s, 16) }
$t = & $h $test; $d = & $h $dock; $p = & $h $plate
$out = "C:\Users\Desan\AppData\Local\Temp\pim-bench\$name"
New-Item -ItemType Directory -Force $out | Out-Null
$crop = New-Object System.Drawing.Rectangle(1680, 1980, 480, 180)
$rect = { param($w) if ($w -eq [IntPtr]::Zero) { return '-' }; $r = New-Object P.W+RECT; [void][P.W]::GetWindowRect($w, [ref]$r); "$($r.L),$($r.T),$($r.R - $r.L)x$($r.B - $r.T),vis=$([P.W]::IsWindowVisible($w))" }
switch ($action) {
  'max' { [void][P.W]::SetForegroundWindow($t); Start-Sleep -Milliseconds 150; [void][P.W]::ShowWindow($t, 3) }
  'restore' { [void][P.W]::ShowWindow($t, 9); [void][P.W]::MoveWindow($t, 1000, 1150, 1840, 1000, $true) }
  'spawn' { $global:spawned = Start-Process notepad -PassThru; "spawned pid $($global:spawned.Id)" }
  'cursor' { [void][P.W]::SetCursorPos([int]$cx, [int]$cy) }
}
$clock = [Diagnostics.Stopwatch]::StartNew()
$log = @()
for ($i = 0; $i -lt 60; $i++) {
  $bmp = New-Object System.Drawing.Bitmap($crop.Width, $crop.Height)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($crop.Location, [System.Drawing.Point]::Empty, $crop.Size)
  $ms = $clock.ElapsedMilliseconds
  $log += "$i $ms dock=$(& $rect $d) plate=$(& $rect $p)"
  $bmp.Save("$out\f$('{0:D2}' -f $i).png"); $g.Dispose(); $bmp.Dispose()
  Start-Sleep -Milliseconds 1
}
$log | Set-Content "$out\log.txt"; $log
