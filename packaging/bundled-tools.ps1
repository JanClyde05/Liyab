# Builds the tools that ship inside Liyab's package, so a student's computer needs nothing else
# to put a program on a board.
#
# espflash puts programs on ESP32 chips. Its own Windows release needs the Visual C++ runtime
# (VCRUNTIME140.dll), which a new Windows does not always have, and building it on the
# student's computer needs a C compiler (its `ring` dependency). So it is built here, once,
# with the C runtime linked in, at a pinned version, from crates.io with its own lock file.
# espflash is MIT OR Apache-2.0: its licence goes into the package beside it.
#
# espup is not shipped: on Windows it writes the user's PATH and LIBCLANG_PATH, and Liyab
# installs Espressif's Rust itself (crates/liyab-core/src/setup.rs). It can still be built here
# with -Only espup, to compare.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File packaging\bundled-tools.ps1 [-Out DIR] [-Only NAME]
param(
    [string]$Out = (Join-Path $PSScriptRoot "..\scratch\bundled"),
    [string]$EspflashVersion = "4.7.0",
    [string]$EspupVersion = "0.19.0",
    [string]$Toolchain = "stable",
    [string]$Only = ""
)
$ErrorActionPreference = "Continue"
$Out = [System.IO.Path]::GetFullPath($Out)
New-Item -ItemType Directory -Force -Path $Out | Out-Null

function Build-Tool([string]$Name, [string]$Version) {
    $env:RUSTFLAGS = "-C target-feature=+crt-static"
    $root = Join-Path $Out "$Name-$Version"
    $started = Get-Date
    & cargo "+$Toolchain" install $Name --version $Version --locked --root $root 2>&1 |
        Select-Object -Last 8 | ForEach-Object { "  cargo: $_" }
    $code = $LASTEXITCODE
    "$Name $Version exit $code in {0:N0} s" -f ((Get-Date) - $started).TotalSeconds
    Remove-Item Env:RUSTFLAGS
    if ($code -ne 0) { return $false }
    $exe = Join-Path $root "bin\$Name.exe"
    & $exe --version
    $hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLower()
    "sha256 $hash"
    "bytes  $((Get-Item $exe).Length)"
    [ordered]@{
        tool = $Name
        version = $Version
        built = (Get-Date).ToString("s")
        rustflags = "-C target-feature=+crt-static"
        toolchain = (& rustc "+$Toolchain" -V)
        sha256 = $hash
        licence = "MIT OR Apache-2.0"
    } | ConvertTo-Json | Set-Content (Join-Path $root "built.json") -Encoding UTF8
    return $true
}

$ok = $true
if (-not $Only -or $Only -eq "espflash") { $ok = (Build-Tool "espflash" $EspflashVersion) -and $ok }
if ($Only -eq "espup") { $ok = (Build-Tool "espup" $EspupVersion) -and $ok }
if (-not $ok) { exit 1 }
