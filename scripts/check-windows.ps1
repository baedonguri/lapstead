# The windows that scripts/check-windows.mjs moves. Reads one command a line and answers each with a line of JSON.
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class Native {
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr context);
  [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string type, string title);
  [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
  [DllImport("user32.dll")] static extern bool PostMessage(IntPtr window, uint message, IntPtr w, IntPtr l);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettings(ref Mode mode, uint flags);
  [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Mode {
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Device;
    public ushort Spec, Driver, Size, Extra;
    public uint Fields;
    public int X, Y;
    public uint Orientation, FixedOutput;
    public short Color, Duplex, YResolution, TrueType, Collate;
    [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string Form;
    public ushort LogPixels;
    public uint Bits, Width, Height, Flags, Frequency, IcmMethod, IcmIntent, Media, Dither, Reserved1, Reserved2, PanWidth, PanHeight;
  }
  public static int Resize(uint width, uint height) {
    var mode = new Mode { Size = (ushort)Marshal.SizeOf(typeof(Mode)), Fields = 0x180000, Width = width, Height = height };
    return ChangeDisplaySettings(ref mode, 0);
  }
  [ComImport, Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
  interface IDesktopWallpaper {
    void SetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string monitor, [MarshalAs(UnmanagedType.LPWStr)] string file);
    [return: MarshalAs(UnmanagedType.LPWStr)] string GetWallpaper([MarshalAs(UnmanagedType.LPWStr)] string monitor);
    [return: MarshalAs(UnmanagedType.LPWStr)] string GetMonitorDevicePathAt(uint index);
  }
  public static string Wallpaper() {
    var desktop = (IDesktopWallpaper)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("C2CF3110-460E-4FC1-B9D0-8A1C0C9CC4BD")));
    return desktop.GetWallpaper(desktop.GetMonitorDevicePathAt(0));
  }
  public static bool Shows(string title) { return IsWindowVisible(FindWindow("Tauri Window", title)); }
  public static bool Close(string title) { return PostMessage(FindWindow("Tauri Window", title), 0x10, IntPtr.Zero, IntPtr.Zero); }
}
'@
[void][Native]::SetProcessDpiAwarenessContext([IntPtr]-4) # Per monitor, so the numbers are real pixels.

$forms = @{}
function Open-Form($name, $x, $y, $w, $h) {
  $form = New-Object System.Windows.Forms.Form
  $form.Text = "Lapstead check $name"
  $form.StartPosition = 'Manual'
  $form.Bounds = New-Object System.Drawing.Rectangle $x, $y, $w, $h
  $form.Show()
  $forms[$name] = $form
}

function Invoke-Line($line) {
  $name, $rest = $line.Split(' ', 2)
  switch ($name) {
    'open' { $n, $x, $y, $w, $h = $rest.Split(' '); Open-Form $n $x $y $w $h; return $true }
    'move' {
      $n, $x, $y, $w, $h = $rest.Split(' ')
      $forms[$n].WindowState = 'Normal'
      $forms[$n].SetBounds($x, $y, $w, $h)
      return $true
    }
    'end' { $forms[$rest].Close(); return $true }
    'resolution' {
      $w, $h = $rest.Split(' ')
      $answer = [Native]::Resize($w, $h)
      if ($answer -ne 0) { throw "Windows refused the resolution: $answer" }
      return $true
    }
    'maximize' { $forms[$rest].WindowState = 'Maximized'; return $true }
    'frame' { $b = $forms[$rest].Bounds; return @($b.X, $b.Y, $b.Width, $b.Height) }
    'state' { return "$($forms[$rest].WindowState)" }
    'screens' { return @([System.Windows.Forms.Screen]::AllScreens | ForEach-Object { "$($_.DeviceName) $($_.Bounds)" }) }
    'wallpaper' { return [Native]::Wallpaper() }
    'shows' { return [Native]::Shows($rest) }
    'close' { return [Native]::Close($rest) }
    'press' {
      # Ctrl, Alt and a key.
      $keys = @(0x11, 0x12, [int][char]$rest)
      foreach ($key in $keys) { [Native]::keybd_event($key, 0, 0, [UIntPtr]::Zero) }
      [array]::Reverse($keys)
      foreach ($key in $keys) { [Native]::keybd_event($key, 0, 2, [UIntPtr]::Zero) }
      return $true
    }
    'notices' {
      [void][Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime]
      $shown = [Windows.UI.Notifications.ToastNotificationManager]::History.GetHistory($rest)
      return @($shown | ForEach-Object { $_.Content.InnerText })
    }
  }
}

$in = New-Object System.IO.StreamReader ([Console]::OpenStandardInput())
$script:next = $in.ReadLineAsync()
$timer = New-Object System.Windows.Forms.Timer
$timer.Interval = 30
$timer.Add_Tick({
  while ($script:next.IsCompleted) {
    $line = $script:next.Result
    if ($null -eq $line) { [System.Windows.Forms.Application]::Exit(); return }
    try { $answer = @{ value = (Invoke-Line $line) } } catch { $answer = @{ error = "$_" } }
    [Console]::Out.WriteLine((ConvertTo-Json $answer -Compress))
    $script:next = $in.ReadLineAsync()
  }
})
$timer.Start()
[System.Windows.Forms.Application]::Run()
