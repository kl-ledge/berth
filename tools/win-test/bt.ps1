$cmd = $args[0]; $a = @($args | Select-Object -Skip 1)
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Text; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class W {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int l, t, r, b; }
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] public struct MONITORINFOEX { public int cbSize; public RECT mon, work; public uint flags; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string device; }
  public delegate bool EnumProc(IntPtr h, IntPtr p);
  public delegate bool MonProc(IntPtr m, IntPtr dc, IntPtr r, IntPtr p);
  [DllImport("user32.dll")] public static extern bool EnumDisplayMonitors(IntPtr dc, IntPtr clip, MonProc f, IntPtr p);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern bool GetMonitorInfoW(IntPtr m, ref MONITORINFOEX i);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int c);
  [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint m, IntPtr w, IntPtr l);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc f, IntPtr p);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte sc, uint f, UIntPtr e);
  [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int n);
  [StructLayout(LayoutKind.Sequential)] public struct APPBARDATA { public int cbSize; public IntPtr hWnd; public uint msg; public uint edge; public RECT rc; public IntPtr lParam; }
  [DllImport("shell32.dll")] public static extern UIntPtr SHAppBarMessage(uint m, ref APPBARDATA d);
  public static List<IntPtr> Bars() {
    List<IntPtr> o = new List<IntPtr>();
    EnumWindows(delegate (IntPtr h, IntPtr p) { StringBuilder c = new StringBuilder(64); GetClassName(h, c, 64); string n = c.ToString(); if (n == "Shell_TrayWnd" || n == "Shell_SecondaryTrayWnd") o.Add(h); return true; }, IntPtr.Zero);
    return o;
  }
  public static List<string> Taskbars() {
    APPBARDATA d = new APPBARDATA(); d.cbSize = Marshal.SizeOf(typeof(APPBARDATA));
    uint s = (uint)SHAppBarMessage(4, ref d); // ABM_GETSTATE ; ABS_AUTOHIDE = 1
    List<string> o = new List<string>(); o.Add("masquage automatique=" + ((s & 1) != 0));
    foreach (IntPtr h in Bars()) o.Add(Desc(h));
    return o;
  }
  public static List<string> Watch(int seconds) { // visibilité relevée toutes les 20 ms
    Dictionary<IntPtr, long> since = new Dictionary<IntPtr, long>(); int shows = 0; long longest = 0;
    System.Diagnostics.Stopwatch w = System.Diagnostics.Stopwatch.StartNew();
    while (w.ElapsedMilliseconds < seconds * 1000L) {
      long now = w.ElapsedMilliseconds;
      foreach (IntPtr h in Bars()) {
        bool vis = IsWindowVisible(h);
        if (vis && !since.ContainsKey(h)) { since[h] = now; shows++; }
        else if (!vis && since.ContainsKey(h)) { longest = Math.Max(longest, now - since[h]); since.Remove(h); }
      }
      System.Threading.Thread.Sleep(20);
    }
    long end = w.ElapsedMilliseconds; List<string> o = new List<string>();
    foreach (KeyValuePair<IntPtr, long> e in since) { longest = Math.Max(longest, end - e.Value); o.Add(String.Format("encore visible en fin de releve : 0x{0:x}", e.Key.ToInt64())); }
    o.Insert(0, String.Format("apparitions={0} plus longue={1} ms", shows, longest));
    return o;
  }
  public static string Desc(IntPtr h) {
    RECT r; GetWindowRect(h, out r); RECT f; if (DwmGetWindowAttribute(h, 9, out f, 16) != 0) f = r;
    StringBuilder t = new StringBuilder(200), c = new StringBuilder(200); GetWindowText(h, t, 200); GetClassName(h, c, 200);
    uint pid; GetWindowThreadProcessId(h, out pid); int ex = GetWindowLong(h, -20);
    return String.Format("0x{0:x} pid {1} [{2},{3} {4}x{5}] cadre [{6},{7} {8}x{9}] vis={10} top={11} max={12} classe={13} titre={14}", h.ToInt64(), pid, r.l, r.t, r.r - r.l, r.b - r.t, f.l, f.t, f.r - f.l, f.b - f.t, IsWindowVisible(h), (ex & 8) != 0, IsZoomed(h), c, t);
  }
  public static List<string> Monitors() {
    List<string> o = new List<string>();
    EnumDisplayMonitors(IntPtr.Zero, IntPtr.Zero, delegate (IntPtr m, IntPtr dc, IntPtr r, IntPtr p) {
      MONITORINFOEX i = new MONITORINFOEX(); i.cbSize = Marshal.SizeOf(typeof(MONITORINFOEX));
      if (GetMonitorInfoW(m, ref i)) o.Add(String.Format("{0} bornes [{1},{2} {3}x{4}] travail [{5},{6} {7}x{8}] principal={9}", i.device, i.mon.l, i.mon.t, i.mon.r - i.mon.l, i.mon.b - i.mon.t, i.work.l, i.work.t, i.work.r - i.work.l, i.work.b - i.work.t, (i.flags & 1) != 0));
      return true; }, IntPtr.Zero);
    return o;
  }
  public static List<string> List(uint[] pids) {
    List<string> o = new List<string>(); int z = 0;
    EnumWindows(delegate (IntPtr h, IntPtr p) { z++; uint pid; GetWindowThreadProcessId(h, out pid); if (Array.IndexOf(pids, pid) >= 0) { StringBuilder t = new StringBuilder(200); GetWindowText(h, t, 200); if (t.Length > 0) o.Add("z" + z + " " + Desc(h)); } return true; }, IntPtr.Zero);
    return o;
  }
}
"@
[void][W]::SetProcessDpiAwarenessContext([IntPtr](-4))
$out = Join-Path $env:TEMP "berth-trial\test"
function Key([byte[]]$vks) { foreach ($v in $vks) { [W]::keybd_event($v, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 50 }; Start-Sleep -Milliseconds 60; [array]::Reverse($vks); foreach ($v in $vks) { [W]::keybd_event($v, 0, 2, [UIntPtr]::Zero) } }
switch ($cmd) {
  'shot' { # nom x y w h [largeur de sortie]
    $x = [int]$a[1]; $y = [int]$a[2]; $w = [int]$a[3]; $h = [int]$a[4]; $ow = if ($a.Count -gt 5) { [int]$a[5] } else { $w }
    $b = New-Object System.Drawing.Bitmap $w, $h; $g = [System.Drawing.Graphics]::FromImage($b); $g.CopyFromScreen($x, $y, 0, 0, $b.Size)
    if ($ow -ne $w) { $oh = [int]($h * $ow / $w); $s = New-Object System.Drawing.Bitmap $ow, $oh; $g2 = [System.Drawing.Graphics]::FromImage($s); $g2.InterpolationMode = 'HighQualityBicubic'; $g2.DrawImage($b, 0, 0, $ow, $oh); $b = $s }
    $b.Save("$out\$($a[0]).png"); "ok $($a[0])"
  }
  'wins' { $p = @(Get-Process -Name $a[0] -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.Id }); if ($p.Count -eq 0) { 'aucun processus' } else { [W]::List([uint32[]]$p) } }
  'fg' { [W]::Desc([W]::GetForegroundWindow()) }
  'idle' { # [seuil en s] : secondes depuis la dernière entrée (toute entrée, injectée comprise) ; sous le seuil ou en cas d'échec, refus (code 1) ; seuil invalide, code 2
    if ($a.Count -gt 0 -and $a[0] -notmatch '^[0-9]{1,9}$') { "seuil invalide : $($a[0])"; exit 2 }
    Add-Type -Name LastInput -Namespace BT -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)] public struct LII { public uint cbSize; public uint dwTime; }
[DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LII p);
public static long IdleMs() { var l = new LII(); l.cbSize = 8; if (!GetLastInputInfo(ref l)) return -1; return unchecked((uint)System.Environment.TickCount - l.dwTime); }
'@
    $ms = [BT.LastInput]::IdleMs()
    if ($ms -lt 0) { 'refus : GetLastInputInfo en erreur'; exit 1 }
    $s = [long][math]::Floor($ms / 1000)
    if ($a.Count -gt 0 -and $s -lt [long]$a[0]) { "refus : inactif depuis $s s, moins de $($a[0]) s"; exit 1 }
    "inactif depuis $s s"
  }
  'key' { Key ([byte[]]($a | ForEach-Object { [Convert]::ToByte($_, 16) })); 'ok' }
  'focus' { [void][W]::SetForegroundWindow([IntPtr][Convert]::ToInt64($a[0], 16)); Start-Sleep -Milliseconds 200; [W]::Desc([W]::GetForegroundWindow()) }
  'click' { [void][W]::SetCursorPos([int]$a[0], [int]$a[1]); Start-Sleep -Milliseconds 80; [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 40; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); 'ok' }
  'rclick' { [void][W]::SetCursorPos([int]$a[0], [int]$a[1]); Start-Sleep -Milliseconds 80; [W]::mouse_event(8, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 40; [W]::mouse_event(16, 0, 0, 0, [UIntPtr]::Zero); 'ok' }
  'drag' { # x1 y1 x2 y2
    $x1 = [int]$a[0]; $y1 = [int]$a[1]; $x2 = [int]$a[2]; $y2 = [int]$a[3]
    [void][W]::SetCursorPos($x1, $y1); Start-Sleep -Milliseconds 150; [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 200
    for ($i = 1; $i -le 20; $i++) { [void][W]::SetCursorPos([int]($x1 + ($x2 - $x1) * $i / 20), [int]($y1 + ($y2 - $y1) * $i / 20)); Start-Sleep -Milliseconds 25 }
    Start-Sleep -Milliseconds 250; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); 'ok'
  }
  'dragshot' { # nom x1 y1 x2 y2 cx cy cw ch : glisser et capturer la zone c en plein mouvement, à mi-course
    $x1 = [int]$a[1]; $y1 = [int]$a[2]; $x2 = [int]$a[3]; $y2 = [int]$a[4]; $cx = [int]$a[5]; $cy = [int]$a[6]; $cw = [int]$a[7]; $ch = [int]$a[8]
    $b = New-Object System.Drawing.Bitmap $cw, $ch; $g = [System.Drawing.Graphics]::FromImage($b)
    [void][W]::SetCursorPos($x1, $y1); Start-Sleep -Milliseconds 150; [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 200
    for ($i = 1; $i -le 30; $i++) { [void][W]::SetCursorPos([int]($x1 + ($x2 - $x1) * $i / 30), [int]($y1 + ($y2 - $y1) * $i / 30)); Start-Sleep -Milliseconds 16; if ($i -eq 15) { $g.CopyFromScreen($cx, $cy, 0, 0, $b.Size) } }
    Start-Sleep -Milliseconds 250; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); $b.Save("$out\$($a[0]).png"); "ok $($a[0])"
  }
  'mon' { [W]::Monitors() }
  'maximize' { [void][W]::ShowWindow([IntPtr][Convert]::ToInt64($a[0], 16), 3); Start-Sleep -Milliseconds 300; [W]::Desc([IntPtr][Convert]::ToInt64($a[0], 16)) } # SW_MAXIMIZE
  'close' { [void][W]::PostMessageW([IntPtr][Convert]::ToInt64($a[0], 16), 0x10, [IntPtr]::Zero, [IntPtr]::Zero); 'ok' } # WM_CLOSE, posté : n'attend pas la fenêtre
  'desk' { (New-Object -ComObject Shell.Application).ToggleDesktop(); 'ok' }
  'taskbars' { [W]::Taskbars() } # lecture seule
  'watchbar' { [W]::Watch([int]$a[0]) } # secondes
  'down' { [W]::keybd_event([Convert]::ToByte($a[0], 16), 0, 0, [UIntPtr]::Zero); 'ok' } # touche enfoncée, code hexa
  'up' { [W]::keybd_event([Convert]::ToByte($a[0], 16), 0, 2, [UIntPtr]::Zero); 'ok' } # touche relâchée, code hexa
  'press' { [void][W]::SetCursorPos([int]$a[0], [int]$a[1]); Start-Sleep -Milliseconds 150; [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); 'ok' } # bouton principal enfoncé en x y
  'release' { [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); 'ok' } # bouton principal relâché là où est le pointeur
  'move' { [void][W]::SetCursorPos([int]$a[0], [int]$a[1]); 'ok' }
}
