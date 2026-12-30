param([string]$Exe = "$PSScriptRoot\..\dist\Lumi.exe")
$ErrorActionPreference = 'Stop'
if (-not ('LumiProbe' -as [type])) {
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LumiProbe {
 [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string caption);
 [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] public static extern int GetWindowLongW(IntPtr h,int n);
 [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
 [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint msg,IntPtr w,IntPtr l);
}
'@
}
function Find-LumiWindow { [LumiProbe]::FindWindow('Winny.Lumi.4',$null) }
if ((Find-LumiWindow) -ne [IntPtr]::Zero){throw 'Keluar dari Lumi sebelum uji.'}
$p=Start-Process -FilePath $Exe -PassThru
$ownerId=[uint32]0
try {
  for ($i=0; $i -lt 100; $i++){
    Start-Sleep -Milliseconds 100
    $h=Find-LumiWindow
    if ($p.HasExited){throw 'Proses berhenti saat mulai'}
    if ([LumiProbe]::IsWindowVisible($h)){break}
  }
  [void][LumiProbe]::GetWindowThreadProcessId($h,[ref]$ownerId)
  if ($ownerId -ne $p.Id -or ![LumiProbe]::IsWindowVisible($h)){throw 'Jendela tidak terlihat. Tutup fullscreen lalu ulangi.'}
  $styles=[LumiProbe]::GetWindowLongW($h,-20)
  if (($styles -band 0x08080088) -ne 0x08080088){throw 'Gaya jendela tidak sesuai'}
  $second=Start-Process -FilePath $Exe -PassThru
  if (!$second.WaitForExit(5000) -or $p.HasExited){throw 'Instans kedua tidak sesuai'}
  Write-Output 'Jendela muncul, gaya sesuai dan instans tunggal.'
} finally {
  if ($ownerId -eq $p.Id -and !$p.HasExited){
    [void][LumiProbe]::PostMessageW($h,16,[IntPtr]::Zero,[IntPtr]::Zero)
    if (!$p.WaitForExit(5000)){throw 'Proses belum keluar'}
  }
}
