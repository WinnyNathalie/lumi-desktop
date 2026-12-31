# Read only process counters for one Lumi instance. No files or network.
$ErrorActionPreference='Stop'
$items=@(Get-Process -Name Lumi -ErrorAction SilentlyContinue)
if ($items.Count -ne 1) { throw 'Jalankan satu Lumi.exe terlebih dahulu.' }
$p=$items[0]
$cores=[Environment]::ProcessorCount
$answers=foreach($stage in @('Diam, jauhkan kursor','Arahkan kursor ke Lumi','Buka menu klik kanan dan biarkan terbuka','Tutup menu dan jauhkan kursor')){
 Write-Host "$stage - mulai dalam 4 detik"
 Start-Sleep -Seconds 4
 $p.Refresh()
 $prior=$p.TotalProcessorTime.TotalSeconds
 $watch=[Diagnostics.Stopwatch]::StartNew()
 $last=0
 $samples=foreach($i in 1..10){
  Start-Sleep -Seconds 1
  $p.Refresh()
  if ($p.HasExited) { throw 'Lumi sudah keluar.' }
  $t=$watch.Elapsed.TotalSeconds
  $cpu=$p.TotalProcessorTime.TotalSeconds
  100*($cpu-$prior)/($t-$last)/$cores
  $last=$t
  $prior=$cpu
 }
 $summary=$samples | Measure-Object -Average -Maximum
 [pscustomobject]@{Tahap=$stage;CPU_Persen=[math]::Round($summary.Average,2);Puncak_Persen=[math]::Round($summary.Maximum,2)}
}
$answers|Format-Table -AutoSize
