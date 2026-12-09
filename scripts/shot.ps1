param(
  [string]$Exe = "target\debug\cctv-toolbox.exe",
  [string]$Out = "$env:TEMP\cctv_shot.png",
  [int]$WaitMs = 4000
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win32Shot {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
[void][Win32Shot]::SetProcessDPIAware()
$p = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Milliseconds $WaitMs
$p.Refresh()
if ($p.HasExited) { "PROCESS EXITED EARLY code=$($p.ExitCode)"; exit 1 }
$h = $p.MainWindowHandle
"hwnd=$h title=$($p.MainWindowTitle)"
if ($h -eq [IntPtr]::Zero) { "NO WINDOW HANDLE" ; $p.Kill(); exit 1 }
[void][Win32Shot]::SetForegroundWindow($h)
Start-Sleep -Milliseconds 800
$r = New-Object Win32Shot+RECT
[void][Win32Shot]::GetWindowRect($h, [ref]$r)
$w = $r.Right - $r.Left; $ht = $r.Bottom - $r.Top
"rect=$($r.Left),$($r.Top) size=${w}x${ht}"
if ($w -le 0 -or $ht -le 0) { "BAD RECT"; $p.Kill(); exit 1 }
$bmp = New-Object System.Drawing.Bitmap($w, $ht)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($r.Left, $r.Top, 0, 0, (New-Object System.Drawing.Size($w, $ht)))
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
"SAVED $Out $((Get-Item $Out).Length) bytes"
$p.Kill()
"killed"
