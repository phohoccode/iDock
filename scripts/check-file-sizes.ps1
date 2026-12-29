<#
.SYNOPSIS
    Advisory maintainability guardrail: checks source file line counts against iDock thresholds.
.DESCRIPTION
    Scans Rust, TypeScript/React, Astro, CSS, and JS source files under crates/, apps/desktop/src/,
    and website/src/.
    - Files > 800 lines emit a review advisory warning.
    - Files > 1000 lines emit a high-priority advisory warning requiring explicit justification.
    - Documented exemptions (Red List hot-paths, benchmarks/probes, generated code, static tables)
      are reported transparently without failing CI.
    Always exits 0 unless -Strict is explicitly specified.
.EXAMPLE
    .\scripts\check-file-sizes.ps1
#>
[CmdletBinding()]
param(
    [int]$WarnThreshold = 800,
    [int]$JustifyThreshold = 1000,
    [switch]$Strict
)

$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$roots = @(
    (Join-Path $repoRoot "crates"),
    (Join-Path $repoRoot "apps\desktop\src"),
    (Join-Path $repoRoot "website\src")
)

# Explicit documented exemptions: path (forward slashes, repo-relative) -> reason
$exactExemptions = @{
    # Red List hot-paths (video/audio/HID/GPU — protected from speculative splitting)
    "crates/idock-video/src/wmf/decoder_win.rs"                = "Red List: WMF hardware/software video decode hot-path"
    "crates/idock-video/src/wmf/d3d11_dxva.rs"                 = "Red List: D3D11/DXVA surface & GPU decode hot-path"
    "crates/idock-video/src/audio/wasapi.rs"                   = "Red List: WASAPI real-time audio render loop"
    "crates/idock-video/src/audio/ring_buffer.rs"              = "Red List: Lock-free audio ring buffer"
    "crates/idock-video/src/audio/resampler.rs"                = "Red List: Real-time PCM resampler"
    "crates/idock-ios/src/coredevice_stream/rtp_loop.rs"       = "Red List: CoreDevice RTP receive & control hot-path"
    "crates/idock-ios/src/coredevice_stream/touch_worker.rs"   = "Red List: HID touch pacing & gesture worker"
    "crates/idock-ios/src/coredevice_stream/hid_input.rs"      = "Red List: HID report encoding & coordinate hot-path"
    "crates/idock-window/src/gpu.rs"                           = "Red List: wgpu render & texture upload hot-path"

    # Non-runtime diagnostic / asset utilities & static data tables
    "crates/idock-ios/src/video_fps_probe.rs"                  = "Diagnostic utility: standalone video FPS probe harness"
    "crates/idock-window/src/screenshot_gen.rs"                = "Asset utility: offline documentation/website screenshot generator"
    "crates/idock-window/src/i18n.rs"                          = "Static data table: legacy egui Hub bilingual VI/EN strings"
}

function Get-ExemptionReason {
    param([string]$RelPath, [string]$FullPath)

    if ($exactExemptions.ContainsKey($RelPath)) {
        return $exactExemptions[$RelPath]
    }
    if ($RelPath -match '^crates/[^/]+/(tests/.*_bench\.rs|benches/.*\.rs)$') {
        return "Benchmark harness"
    }
    if ($RelPath -match '(\.g\.rs|\.generated\.[^/]+|\.d\.ts)$') {
        return "Generated code"
    }
    try {
        $firstLines = Get-Content -LiteralPath $FullPath -TotalCount 5 -ErrorAction SilentlyContinue
        if ($firstLines -match '(@generated|DO NOT EDIT|AUTO-GENERATED)') {
            return "Generated code header"
        }
    } catch {}
    return $null
}

$totalScanned = 0
$exemptHits = New-Object System.Collections.Generic.List[object]
$warnHits = New-Object System.Collections.Generic.List[object]
$justifyHits = New-Object System.Collections.Generic.List[object]

foreach ($root in $roots) {
    if (-not (Test-Path -LiteralPath $root)) { continue }
    $files = Get-ChildItem -LiteralPath $root -Recurse -File | Where-Object {
        $_.Extension -match '^\.(rs|ts|tsx|astro|css|mjs|js)$' -and
        $_.FullName -notmatch '\\(target|node_modules|dist|\.astro|gen|public)\\'
    }
    foreach ($file in $files) {
        $totalScanned++
        $lineCount = (Get-Content -LiteralPath $file.FullName).Count
        if ($lineCount -le $WarnThreshold) { continue }

        $rel = $file.FullName.Substring($repoRoot.Length + 1).Replace('\', '/')
        $reason = Get-ExemptionReason -RelPath $rel -FullPath $file.FullName
        $entry = [PSCustomObject]@{
            Lines  = $lineCount
            Path   = $rel
            Reason = $reason
        }

        if ($null -ne $reason) {
            $exemptHits.Add($entry)
        } elseif ($lineCount -gt $JustifyThreshold) {
            $justifyHits.Add($entry)
        } else {
            $warnHits.Add($entry)
        }
    }
}

Write-Host "==> File-size maintainability check (advisory): scanned $totalScanned files (warn > $WarnThreshold, justify > $JustifyThreshold)" -ForegroundColor Cyan

if ($exemptHits.Count -gt 0) {
    Write-Host "  Exempt files above $WarnThreshold lines ($($exemptHits.Count)):" -ForegroundColor DarkGray
    foreach ($item in ($exemptHits | Sort-Object Lines -Descending)) {
        Write-Host ("    [EXEMPT] {0,5} lines | {1} ({2})" -f $item.Lines, $item.Path, $item.Reason) -ForegroundColor DarkGray
    }
}

foreach ($item in ($justifyHits | Sort-Object Lines -Descending)) {
    $msg = "$($item.Path) has $($item.Lines) lines (> $JustifyThreshold threshold; explicit justification or modularization required)."
    if ($env:GITHUB_ACTIONS -eq "true") {
        Write-Host "::warning file=$($item.Path)::$msg"
    } else {
        Write-Host "  [WARN >$JustifyThreshold] $msg" -ForegroundColor Yellow
    }
}

foreach ($item in ($warnHits | Sort-Object Lines -Descending)) {
    $msg = "$($item.Path) has $($item.Lines) lines (> $WarnThreshold review threshold; review cohesion and module boundaries)."
    if ($env:GITHUB_ACTIONS -eq "true") {
        Write-Host "::warning file=$($item.Path)::$msg"
    } else {
        Write-Host "  [WARN >$WarnThreshold] $msg" -ForegroundColor Yellow
    }
}

$totalWarnings = $justifyHits.Count + $warnHits.Count
Write-Host ("  Summary: {0} non-exempt warnings ({1} >{2}, {3} >{4}), {5} documented exemptions." -f $totalWarnings, $justifyHits.Count, $JustifyThreshold, $warnHits.Count, $WarnThreshold, $exemptHits.Count) -ForegroundColor Green

if ($Strict -and $justifyHits.Count -gt 0) {
    exit 1
}
exit 0
