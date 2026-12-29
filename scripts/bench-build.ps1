<#
.SYNOPSIS
    Reproducible Rust build performance benchmark harness for iDock (isolated CARGO_TARGET_DIR).
.DESCRIPTION
    Measures clean debug, no-change, fast check, incremental leaf/UI/core builds, workspace tests,
    and optional release build without disturbing the repository's working target directory.
.EXAMPLE
    .\scripts\bench-build.ps1 -Label local-check -TargetDir "$env:TEMP\idock-bench" -Iterations 3
    .\scripts\bench-build.ps1 -Label full -TargetDir "$env:TEMP\idock-bench" -IncludeRelease -CleanBeforeRun
#>
[CmdletBinding()]
param(
    [string]$Label = "bench",
    [string]$TargetDir = (Join-Path $env:TEMP "idock-build-bench"),
    [string]$Target = "x86_64-pc-windows-gnu",
    [int]$Jobs = 0,
    [int]$Iterations = 3,
    [switch]$IncludeRelease,
    [switch]$CleanBeforeRun
)

$ErrorActionPreference = "Stop"
$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Push-Location $repoRoot

$prevTargetDir = $env:CARGO_TARGET_DIR
$prevJobs = $env:CARGO_BUILD_JOBS
$env:CARGO_TARGET_DIR = $TargetDir
if ($Jobs -gt 0) {
    $env:CARGO_BUILD_JOBS = "$Jobs"
} else {
    Remove-Item Env:CARGO_BUILD_JOBS -ErrorAction SilentlyContinue
}

function Get-Stats([double[]]$Values) {
    $s = @($Values | Sort-Object)
    $n = $s.Count
    $med = if ($n % 2 -eq 1) {
        $s[[int][math]::Floor($n / 2)]
    } else {
        ($s[$n / 2 - 1] + $s[$n / 2]) / 2.0
    }
    [PSCustomObject]@{
        Median = [math]::Round($med, 3)
        Min    = [math]::Round($s[0], 3)
        Max    = [math]::Round($s[-1], 3)
        Runs   = ($Values | ForEach-Object { [math]::Round($_, 2) }) -join ","
    }
}

function Invoke-TimedCargo([string[]]$CargoArgs) {
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $prev = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        & cargo @CargoArgs 2>&1 | Out-Null
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $prev
    }
    $sw.Stop()
    if ($code -ne 0) {
        throw "cargo $($CargoArgs -join ' ') failed with exit code $code"
    }
    $sw.Elapsed.TotalSeconds
}

function Measure-LeafTouch([string]$RelPath, [string[]]$CargoArgs, [int]$Count) {
    $full = Join-Path $repoRoot $RelPath
    $orig = [System.IO.File]::ReadAllText($full)
    $times = @()
    try {
        for ($i = 1; $i -le $Count; $i++) {
            $patch = "`n#[allow(dead_code)] const __IDOCK_BENCH_NONCE: u32 = $i;`n"
            [System.IO.File]::WriteAllText($full, $orig + $patch)
            $times += Invoke-TimedCargo $CargoArgs
        }
    } finally {
        [System.IO.File]::WriteAllText($full, $orig)
    }
    Get-Stats $times
}

try {
    Write-Host "==> iDock Build Benchmark [$Label] (TargetDir=$TargetDir, Target=$Target, Jobs=$Jobs)" -ForegroundColor Cyan
    if ($CleanBeforeRun -and (Test-Path -LiteralPath $TargetDir)) {
        Remove-Item -LiteralPath $TargetDir -Recurse -Force
    }

    $cleanSec = Invoke-TimedCargo @("build", "--locked", "--bin", "idock", "--target", $Target, "--timings")
    $dbgSizeMB = [math]::Round(((Get-ChildItem $TargetDir -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum / 1MB), 1)
    $dbgExeMB = [math]::Round(((Get-Item (Join-Path $TargetDir "$Target\debug\idock.exe")).Length / 1MB), 2)
    Write-Host ("  CLEAN_DEBUG_BUILD : {0:N2}s | Target={1} MB | DebugExe={2} MB" -f $cleanSec, $dbgSizeMB, $dbgExeMB)

    $noChange = for ($i = 1; $i -le $Iterations; $i++) { Invoke-TimedCargo @("build", "--locked", "--bin", "idock", "--target", $Target) }
    $s = Get-Stats $noChange
    Write-Host "  NO_CHANGE_BUILD   : median=$($s.Median)s (min=$($s.Min)s max=$($s.Max)s) [$($s.Runs)]"

    $null = Measure-LeafTouch "crates\idock-cli\src\main.rs" @("check", "--locked", "-p", "idock-cli", "--target", $Target) 1
    $s = Measure-LeafTouch "crates\idock-cli\src\main.rs" @("check", "--locked", "-p", "idock-cli", "--target", $Target) $Iterations
    Write-Host "  CHECK_LEAF_CLI    : median=$($s.Median)s (min=$($s.Min)s max=$($s.Max)s) [$($s.Runs)]"

    $s = Measure-LeafTouch "crates\idock-cli\src\main.rs" @("build", "--locked", "--bin", "idock", "--target", $Target) $Iterations
    Write-Host "  INC_LEAF_CLI      : median=$($s.Median)s (min=$($s.Min)s max=$($s.Max)s) [$($s.Runs)]"

    $s = Measure-LeafTouch "crates\idock-window\src\hub\views\devices.rs" @("build", "--locked", "--bin", "idock", "--target", $Target) $Iterations
    Write-Host "  INC_UI_WINDOW     : median=$($s.Median)s (min=$($s.Min)s max=$($s.Max)s) [$($s.Runs)]"

    $s = Measure-LeafTouch "crates\idock-core\src\config.rs" @("build", "--locked", "--bin", "idock", "--target", $Target) $Iterations
    Write-Host "  INC_CORE_MODULE   : median=$($s.Median)s (min=$($s.Min)s max=$($s.Max)s) [$($s.Runs)]"

    $wsTestFirst = Invoke-TimedCargo @("test", "--locked", "--workspace", "--lib", "--target", $Target, "--", "--test-threads=2")
    Write-Host ("  TEST_WS_FIRST     : {0:N2}s" -f $wsTestFirst)

    if ($IncludeRelease) {
        $relSec = Invoke-TimedCargo @("build", "--locked", "--release", "--bin", "idock", "--target", $Target, "--timings")
        $relExeMB = [math]::Round(((Get-Item (Join-Path $TargetDir "$Target\release\idock.exe")).Length / 1MB), 2)
        Write-Host ("  RELEASE_BUILD     : {0:N2}s | ReleaseExe={1} MB" -f $relSec, $relExeMB)
    }
} finally {
    if ($null -ne $prevTargetDir) { $env:CARGO_TARGET_DIR = $prevTargetDir } else { Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue }
    if ($null -ne $prevJobs) { $env:CARGO_BUILD_JOBS = $prevJobs } else { Remove-Item Env:CARGO_BUILD_JOBS -ErrorAction SilentlyContinue }
    Pop-Location
}
