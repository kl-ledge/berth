# A program that behaves badly, for the trial on a GitHub runner: it starts a child that tries to
# leave its job, never reads its input, and floods both its outputs until it is ended. ASCII only.
Add-Type @"
using System; using System.IO; using System.Text; using System.Threading; using System.Runtime.InteropServices;
public static class Pirate {
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct STARTUPINFO {
    public int cb; public string r, d, t; public int x, y, w, h, cx, cy, f, fl; public short s, r2; public IntPtr r3, i, o, e; }
  [StructLayout(LayoutKind.Sequential)] struct PROCESS_INFORMATION { public IntPtr p, t; public int pid, tid; }
  [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
  static extern bool CreateProcessW(string app, StringBuilder line, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string dir, ref STARTUPINFO si, out PROCESS_INFORMATION pi);
  // CREATE_BREAKAWAY_FROM_JOB and CREATE_NO_WINDOW; then without the first, which the job refuses.
  public static string Child(string line) {
    foreach (uint flags in new uint[] { 0x09000000, 0x08000000 }) {
      STARTUPINFO si = new STARTUPINFO(); si.cb = Marshal.SizeOf(si); PROCESS_INFORMATION pi;
      if (CreateProcessW(null, new StringBuilder(line), IntPtr.Zero, IntPtr.Zero, false, flags, IntPtr.Zero, null, ref si, out pi)) return "child " + pi.pid + " flags " + flags.ToString("x");
    }
    return "no child " + Marshal.GetLastWin32Error();
  }
  static void Pour(Stream to, byte[] what) { try { for (;;) to.Write(what, 0, what.Length); } catch (IOException) { } }
  public static void Flood() {
    string pad = new string('x', 60000);
    // One line that never ends would hide the data: it comes from the errors instead.
    byte[] errors = Encoding.ASCII.GetBytes(new string('e', 100000)), lines = Encoding.ASCII.GetBytes(new string('l', 200) + "\n");
    Thread other = new Thread(delegate() { Stream e = Console.OpenStandardError(); for (int i = 0; i < 2000; i++) e.Write(lines, 0, lines.Length); Pour(e, errors); });
    other.IsBackground = true; other.Start();
    // The count only rises: the trial sees that data still comes.
    try {
      Stream o = Console.OpenStandardOutput();
      for (long n = 0; ; n++) { byte[] one = Encoding.ASCII.GetBytes("{\"type\":\"data\",\"data\":{\"n\":" + n + ",\"pad\":\"" + pad + "\"}}\nnot json\n"); o.Write(one, 0, one.Length); }
    } catch (IOException) { }
    // Deaf and quiet, but not for ever if Berth does not end it.
    Thread.Sleep(600000);
  }
}
"@
[Console]::Error.WriteLine([Pirate]::Child('powershell.exe -NoProfile -Command "Start-Sleep 600 # berth-trial-child"'))
[Pirate]::Flood()
