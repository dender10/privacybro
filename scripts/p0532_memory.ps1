# Only include descendants of this test process. The sampler runs in PowerShell.
param([int]$RootId)
$ErrorActionPreference='Stop'
$children = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe' OR Name='python.exe'"
$ids = @($RootId)
do {
    $next = @($children | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids })
    foreach ($item in $next) { $ids += $item.ProcessId }
} while ($next.Count)
$all = Get-Process -Id $ids
$workers = @($all | Where-Object { $_.ProcessName -eq "python" })
if (!($all | Where-Object { $_.ProcessName -eq "msedgewebview2" })) { throw 'Missing WebView' }
[ordered]@{
    totalPrivate = ($all | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
    totalWorking = ($all | Measure-Object WorkingSet64 -Sum).Sum / 1MB
    workerPrivate = ($workers | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
    workerWorking = ($workers | Measure-Object WorkingSet64 -Sum).Sum / 1MB
    largestWorkerPeak = ($workers | Measure-Object PeakWorkingSet64 -Maximum).Maximum / 1MB
    processes = $ids.Count
} | ConvertTo-Json -Compress
