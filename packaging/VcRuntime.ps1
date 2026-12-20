$VcRuntimePattern = '^(?:vcruntime|msvcp|msvcr|concrt|vcomp|vccorlib)\d[\w]*\.dll$'

function Get-VcRuntimeFiles {
    param([string[]]$Binaries)

    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path -LiteralPath $vswhere -PathType Leaf)) {
        throw 'Visual Studio Build Tools with the MSVC x64 toolset are required to inspect release imports.'
    }

    $vcRoot = $env:VCINSTALLDIR
    if (-not $vcRoot) {
        $installPath = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
        if ($LASTEXITCODE -ne 0 -or -not $installPath) {
            throw 'Could not locate Visual Studio with the MSVC x64 toolset.'
        }
        $vcRoot = Join-Path $installPath 'VC'
    }

    $toolsRoot = $env:VCToolsInstallDir
    if (-not $toolsRoot) {
        $toolsVersion = (Get-Content -LiteralPath (Join-Path $vcRoot 'Auxiliary\Build\Microsoft.VCToolsVersion.default.txt') -Raw).Trim()
        $toolsRoot = Join-Path $vcRoot "Tools\MSVC\$toolsVersion"
    }
    $dumpbin = Join-Path $toolsRoot 'bin\Hostx64\x64\dumpbin.exe'

    $redistRoot = $env:VCToolsRedistDir
    if (-not $redistRoot) {
        $redistBase = Join-Path $vcRoot 'Redist\MSVC'
        $redistRoot = Get-ChildItem -LiteralPath $redistBase -Directory -ErrorAction SilentlyContinue |
            Where-Object Name -Match '^\d+\.\d+\.\d+$' |
            Sort-Object { [version]$_.Name } -Descending |
            Select-Object -First 1 -ExpandProperty FullName
        if (-not $redistRoot) { $redistRoot = Join-Path $redistBase 'v143' }
    }
    # Take redistributables from one x64 CRT directory in the Visual Studio REDIST tree.
    $crtDir = if ($redistRoot) {
        Get-Item -Path (Join-Path $redistRoot 'x64\Microsoft.VC14*.CRT') -ErrorAction SilentlyContinue |
            Select-Object -First 1 -ExpandProperty FullName
    }

    $pending = [System.Collections.Generic.Queue[string]]::new()
    foreach ($binary in $Binaries) { $pending.Enqueue($binary) }
    $resolved = @{}
    while ($pending.Count -gt 0) {
        $binary = $pending.Dequeue()
        $imports = & $dumpbin /nologo /headers /dependents $binary
        if ($LASTEXITCODE -ne 0) {
            throw "Could not inspect imports in $binary"
        }
        if (-not ($imports -match '^\s*8664 machine\b')) {
            throw "Expected an x64 PE binary: $binary"
        }
        $dependencies = $imports | ForEach-Object { $_.Trim() } | Where-Object { $_ -match $VcRuntimePattern }
        foreach ($dll in $dependencies) {
            if ($resolved.ContainsKey($dll)) { continue }
            if (-not $crtDir) {
                throw "Missing Visual Studio x64 REDIST CRT directory required for $dll (imported by $binary)."
            }
            $source = Join-Path $crtDir $dll
            if (-not (Test-Path -LiteralPath $source -PathType Leaf)) {
                throw "Missing x64 REDIST file $dll (imported by $binary) in $crtDir."
            }
            $resolved[$dll] = $source
            $pending.Enqueue($source)
            Write-Host "CRT: $(Split-Path -Leaf $binary) imports $dll"
        }
    }
    $resolved.Values | Sort-Object
}
