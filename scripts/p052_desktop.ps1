# Run after the scanner benchmark, with the current desktop build and no existing instance.
$ErrorActionPreference = 'Stop'
if (Get-Process -Name privacybro -ErrorAction SilentlyContinue) { throw 'Close PrivacyBro before measuring startup.' }
$results = foreach ($trial in 1..3) {
    $watch = [Diagnostics.Stopwatch]::StartNew()
    $app = Start-Process -FilePath "$PWD/src-tauri/target/debug/privacybro.exe" -PassThru
    try {
        do {
            Start-Sleep -Milliseconds 15
            $app.Refresh()
            if ($app.HasExited -or $watch.Elapsed.TotalSeconds -gt 45) { throw 'Window unavailable' }
        } until ($app.MainWindowHandle -ne 0)
        $windowMs = $watch.Elapsed.TotalMilliseconds
        Start-Sleep -Seconds 4
        $tree = Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'"
        $ids = @($app.Id)
        do {
            $children = @($tree | Where-Object { $_.ParentProcessId -in $ids -and $_.ProcessId -notin $ids })
            foreach ($child in $children) { $ids += $child.ProcessId }
        } while ($children.Count)
        if ($ids.Count -lt 2) { throw 'WebView2 missing' }
        $before = Get-Process -Id $ids
        $startCpu = ($before | Measure-Object CPU -Sum).Sum
        $idle = [Diagnostics.Stopwatch]::StartNew()
        Start-Sleep -Seconds 15
        $after = Get-Process -Id $ids
        $cpu = ($after | Measure-Object CPU -Sum).Sum - $startCpu
        [PSCustomObject]@{
            trial = $trial
            windowMs = $windowMs
            processes = $ids.Count
            idleSeconds = $idle.Elapsed.TotalSeconds
            cpuPercent = 100 * $cpu / $idle.Elapsed.TotalSeconds / [Environment]::ProcessorCount
            workingMiB = ($after | Measure-Object WorkingSet64 -Sum).Sum / 1MB
            privateMiB = ($after | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
        }
    } finally {
        if (!$app.HasExited) {
            $null = $app.CloseMainWindow()
            if (!$app.WaitForExit(10000)) { throw 'Benchmark window did not close' }
        }
    }
}
$results | ConvertTo-Json | Set-Content .checks/p052/desktop.json -Encoding utf8
$results | Format-Table
