param([Parameter(Mandatory)][int]$ProcessId,[ValidateSet('idle','walking','music','hidden')][string]$Scenario='idle')
$ErrorActionPreference='Stop'
Write-Host "Pastikan Lumi sudah dalam mode $Scenario. Pemanasan 30 detik."
Start-Sleep 30
$proc=Get-Process -Id $ProcessId
$start=$proc.TotalProcessorTime.TotalSeconds
$clock=[Diagnostics.Stopwatch]::StartNew()
$rows=foreach($i in 1..60){
  Start-Sleep 1
  $proc.Refresh()
  if($proc.HasExited){throw 'Lumi berhenti'}
  [pscustomobject]@{WS=$proc.WorkingSet64/1MB;Private=$proc.PrivateMemorySize64/1MB;Handles=$proc.HandleCount}
}
$elapsed=$clock.Elapsed.TotalSeconds
$cpu=$proc.TotalProcessorTime.TotalSeconds-$start
[pscustomobject]@{
 Scenario=$Scenario
 Seconds=$elapsed
 CpuPercent=100*$cpu/$elapsed/[Environment]::ProcessorCount
 CpuSeconds=$cpu
 MeanWorkingSetMiB=($rows|Measure-Object WS -Average).Average
 PeakWorkingSetMiB=($rows|Measure-Object WS -Maximum).Maximum
 MeanPrivateMiB=($rows|Measure-Object Private -Average).Average
 HandlesStart=$rows[0].Handles
 HandlesEnd=$rows[-1].Handles
}
