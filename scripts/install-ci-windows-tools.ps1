[CmdletBinding()]
param([switch]$IncludeInnoSetup)

$ErrorActionPreference = "Stop"

if (-not ($env:RUNNER_TEMP -and $env:GITHUB_PATH -and $env:GITHUB_ENV)) {
    throw "This provisioning script requires GitHub Actions runner paths."
}

function Get-VerifiedAsset {
    param([string]$Url, [string]$Destination, [string]$Sha256)

    Write-Host "Downloading $Url"
    & curl.exe --fail --location --silent --show-error --retry 3 --connect-timeout 20 --max-time 300 --output $Destination $Url
    if ($LASTEXITCODE -ne 0) { throw "Download failed for $Url (exit $LASTEXITCODE)." }
    $actual = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash
    if ($actual -ne $Sha256) {
        throw "SHA-256 mismatch for $Url (expected $Sha256, got $actual)."
    }
}

$toolsDir = Join-Path $env:RUNNER_TEMP "idock-build-tools"
New-Item -ItemType Directory -Path $toolsDir -Force | Out-Null

$mingwArchive = Join-Path $toolsDir "mingw.7z"
Get-VerifiedAsset `
    -Url "https://github.com/niXman/mingw-builds-binaries/releases/download/15.2.0-rt_v13-rev0/x86_64-15.2.0-release-win32-seh-msvcrt-rt_v13-rev0.7z" `
    -Destination $mingwArchive `
    -Sha256 "3e09304bd489f78227634cceaace80b3f3111c1280dcc1d1802b2d6120b2bfb5"
& tar.exe -xf $mingwArchive -C $toolsDir
if ($LASTEXITCODE -ne 0) { throw "Failed to extract MinGW (exit $LASTEXITCODE)." }

$mingwBin = Join-Path $toolsDir "mingw64\bin"
foreach ($name in @("gcc.exe", "windres.exe", "objdump.exe")) {
    if (-not (Test-Path -LiteralPath (Join-Path $mingwBin $name) -PathType Leaf)) {
        throw "Provisioned MinGW is missing $name in $mingwBin."
    }
}
Add-Content -LiteralPath $env:GITHUB_PATH -Value $mingwBin -Encoding UTF8
Add-Content -LiteralPath $env:GITHUB_ENV -Encoding UTF8 -Value @(
    "CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=$(Join-Path $mingwBin 'gcc.exe')"
    "IDOCK_WINDRES=$(Join-Path $mingwBin 'windres.exe')"
)

if ($IncludeInnoSetup) {
    $innoInstaller = Join-Path $toolsDir "innosetup.exe"
    $innoDir = Join-Path $toolsDir "inno"
    Get-VerifiedAsset `
        -Url "https://github.com/jrsoftware/issrc/releases/download/is-6_7_4/innosetup-6.7.4.exe" `
        -Destination $innoInstaller `
        -Sha256 "a549929319f9120716677c685535ca4671e4b937b5fdc87e2585f32d8eb30e8c"
    $installerArgs = @("/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CURRENTUSER", "/DIR=`"$innoDir`"")
    $install = Start-Process -FilePath $innoInstaller -ArgumentList $installerArgs -WindowStyle Hidden -Wait -PassThru
    if ($install.ExitCode -ne 0 -or -not (Test-Path -LiteralPath (Join-Path $innoDir "ISCC.exe") -PathType Leaf)) {
        throw "Inno Setup installation failed (exit $($install.ExitCode))."
    }
    Add-Content -LiteralPath $env:GITHUB_PATH -Value $innoDir -Encoding UTF8
}
