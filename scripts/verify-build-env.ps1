<#
.SYNOPSIS
    Verifies pinned GNU build toolchain, lockfile integrity, and Windows PE metadata/imports (T02 / V01 / V02).
.EXAMPLE
    .\scripts\verify-build-env.ps1
    .\scripts\verify-build-env.ps1 -BinaryPath target\release\idock.exe -ForbidImports mfplat.dll
#>
[CmdletBinding()]
param(
    [string]$ExpectedTarget = "x86_64-pc-windows-gnu",
    [string]$BinaryPath = "",
    [string[]]$ForbidImports = @(),
    [switch]$RequireIscc
)

$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Push-Location $repoRoot

try {
    Write-Host "==> Verifying iDock Build Environment Contract (GNU)" -ForegroundColor Cyan

    if ($env:ImageVersion) {
        Write-Host "  Runner ImageVersion : $($env:ImageVersion)"
    } else {
        Write-Host "  Runner ImageVersion : local-host"
    }

    $requiredTools = @("rustc", "cargo", "gcc", "windres", "objdump")
    foreach ($tool in $requiredTools) {
        $cmd = Get-Command $tool -ErrorAction SilentlyContinue
        if (-not $cmd) {
            throw "Required build tool '$tool' not found in PATH. Install Rust GNU toolchain and MinGW binutils."
        }
        Write-Host ("  Tool {0,-10} : {1}" -f $tool, $cmd.Source)
    }

    $rustcInfo = (& rustc -vV) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "rustc -vV failed" }
    Write-Host $rustcInfo

    $cargoVer = (& cargo -V).Trim()
    if ($LASTEXITCODE -ne 0) { throw "cargo -V failed" }
    Write-Host "  $cargoVer"

    $gccVer = (& gcc --version | Select-Object -First 1).Trim()
    $windresVer = (& windres --version | Select-Object -First 1).Trim()
    Write-Host "  GCC     : $gccVer"
    Write-Host "  windres : $windresVer"

    if ($RequireIscc) {
        $isccCmd = Get-Command "iscc" -ErrorAction SilentlyContinue
        $isccPath = if ($isccCmd) { $isccCmd.Source } else {
            @(
                "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
                "C:\Program Files\Inno Setup 6\ISCC.exe"
            ) | Where-Object { Test-Path $_ } | Select-Object -First 1
        }
        if (-not $isccPath) {
            throw "Inno Setup Compiler (ISCC.exe) is required for release packaging but was not found."
        }
        Write-Host "  ISCC    : $isccPath"
    }

    # Verify Cargo.toml SemVer & lockfile consistency
    $cargoToml = Get-Content (Join-Path $repoRoot "Cargo.toml") -Raw
    if ($cargoToml -notmatch '(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"') {
        throw "Failed to parse workspace SemVer from Cargo.toml"
    }
    $expectedVer = "$($Matches[1]).$($Matches[2]).$($Matches[3])"
    $expectedFileVer = "$expectedVer.0"
    Write-Host "  Workspace Version : $expectedVer (target=$ExpectedTarget)"

    & cargo metadata --locked --no-deps --format-version 1 | Out-Null
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata --locked failed (Cargo.lock is out of sync with workspace manifests)."
    }
    Write-Host "  [OK] Cargo.lock verified (--locked)" -ForegroundColor Green

    if ($BinaryPath) {
        $resolvedBin = (Resolve-Path $BinaryPath).Path
        $item = Get-Item $resolvedBin
        if ($item.Length -le 0) {
            throw "Built binary is empty: $resolvedBin"
        }
        $vi = $item.VersionInfo
        Write-Host "==> Verifying PE Metadata & Direct Imports: $resolvedBin" -ForegroundColor Cyan
        Write-Host "  Size           : $($item.Length) bytes"
        Write-Host "  ProductName    : $($vi.ProductName)"
        Write-Host "  CompanyName    : $($vi.CompanyName)"
        Write-Host "  FileVersion    : $($vi.FileVersion)"
        Write-Host "  ProductVersion : $($vi.ProductVersion)"

        if ($vi.ProductName -ne "iDock") {
            throw "PE ProductName mismatch: expected 'iDock', got '$($vi.ProductName)' (windres resource missing?)"
        }
        if ($vi.CompanyName -ne "phohoccode") {
            throw "PE CompanyName mismatch: expected 'phohoccode', got '$($vi.CompanyName)'"
        }
        if ($vi.ProductVersion -ne $expectedVer) {
            throw "PE ProductVersion mismatch: expected '$expectedVer', got '$($vi.ProductVersion)'"
        }
        if ($vi.FileVersion -ne $expectedFileVer) {
            throw "PE FileVersion mismatch: expected '$expectedFileVer', got '$($vi.FileVersion)'"
        }

        $objOut = & objdump -p $resolvedBin
        if ($LASTEXITCODE -ne 0) {
            throw "objdump -p failed on $resolvedBin"
        }
        $dlls = @()
        foreach ($line in $objOut) {
            if ($line -match '^\s*DLL Name:\s*(.+)$') {
                $dlls += $Matches[1].Trim()
            }
        }
        $dlls = $dlls | Sort-Object -Unique
        Write-Host ("  Direct PE DLL Imports ({0}): {1}" -f $dlls.Count, ($dlls -join ", "))

        # Never unexpectedly ship runtime dependencies on MinGW libgcc/libstdc++ or MSVC runtime DLLs in GNU build
        $devRuntimeDlls = @("libgcc_s_seh-1.dll", "libstdc++-6.dll", "libwinpthread-1.dll", "vcruntime140.dll", "msvcp140.dll")
        foreach ($bad in $devRuntimeDlls) {
            if ($dlls | Where-Object { $_.ToLowerInvariant() -eq $bad }) {
                throw "Forbidden dev/runtime DLL found in PE direct imports: $bad"
            }
        }

        foreach ($forbid in $ForbidImports) {
            $f = $forbid.Trim().ToLowerInvariant()
            if ($f -and ($dlls | Where-Object { $_.ToLowerInvariant() -eq $f })) {
                throw "Forbidden DLL found in PE direct imports: $forbid"
            }
        }

        $sha = (Get-FileHash $resolvedBin -Algorithm SHA256).Hash.ToLowerInvariant()
        Write-Host "  SHA-256        : $sha"
        Write-Host "  [OK] PE metadata and import contract verified." -ForegroundColor Green
    }
} finally {
    Pop-Location
}
