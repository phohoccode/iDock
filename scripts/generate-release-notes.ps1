<#
.SYNOPSIS
    Generates categorized GitHub Release Notes and optionally updates CHANGELOG.md.
.EXAMPLE
    .\scripts\generate-release-notes.ps1 -Tag v0.2.0 -Sha256File dist\SHA256SUMS.txt -OutFile dist\RELEASE_NOTES.md -UpdateChangelog
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$Tag,

    [string]$PrevTag = "",
    [string]$Sha256File = "",
    [string]$OutFile = "",
    [switch]$UpdateChangelog
)

$ErrorActionPreference = "Stop"

if (-not $Tag.StartsWith("v")) {
    $Tag = "v$Tag"
}

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Push-Location $repoRoot

try {
    # Discover previous tag if not specified
    if (-not $PrevTag) {
        $allTags = @(git tag --sort=-version:refname 2>$null | Where-Object { $_ -and $_ -ne $Tag -and $_ -like "v*" })
        if ($allTags.Count -gt 0) {
            $PrevTag = $allTags[0]
        }
    }

    $range = if ($PrevTag) { "$PrevTag..HEAD" } else { "HEAD" }
    $rawLog = @(git log $range --no-merges --pretty=format:"%h%x1f%s" 2>$null)

    $features = New-Object System.Collections.Generic.List[string]
    $fixes    = New-Object System.Collections.Generic.List[string]
    $perfUi   = New-Object System.Collections.Generic.List[string]
    $other    = New-Object System.Collections.Generic.List[string]

    foreach ($line in $rawLog) {
        if (-not $line -or $line.IndexOf([char]0x1f) -lt 0) { continue }
        $parts = $line -split [char]0x1f, 2
        $sha = $parts[0].Trim()
        $msg = $parts[1].Trim()

        # Skip automated release bump commits
        if ($msg -match "^chore\(release\):") { continue }

        $entry = "- $msg (``$sha``)"
        if ($msg -match "^(feat|add)(\(.+?\))?!?:") {
            $features.Add($entry)
        } elseif ($msg -match "^(fix|bugfix|hotfix)(\(.+?\))?!?:") {
            $fixes.Add($entry)
        } elseif ($msg -match "^(perf|refactor|ui|style|ux)(\(.+?\))?!?:") {
            $perfUi.Add($entry)
        } elseif ($msg -match "(?i)\b(fix|lỗi|sửa)\b") {
            $fixes.Add($entry)
        } elseif ($msg -match "(?i)\b(feat|add|thêm|xoay|hướng dẫn|tính năng)\b") {
            $features.Add($entry)
        } else {
            $other.Add($entry)
        }
    }

    # Build changelog body section
    $changeLines = New-Object System.Collections.Generic.List[string]
    if ($features.Count -gt 0) {
        $changeLines.Add("### Tính năng mới")
        foreach ($item in $features) { $changeLines.Add($item) }
        $changeLines.Add("")
    }
    if ($fixes.Count -gt 0) {
        $changeLines.Add("### Sửa lỗi")
        foreach ($item in $fixes) { $changeLines.Add($item) }
        $changeLines.Add("")
    }
    if ($perfUi.Count -gt 0) {
        $changeLines.Add("### Cải tiến & Hiệu năng")
        foreach ($item in $perfUi) { $changeLines.Add($item) }
        $changeLines.Add("")
    }
    if ($other.Count -gt 0) {
        $changeLines.Add("### Tài liệu & Hệ thống")
        foreach ($item in $other) { $changeLines.Add($item) }
        $changeLines.Add("")
    }
    if ($changeLines.Count -eq 0) {
        $changeLines.Add("### Thay đổi")
        $changeLines.Add("- Cập nhật bảo trì và tối ưu hóa bản dựng Windows x64.")
        $changeLines.Add("")
    }
    $changesMd = ($changeLines -join "`n").TrimEnd()

    # Optional SHA256 checksum table
    $checksumSection = ""
    if ($Sha256File -and (Test-Path $Sha256File)) {
        $rows = New-Object System.Collections.Generic.List[string]
        $rows.Add("### Kiểm tra toàn vẹn (SHA256)")
        $rows.Add("")
        $rows.Add("| Tập tin | SHA256 |")
        $rows.Add("|---|---|")
        foreach ($l in (Get-Content $Sha256File)) {
            if ($l -match "^([0-9a-fA-F]{64})\s+(.+)$") {
                $hash = $Matches[1].ToLower()
                $file = $Matches[2].Trim()
                $rows.Add("| ``$file`` | ``$hash`` |")
            }
        }
        $checksumSection = "`n" + ($rows -join "`n") + "`n"
    }

    $compareLine = if ($PrevTag) {
        "**Full Changelog**: https://github.com/phohoccode/iDock/compare/$PrevTag...$Tag"
    } else {
        "**Repository**: https://github.com/phohoccode/iDock"
    }

    $releaseNotes = @"
## iDock $Tag (by phohoccode)

**Hiển thị & điều khiển iPhone không jailbreak trực tiếp trên Windows — 60fps Retina, Zero-WDA USB & Wi-Fi, Auto Hot-Swap, 1 file ``.exe`` duy nhất.**

### Tải & cài đặt nhanh (Windows 10/11 x64)
- **Windows Installer (Khuyên dùng)**: Tải ``iDock-$Tag-windows-x64-setup.exe`` — cài không cần quyền Admin, tự tạo shortcut Desktop/Start Menu và tùy chọn thêm ``idock`` vào PATH.
- **Portable ZIP**: Tải ``iDock-$Tag-windows-x64-portable.zip`` — giải nén và bấm đúp ``idock.exe`` để chạy ngay.
- **Chạy thẳng**: Tải ``idock-$Tag-windows-x64.exe`` — 1 file duy nhất, không cần cài đặt.

> **Yêu cầu**: Windows 10/11 x64 + **Apple Devices** (Microsoft Store) + bật **Chế độ nhà phát triển** trên iPhone (1 lần duy nhất).

$changesMd
$checksumSection
$compareLine
"@

    if ($OutFile) {
        $outDir = Split-Path -Parent $OutFile
        if ($outDir -and -not (Test-Path $outDir)) {
            New-Item -ItemType Directory -Force -Path $outDir | Out-Null
        }
        [System.IO.File]::WriteAllText($OutFile, $releaseNotes, [System.Text.UTF8Encoding]::new($false))
        Write-Host "[OK] Generated release notes -> $OutFile" -ForegroundColor Green
    } else {
        Write-Output $releaseNotes
    }

    if ($UpdateChangelog) {
        $changelogPath = Join-Path $repoRoot "CHANGELOG.md"
        $today = (Get-Date).ToString("yyyy-MM-dd")
        $sectionHeader = "## [$Tag] - $today"

        $existing = if (Test-Path $changelogPath) {
            [System.IO.File]::ReadAllText($changelogPath, [System.Text.UTF8Encoding]::new($false))
        } else {
            "# Changelog`n`nTất cả các thay đổi quan trọng của **iDock** đều được ghi nhận tại đây.`n"
        }

        if ($existing -notmatch [regex]::Escape("## [$Tag]")) {
            $newEntry = "$sectionHeader`n`n$changesMd`n"
            $markerIdx = $existing.IndexOf("`n## ")
            if ($markerIdx -ge 0) {
                $updated = $existing.Substring(0, $markerIdx + 1) + $newEntry + "`n" + $existing.Substring($markerIdx + 1)
            } else {
                $updated = $existing.TrimEnd() + "`n`n" + $newEntry
            }
            [System.IO.File]::WriteAllText($changelogPath, $updated, [System.Text.UTF8Encoding]::new($false))
            Write-Host "[OK] Updated CHANGELOG.md with $sectionHeader" -ForegroundColor Green
        } else {
            Write-Host "[SKIP] CHANGELOG.md already contains $Tag" -ForegroundColor Yellow
        }
    }
} finally {
    Pop-Location
}
