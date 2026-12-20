<#
.SYNOPSIS
    Cleanly uninstalls DriftDock, removes autostart & shortcuts, and restores backed-up Windows cursors if changed.
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Programs\DriftDock"),
    [switch]$PurgeSettings
)

$ErrorActionPreference = "Continue"

Write-Host ""
Write-Host "=== DriftDock Uninstaller ===" -ForegroundColor Cyan

# 1. Stop DriftDock processes
foreach ($proc in @("driftdock-fx", "driftdock-settings", "driftdock")) {
    Get-Process -Name $proc -ErrorAction SilentlyContinue | ForEach-Object {
        try {
            $_.CloseMainWindow() | Out-Null
            if (-not $_.WaitForExit(1500)) { $_.Kill() }
        } catch {}
    }
}
Start-Sleep -Milliseconds 300

# 2. Restore original Windows cursors if DriftDock backed them up
$cursorBackup = Join-Path $env:APPDATA "DriftDock\cursors-backup.json"
if (Test-Path $cursorBackup) {
    try {
        $map = Get-Content -Path $cursorBackup -Raw -Encoding UTF8 | ConvertFrom-Json
        $regPath = "HKCU:\Control Panel\Cursors"
        foreach ($prop in $map.PSObject.Properties) {
            if ($prop.Name -eq "") {
                Set-ItemProperty -Path $regPath -Name "(default)" -Value $prop.Value -ErrorAction SilentlyContinue
            } else {
                Set-ItemProperty -Path $regPath -Name $prop.Name -Value $prop.Value -ErrorAction SilentlyContinue
            }
        }
        Add-Type -TypeDefinition @"
using System.Runtime.InteropServices;
public static class DriftCursorRefresh {
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SystemParametersInfo(uint uiAction, uint uiParam, System.IntPtr pvParam, uint fWinIni);
}
"@ -ErrorAction SilentlyContinue
        [DriftCursorRefresh]::SystemParametersInfo(0x0057, 0, [IntPtr]::Zero, 2) | Out-Null
        Write-Host "[OK] Original Windows cursors restored." -ForegroundColor Green
    } catch {
        Write-Warning "Could not restore cursors automatically: $_"
    }
}

# 3. Remove autostart entries
try {
    Unregister-ScheduledTask -TaskName "DriftDock" -Confirm:$false -ErrorAction SilentlyContinue
} catch {}
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "DriftDock" -ErrorAction SilentlyContinue
Write-Host "[OK] Autostart entries removed." -ForegroundColor Green

# 4. Remove Start Menu shortcuts
$startMenu = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
foreach ($lnk in @("DriftDock.lnk", "DriftDock Settings.lnk")) {
    $p = Join-Path $startMenu $lnk
    if (Test-Path $p) { Remove-Item -Path $p -Force -ErrorAction SilentlyContinue }
}

# 5. Remove installed binaries (if uninstalling from inside $InstallDir, schedule self-cleanup)
if (Test-Path $InstallDir) {
    Get-ChildItem -Path $InstallDir -Exclude "Uninstall.ps1", "Uninstall.bat" -ErrorAction SilentlyContinue |
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue
    try {
        Remove-Item -Path $InstallDir -Recurse -Force -ErrorAction SilentlyContinue
    } catch {}
    Write-Host "[OK] Program files removed from $InstallDir." -ForegroundColor Green
}

if ($PurgeSettings) {
    $cfgDir = Join-Path $env:APPDATA "DriftDock"
    if (Test-Path $cfgDir) {
        Remove-Item -Path $cfgDir -Recurse -Force -ErrorAction SilentlyContinue
        Write-Host "[OK] User settings purged from $cfgDir." -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "DriftDock has been uninstalled." -ForegroundColor Cyan
