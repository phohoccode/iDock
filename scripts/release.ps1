<#
.SYNOPSIS
    Automated Windows x64 Build, Packaging, Versioning & Release script for iDock.
.DESCRIPTION
    Supports both local dry-run packaging (-PackageOnly) and full version bump +
    CHANGELOG update + git tag + push (-Bump patch|minor|major -Push) to trigger
    the GitHub Actions Release Pipeline.
.EXAMPLE
    # Dry-run local build, ZIP, Installer (if Inno Setup installed), SHA256 & Release Notes:
    .\scripts\release.ps1 -PackageOnly

    # Bump minor version (e.g. 0.1.0 -> 0.2.0), update CHANGELOG, commit, tag & push:
    .\scripts\release.ps1 -Bump minor -Push
#>
[CmdletBinding()]
param(
    [ValidateSet("none", "patch", "minor", "major")]
    [string]$Bump = "none",

    [string]$Version = "",
    [string]$Target = "",
    [switch]$PackageOnly,
    [switch]$Push,
    [switch]$SkipTests
)

$ErrorActionPreference = "Stop"

# Ensure Cargo & MinGW (for windres .ico/VERSIONINFO) are in PATH on Windows
$cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
$mingwBin = Join-Path $env:USERPROFILE "scoop\apps\mingw\current\bin"
foreach ($dir in @($cargoBin, $mingwBin)) {
    if ((Test-Path $dir) -and ($env:PATH -notlike "*$dir*")) {
        $env:PATH = "$dir;$env:PATH"
    }
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Push-Location $repoRoot

try {
    $cargoTomlPath = Join-Path $repoRoot "Cargo.toml"
    $cargoToml = [System.IO.File]::ReadAllText($cargoTomlPath, [System.Text.UTF8Encoding]::new($false))

    if ($cargoToml -notmatch '(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"') {
        throw "Could not parse workspace version from Cargo.toml"
    }
    $curMajor = [int]$Matches[1]
    $curMinor = [int]$Matches[2]
    $curPatch = [int]$Matches[3]
    $currentVer = "$curMajor.$curMinor.$curPatch"

    # Resolve target version
    if ($Version) {
        $newVer = $Version.TrimStart("v")
        if ($newVer -notmatch '^\d+\.\d+\.\d+$') {
            throw "Invalid semantic version '$Version'. Expected X.Y.Z"
        }
    } elseif ($Bump -eq "major") {
        $newVer = "$($curMajor + 1).0.0"
    } elseif ($Bump -eq "minor") {
        $newVer = "$curMajor.$($curMinor + 1).0"
    } elseif ($Bump -eq "patch") {
        $newVer = "$curMajor.$curMinor.$($curPatch + 1)"
    } else {
        $newVer = $currentVer
    }

    $tag = "v$newVer"
    Write-Host "==> iDock Release Pipeline: $currentVer -> $tag" -ForegroundColor Cyan

    # 1. Update Cargo.toml version if changed (and not -PackageOnly)
    if ($newVer -ne $currentVer) {
        if ($PackageOnly) {
            Write-Host "[INFO] -PackageOnly set: skipping Cargo.toml mutation (building $currentVer)" -ForegroundColor Yellow
            $newVer = $currentVer
            $tag = "v$newVer"
        } else {
            $updatedToml = [regex]::Replace(
                $cargoToml,
                '(?m)^version\s*=\s*"\d+\.\d+\.\d+"',
                "version = `"$newVer`"",
                1
            )
            [System.IO.File]::WriteAllText($cargoTomlPath, $updatedToml, [System.Text.UTF8Encoding]::new($false))
            Write-Host "[OK] Updated Cargo.toml workspace version to $newVer" -ForegroundColor Green
        }
    }

    # Stop any running idock.exe so Windows doesn't lock target binary
    Get-Process -Name "*idock*" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 250

    $targetArgs = @()
    if ($Target) {
        $targetArgs = @("--target", $Target)
    }

    # 2. Run library unit tests
    if (-not $SkipTests) {
        Write-Host "==> Running workspace unit tests..." -ForegroundColor Cyan
        & cargo test --release --workspace --lib @targetArgs
        if ($LASTEXITCODE -ne 0) {
            throw "Unit tests failed with exit code $LASTEXITCODE"
        }
    }

    # 3. Build optimized Windows x64 Release binary & export multi-size ICO for Inno Setup
    $distDir = Join-Path $repoRoot "dist"
    $stageDir = Join-Path $distDir "stage"
    $icoExport = Join-Path $distDir "idock.ico"
    New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

    $env:IDOCK_EXPORT_ICO_PATH = $icoExport
    Write-Host "==> Building optimized release binary (idock.exe)..." -ForegroundColor Cyan
    & cargo build --release --bin idock @targetArgs
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo release build failed with exit code $LASTEXITCODE"
    }

    $exeSrc = if ($Target) {
        Join-Path $repoRoot "target\$Target\release\idock.exe"
    } else {
        Join-Path $repoRoot "target\release\idock.exe"
    }
    if (-not (Test-Path $exeSrc)) {
        throw "Built binary not found at $exeSrc"
    }

    # 4. Stage Portable ZIP & Standalone EXE
    Write-Host "==> Packaging Portable ZIP & standalone EXE..." -ForegroundColor Cyan
    Remove-Item (Join-Path $stageDir "*") -Force -Recurse -ErrorAction SilentlyContinue
    Copy-Item $exeSrc (Join-Path $stageDir "idock.exe") -Force
    Copy-Item (Join-Path $repoRoot "README.md") (Join-Path $stageDir "README.md") -Force
    Copy-Item (Join-Path $repoRoot "LICENSE-MIT") (Join-Path $stageDir "LICENSE-MIT") -Force
    Copy-Item (Join-Path $repoRoot "LICENSE-APACHE") (Join-Path $stageDir "LICENSE-APACHE") -Force

    $portableZipName = "iDock-$tag-windows-x64-portable.zip"
    $standaloneExeName = "idock-$tag-windows-x64.exe"
    $setupExeName = "iDock-$tag-windows-x64-setup.exe"

    $portableZipPath = Join-Path $distDir $portableZipName
    $standaloneExePath = Join-Path $distDir $standaloneExeName
    $setupExePath = Join-Path $distDir $setupExeName

    if (Test-Path $portableZipPath) { Remove-Item $portableZipPath -Force }
    Compress-Archive -Path (Join-Path $stageDir "*") -DestinationPath $portableZipPath -CompressionLevel Optimal -Force
    Copy-Item $exeSrc $standaloneExePath -Force

    # 5. Build Windows Installer (.exe) via Inno Setup if available
    $isccCmd = Get-Command "iscc" -ErrorAction SilentlyContinue
    $isccPath = if ($isccCmd) { $isccCmd.Source } else {
        @(
            "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
            "C:\Program Files\Inno Setup 6\ISCC.exe",
            (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
            (Join-Path $env:USERPROFILE "scoop\apps\innosetup\current\ISCC.exe")
        ) | Where-Object { Test-Path $_ } | Select-Object -First 1
    }

    $hasInstaller = $false
    if ($isccPath) {
        Write-Host "==> Building Windows Setup Installer via Inno Setup ($isccPath)..." -ForegroundColor Cyan
        $issPath = Join-Path $repoRoot "packaging\windows\idock.iss"
        $isccArgs = @(
            "/DAppVersion=$newVer",
            "/DSourceDir=$stageDir",
            "/DOutputDir=$distDir",
            "/DOutputBaseFilename=iDock-$tag-windows-x64-setup"
        )
        if (Test-Path $icoExport) {
            $isccArgs += "/DIconFile=$icoExport"
        }
        $isccArgs += $issPath
        & $isccPath @isccArgs
        if ($LASTEXITCODE -ne 0) {
            throw "Inno Setup compiler failed with exit code $LASTEXITCODE"
        }
        $hasInstaller = Test-Path $setupExePath
    } else {
        Write-Host "[INFO] Inno Setup (ISCC.exe) not found locally — skipping Setup Installer (GitHub Actions builds it automatically)." -ForegroundColor Yellow
    }

    # 6. Generate SHA256SUMS.txt
    Write-Host "==> Generating SHA256 checksums..." -ForegroundColor Cyan
    $shaLines = New-Object System.Collections.Generic.List[string]
    $artifacts = @($portableZipPath, $standaloneExePath)
    if ($hasInstaller) { $artifacts += $setupExePath }

    foreach ($art in $artifacts) {
        $hash = (Get-FileHash $art -Algorithm SHA256).Hash.ToLower()
        $name = Split-Path -Leaf $art
        $shaLines.Add("$hash  $name")
    }
    $shaPath = Join-Path $distDir "SHA256SUMS.txt"
    [System.IO.File]::WriteAllText($shaPath, ($shaLines -join "`n") + "`n", [System.Text.ASCIIEncoding]::new())

    # 7. Generate Release Notes (+ update CHANGELOG.md if not -PackageOnly)
    $notesPath = Join-Path $distDir "RELEASE_NOTES.md"
    $notesScript = Join-Path $PSScriptRoot "generate-release-notes.ps1"
    $notesArgs = @{
        Tag        = $tag
        Sha256File = $shaPath
        OutFile    = $notesPath
    }
    if (-not $PackageOnly -and $newVer -ne $currentVer) {
        $notesArgs["UpdateChangelog"] = $true
    }
    & $notesScript @notesArgs

    Write-Host ""
    Write-Host "========================================" -ForegroundColor Green
    Write-Host " iDock $tag artifacts ready in dist\" -ForegroundColor Green
    Write-Host "========================================" -ForegroundColor Green
    foreach ($art in ($artifacts + @($shaPath, $notesPath))) {
        $sizeMb = [math]::Round((Get-Item $art).Length / 1MB, 2)
        Write-Host ("  - {0,-44} ({1} MB)" -f (Split-Path -Leaf $art), $sizeMb)
    }

    # 8. Optional commit + tag + push to trigger GitHub Releases CI
    if ($Push) {
        if ($PackageOnly) {
            throw "Cannot combine -Push with -PackageOnly."
        }
        Write-Host "==> Committing release metadata, creating tag $tag, and pushing to origin..." -ForegroundColor Cyan
        & git add Cargo.toml Cargo.lock CHANGELOG.md
        & git commit -m "chore(release): $tag"
        if ($LASTEXITCODE -ne 0) {
            Write-Host "[INFO] Nothing new to commit for version metadata; proceeding to tag." -ForegroundColor Yellow
        }
        & git tag -a $tag -m "Release $tag"
        if ($LASTEXITCODE -ne 0) {
            throw "Failed to create tag $tag (does it already exist?)"
        }
        & git push origin main
        if ($LASTEXITCODE -ne 0) { throw "git push origin main failed" }
        & git push origin $tag
        if ($LASTEXITCODE -ne 0) { throw "git push origin $tag failed" }
        Write-Host "[OK] Pushed $tag — GitHub Actions is now building & publishing the Release!" -ForegroundColor Green
    }
} finally {
    Pop-Location
}
