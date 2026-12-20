<#
.SYNOPSIS
    Packages pre-built DriftDock release binaries, assets, presets, and installers into a GitHub Release ZIP + SHA256.
.NOTES
    Requires Visual Studio's MSVC x64 build tools to inspect imports. Any required
    VC runtime files are copied from the Visual Studio REDIST tree.
#>
[CmdletBinding()]
param(
    [string]$Version = "1.4.0"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$DistRoot = Join-Path $RepoRoot "dist"
$PackageName = "DriftDock-v$Version-win64"
$StageDir = Join-Path $DistRoot $PackageName
$ZipPath = Join-Path $DistRoot "$PackageName.zip"
$HashPath = "$ZipPath.sha256"

$DockBin = Join-Path $RepoRoot "target\release\muelle.exe"
$SettingsBin = Join-Path $RepoRoot "target\release\muelle-settings.exe"
$FxBin = Join-Path $RepoRoot "apps\fx\target\release\driftdock-fx.exe"

foreach ($bin in @($DockBin, $SettingsBin, $FxBin)) {
    if (-not (Test-Path $bin)) {
        throw "Release binary not found: $bin (build release binaries first)"
    }
}

. (Join-Path $PSScriptRoot 'VcRuntime.ps1')
$runtimeFiles = @(Get-VcRuntimeFiles -Binaries @($DockBin, $SettingsBin, $FxBin))

if (Test-Path $StageDir) { Remove-Item -Path $StageDir -Recurse -Force }
if (Test-Path $ZipPath) { Remove-Item -Path $ZipPath -Force }
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

# Binaries with unified DriftDock names
Copy-Item $DockBin (Join-Path $StageDir "driftdock.exe") -Force
Copy-Item $SettingsBin (Join-Path $StageDir "driftdock-settings.exe") -Force
Copy-Item $FxBin (Join-Path $StageDir "driftdock-fx.exe") -Force
foreach ($runtime in $runtimeFiles) {
    Copy-Item -LiteralPath $runtime -Destination $StageDir -Force
}
# Let the per-user installer validate the same DLLs that were staged for the ZIP.
$runtimeNames = @($runtimeFiles | ForEach-Object { Split-Path -Leaf $_ })
[IO.File]::WriteAllLines((Join-Path $StageDir 'vc-runtime.txt'), [string[]]$runtimeNames)

# Universal cursor pack & seasonal JSON presets
$CursorsSrc = Join-Path $RepoRoot "assets\cursors\winter"
if (Test-Path $CursorsSrc) {
    $CursorsDst = Join-Path $StageDir "cursors\winter"
    New-Item -ItemType Directory -Path $CursorsDst -Force | Out-Null
    Copy-Item (Join-Path $CursorsSrc "*") $CursorsDst -Force
}

$SeasonsSrc = Join-Path $RepoRoot "packaging\seasons"
if (Test-Path $SeasonsSrc) {
    $SeasonsDst = Join-Path $StageDir "seasons"
    New-Item -ItemType Directory -Path $SeasonsDst -Force | Out-Null
    Copy-Item (Join-Path $SeasonsSrc "*.json") $SeasonsDst -Force
}

# Installers & legal/docs
foreach ($script in @("Install.bat", "Install.ps1", "Uninstall.bat", "Uninstall.ps1")) {
    Copy-Item (Join-Path $RepoRoot "packaging\$script") (Join-Path $StageDir $script) -Force
}
foreach ($doc in @("LICENSE", "NOTICE", "README.md", "CHANGELOG.md")) {
    $src = Join-Path $RepoRoot $doc
    if (Test-Path $src) {
        Copy-Item $src (Join-Path $StageDir $doc) -Force
    }
}

Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $ZipPath -Force
$hash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $PackageName.zip" | Set-Content -Path $HashPath -Encoding ASCII

$sizeMb = [Math]::Round((Get-Item $ZipPath).Length / 1MB, 2)
Write-Host "[OK] Packaged: $ZipPath ($sizeMb MB)" -ForegroundColor Green
Write-Host "[OK] SHA256:   $hash" -ForegroundColor Cyan
