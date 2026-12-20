<#
.SYNOPSIS
    Creates the GitHub repository, sets description & topics, pushes main + tag, and publishes a GitHub Release with ZIP + SHA256.
    Requires authenticated GitHub CLI (`gh auth login`).
#>
[CmdletBinding()]
param(
    [string]$RepoName = "DriftDock",
    [string]$Version = "1.3.0",
    [ValidateSet("public", "private")]
    [string]$Visibility = "public"
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Push-Location $RepoRoot
try {
    $gh = Get-Command gh -ErrorAction SilentlyContinue
    if (-not $gh) {
        throw "GitHub CLI (gh) not found. Install via: winget install --id GitHub.cli -e"
    }
    gh auth status | Out-Null

    $owner = (gh api user --jq ".login").Trim()
    $fullRepo = "$owner/$RepoName"
    $description = "Universal seasonal Liquid Glass desktop dock & Direct3D 11 atmospheric overlay for Windows 10/11 (4 seasons, interactive mascot, 5 languages, built-in Game & 3D Auto-Pause)."

    $exists = $true
    try { gh repo view $fullRepo *> $null } catch { $exists = $false }

    if (-not $exists) {
        gh repo create $fullRepo "--$Visibility" --description $description --source . --remote origin --push
    } else {
        if (-not (git remote | Select-String -Quiet "^origin$")) {
            git remote add origin "https://github.com/$fullRepo.git"
        }
        git push -u origin main
    }

    gh repo edit $fullRepo --description $description `
        --add-topic windows `
        --add-topic rust `
        --add-topic dock `
        --add-topic liquid-glass `
        --add-topic direct3d11 `
        --add-topic tauri `
        --add-topic seasonal `
        --add-topic desktop-customization

    $tag = "v$Version"
    if (-not (git tag -l $tag)) {
        git tag -a $tag -m "DriftDock $tag"
    }
    git push origin $tag

    $zip = Join-Path $RepoRoot "dist\DriftDock-$tag-win64.zip"
    $sha = "$zip.sha256"
    $notes = Join-Path $RepoRoot "packaging\RELEASE_NOTES_$tag.md"

    if ((Test-Path $zip) -and (Test-Path $sha)) {
        $relExists = $true
        try { gh release view $tag --repo $fullRepo *> $null } catch { $relExists = $false }
        if ($relExists) {
            gh release upload $tag $zip $sha --repo $fullRepo --clobber
        } else {
            gh release create $tag $zip $sha `
                --repo $fullRepo `
                --title "DriftDock $tag — Seasonal Liquid Glass Dock & Atmosphere" `
                --notes-file $notes
        }
    }

    Write-Host "[OK] Published to https://github.com/$fullRepo (release $tag)" -ForegroundColor Green
} finally {
    Pop-Location
}
