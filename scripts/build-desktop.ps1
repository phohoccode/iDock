param(
    [switch]$Release,
    [switch]$StaticAudio,
    [switch]$SkipFrontend
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$FrontendDir = Join-Path $RepoRoot "apps\desktop"
$TargetTriple = "x86_64-pc-windows-gnu"

if (-not $SkipFrontend) {
    Write-Host "[1/3] Building Apple Liquid Glass UI (React 19 + Tailwind CSS v4)..." -ForegroundColor Cyan
    Push-Location $FrontendDir
    try {
        if (-not (Test-Path (Join-Path $FrontendDir "node_modules"))) {
            npm install
            if ($LASTEXITCODE -ne 0) { throw "npm install failed" }
        }
        npm run build
        if ($LASTEXITCODE -ne 0) { throw "Frontend build failed" }
    } finally {
        Pop-Location
    }
}

Write-Host "[2/3] Building Rust + Tauri v2 binary (idock-desktop)..." -ForegroundColor Cyan
$cargoArgs = @("build", "--locked", "--bin", "idock-desktop", "--target", $TargetTriple)
if ($Release) {
    $cargoArgs += "--release"
}
if ($StaticAudio) {
    $cargoArgs += @("--features", "experimental-libavcodec-static")
}

Push-Location $RepoRoot
try {
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
} finally {
    Pop-Location
}

$profileDir = if ($Release) { "release" } else { "debug" }
$outDir = Join-Path $RepoRoot "target\$TargetTriple\$profileDir"
$exePath = Join-Path $outDir "idock-desktop.exe"
$dllDst = Join-Path $outDir "WebView2Loader.dll"

Write-Host "[3/3] Verifying WebView2Loader.dll beside idock-desktop.exe..." -ForegroundColor Cyan
if (-not (Test-Path $dllDst)) {
    $dllSrc = Get-ChildItem -Path (Join-Path $outDir "build") -Filter "WebView2Loader.dll" -Recurse -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -like "*x64*" } |
        Select-Object -First 1
    if ($null -ne $dllSrc) {
        Copy-Item $dllSrc.FullName $dllDst -Force
    }
}

if (-not (Test-Path $exePath)) {
    throw "Expected binary not found at $exePath"
}
if (-not (Test-Path $dllDst)) {
    Write-Warning "WebView2Loader.dll was not found beside $exePath — copy x64 WebView2Loader.dll before running."
} else {
    Write-Host "[OK] Ready: $exePath (with WebView2Loader.dll)" -ForegroundColor Green
}
