# Run the built engine with isolated preferences and a bounded lifetime.
[CmdletBinding()]
param(
    [string] $Exe = (Join-Path $PSScriptRoot '..\apps\fx\target\release\driftdock-fx.exe'),
    [ValidateRange(3, 1700)][int] $Seconds = 3,
    [switch] $Measure,
    [ValidateSet('bottom','left','right')][string] $TestDock,
    [ValidatePattern('^(all|[0-9]{1,2})$')][string] $ShowSkills,
    [ValidateRange(0, 60)][int] $Warmup = 8,
    [string] $Settings = '{}'
)
$ErrorActionPreference = 'Stop'
$root = Join-Path ([IO.Path]::GetTempPath()) ("DriftDock-smoke-" + [guid]::NewGuid().ToString('N'))
$profile = New-Item -ItemType Directory -Path (Join-Path $root 'DriftDock')
[IO.File]::WriteAllText((Join-Path $profile.FullName 'settings.json'), $Settings)
$log = Join-Path $profile.FullName 'logs\fx.log'
Write-Output "Log $log"
$original = $env:APPDATA, $env:LOCALAPPDATA
try {
    $env:APPDATA = $root
    $env:LOCALAPPDATA = $root
    $duration = $Seconds + $Warmup + 2
    $flags = @("--smoke-seconds=$duration")
    if ($TestDock) { $flags += "--test-dock=$TestDock" }
    if ($ShowSkills) { $flags += "--show-skills=$ShowSkills" }
    $fx = Start-Process -FilePath (Resolve-Path -LiteralPath $Exe).Path -WindowStyle Hidden -ArgumentList $flags -PassThru
} finally {
    $env:APPDATA, $env:LOCALAPPDATA = $original
}
if ($Warmup -gt 0) { Start-Sleep -Seconds $Warmup }
$fx.Refresh()
if ($fx.HasExited) { throw 'FX exited before measurement' }
if ($Warmup -gt 0 -and (!(Test-Path -LiteralPath $log) -or !(Select-String -Quiet -LiteralPath $log -Pattern 'adapter:'))) {
    throw 'FX did not initialize the adapter before measurement. Increase -Warmup.'
}
$clock = [Diagnostics.Stopwatch]::StartNew()
$cpu = $fx.TotalProcessorTime.TotalSeconds
$gpu = [Collections.Generic.List[double]]::new()
while ($clock.Elapsed.TotalSeconds -lt $Seconds) {
    if ($fx.HasExited) { throw "Early exit ($($fx.ExitCode))" }
    Start-Sleep -Milliseconds ([Math]::Min(1000, [Math]::Ceiling(1000 * ($Seconds - $clock.Elapsed.TotalSeconds))))
    if ($Measure) {
        try {
            $engines = Get-CimInstance -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine -Filter "Name LIKE 'pid_$($fx.Id)_%'" |
                Where-Object { $_.Name -like "pid_$($fx.Id)_*" -and $_.Name -like '*engtype_3D*' }
            if ($engines) { $gpu.Add(($engines | Measure-Object -Property UtilizationPercentage -Maximum).Maximum) }
        } catch { Write-Warning 'GPU counter unavailable' }
    }
}
$fx.Refresh()
if ($fx.HasExited) { throw 'FX did not survive the smoke interval' }
$load = 100 * ($fx.TotalProcessorTime.TotalSeconds - $cpu) / ([Environment]::ProcessorCount * $clock.Elapsed.TotalSeconds)
$gpuMean = if ($gpu.Count) { ($gpu | Measure-Object -Average).Average } else { 'n/a' }
Write-Output ("Duration {0:N1}s, CPU {1:N3}%, RAM {2:N1} MiB, GPU 3D {3}% ({4} samples)" -f $clock.Elapsed.TotalSeconds, $load, ($fx.WorkingSet64/1MB), $gpuMean, $gpu.Count)
if (!$fx.WaitForExit(15000) -or $fx.ExitCode -ne 0) { throw 'FX shutdown failed' }
$content = Get-Content -LiteralPath $log -Raw
if ($content -notmatch 'adapter:' -or $content -notmatch 'smoke timer complete' -or
    $content -match '(?i)\b(panic|stopped:|failed|error|unavailable)\b') { throw "Inspect $log" }
Write-Output 'FX smoke OK'
