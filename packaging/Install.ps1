<#
.SYNOPSIS
    Installs DriftDock (dock + seasonal atmospheric FX + Settings GUI) for the current Windows user.
    No Administrator privileges required.
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\DriftDock"),
    [switch]$NoAutostart,
    [switch]$NoLaunch
)

$ErrorActionPreference = "Stop"
$SourceDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$requiredBins = @("driftdock.exe", "driftdock-settings.exe", "driftdock-fx.exe")
$runtimeManifest = Join-Path $SourceDir 'vc-runtime.txt'
if (Test-Path -LiteralPath $runtimeManifest -PathType Leaf) {
    foreach ($dll in (Get-Content -LiteralPath $runtimeManifest)) {
        if ($dll -notmatch '^(?:vcruntime|msvcp|msvcr|concrt|vcomp|vccorlib)\d[\w]*\.dll$') {
            throw "Invalid CRT file name in vc-runtime.txt: $dll"
        }
        $requiredBins += $dll
    }
}
foreach ($bin in $requiredBins) {
    if (-not (Test-Path -LiteralPath (Join-Path $SourceDir $bin) -PathType Leaf)) {
        throw "Missing required file next to Install.ps1: $bin"
    }
}

Write-Host ""
Write-Host "=== DriftDock Installer ===" -ForegroundColor Cyan
Write-Host "Target folder: $InstallDir"

# 1. Stop any running DriftDock processes cleanly
foreach ($proc in @("driftdock-fx", "driftdock-settings", "driftdock")) {
    Get-Process -Name $proc -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            $_.CloseMainWindow() | Out-Null
            if (-not $_.WaitForExit(1500)) { $_.Kill() }
        } catch {}
    }
}
Start-Sleep -Milliseconds 300

# 2. Copy binaries & assets
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null

foreach ($bin in $requiredBins) {
    Copy-Item -LiteralPath (Join-Path $SourceDir $bin) -Destination (Join-Path $InstallDir $bin) -Force
}

foreach ($extra in @("Uninstall.ps1", "Uninstall.bat", "LICENSE", "NOTICE", "README.md")) {
    $src = Join-Path $SourceDir $extra
    if (Test-Path $src) {
        Copy-Item -Path $src -Destination (Join-Path $InstallDir $extra) -Force
    }
}

foreach ($folder in @("cursors", "seasons")) {
    $srcFolder = Join-Path $SourceDir $folder
    if (Test-Path $srcFolder) {
        $dstFolder = Join-Path $InstallDir $folder
        New-Item -ItemType Directory -Path $dstFolder -Force | Out-Null
        Copy-Item -Path (Join-Path $srcFolder "*") -Destination $dstFolder -Recurse -Force
    }
}

# 3. Create Start Menu shortcuts
try {
    $startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
    $wsh = New-Object -ComObject WScript.Shell

    $dockLnk = $wsh.CreateShortcut((Join-Path $startMenu "DriftDock.lnk"))
    $dockLnk.TargetPath = Join-Path $InstallDir "driftdock.exe"
    $dockLnk.WorkingDirectory = $InstallDir
    $dockLnk.Description = "DriftDock — Seasonal Desktop Dock & Atmosphere"
    $dockLnk.Save()

    $settingsLnk = $wsh.CreateShortcut((Join-Path $startMenu "DriftDock Settings.lnk"))
    $settingsLnk.TargetPath = Join-Path $InstallDir "driftdock-settings.exe"
    $settingsLnk.WorkingDirectory = $InstallDir
    $settingsLnk.Description = "DriftDock Settings & Seasons"
    $settingsLnk.Save()
    Write-Host "[OK] Start Menu shortcuts created." -ForegroundColor Green
} catch {
    Write-Warning "Could not create Start Menu shortcuts: $_"
}

# 4. Register instant user-level Logon Scheduled Task (avoids Windows' 15-20s HKCU\Run delay)
if (-not $NoAutostart) {
    try {
        $taskName = "DriftDock"
        $action = New-ScheduledTaskAction -Execute (Join-Path $InstallDir "driftdock.exe") -WorkingDirectory $InstallDir
        $trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
        $settings = New-ScheduledTaskSettingsSet `
            -AllowStartIfOnBatteries `
            -DontStopIfGoingOnBatteries `
            -ExecutionTimeLimit ([TimeSpan]::Zero) `
            -Priority 4 `
            -MultipleInstances IgnoreNew
        Register-ScheduledTask `
            -TaskName $taskName `
            -Action $action `
            -Trigger $trigger `
            -Settings $settings `
            -Description "Instant login startup for DriftDock" `
            -Force | Out-Null
        Write-Host "[OK] Instant Logon autostart registered (Scheduled Task: DriftDock)." -ForegroundColor Green
    } catch {
        Write-Warning "Could not register Scheduled Task (falling back to HKCU\Run): $_"
        Set-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "DriftDock" -Value "`"$(Join-Path $InstallDir 'driftdock.exe')`""
    }
}

# 5. Launch DriftDock
if (-not $NoLaunch) {
    Start-Process -FilePath (Join-Path $InstallDir "driftdock.exe") -WorkingDirectory $InstallDir
    Write-Host "[OK] DriftDock launched!" -ForegroundColor Green
}

Write-Host ""
Write-Host "Installation complete." -ForegroundColor Cyan
Write-Host "To uninstall cleanly at any time, run: $(Join-Path $InstallDir 'Uninstall.bat')"
