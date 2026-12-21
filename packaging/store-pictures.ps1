# The pictures of the Microsoft Store listing, at 1366x768, the smallest size the Store takes.
#
# They are the program's own pictures: each scene in packaging\store-scenes is a script of the window
# (the commands of tools\scripts, cut to the moment of the picture), and the program writes what it
# drew. Each scene runs in a new folder, scratch\store\runs\<scene>, in the environment
# tools\verify.py gives its window stage (Liyab's test home, Cargo offline), off the edge of the
# screen (--aside). Its window is raised to above-normal priority, as the window stage's are,
# because a script waits fixed times.
#
# A scene whose name ends in -ready is taken with an empty Liyab home and with the developer's own
# Rust hidden: what Tools offers on a computer that has no Rust yet. Nothing is pressed there.
#
# Which program draws them: -Run ID takes the file the window stage of that full verification worked
# (scratch\verification\ID\windows\liyab.exe); -Program PATH any other.
#
# Scenes that press Verify build in Liyab's test home. Do not take them while a verification
# compiles firmware there: both would write the same project folders.
#
# Look at every picture before it goes into the listing: no path of this computer, no name.
# -Publish then copies the pictures that are there to docs\pictures\store, with the 300 x 300 tile of
# the package (scratch\msix\layout\Assets\Square150x150Logo.scale-200.png). It takes no new picture.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File packaging\store-pictures.ps1 -Run ID
#        [-Scenes "1-start,2-lesson"] [-Size 1366x768]
#        powershell -NoProfile -ExecutionPolicy Bypass -File packaging\store-pictures.ps1 -Publish
param(
    [string]$Run = "",
    [string]$Program = "",
    [string]$Scenes = "",
    [string]$Size = "1366x768",
    [switch]$Publish
)
$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$store = Join-Path $root "scratch\store"
$sceneFolder = Join-Path $PSScriptRoot "store-scenes"
$wanted = if ($Scenes) {
    @($Scenes -split "," | ForEach-Object { $_.Trim() } | Where-Object { $_ })
} else {
    @(Get-ChildItem $sceneFolder -Filter "*.script" | Sort-Object Name | ForEach-Object { $_.BaseName })
}

if ($Publish) {
    $pictures = Join-Path $root "docs\pictures\store"
    New-Item -ItemType Directory -Force -Path $pictures | Out-Null
    foreach ($scene in $wanted) {
        $picture = Join-Path $store "runs\$scene\scratch\shots\$scene.png"
        if (-not (Test-Path $picture)) { throw "No picture of ${scene}: $picture" }
        Copy-Item $picture (Join-Path $pictures "$scene.png") -Force
        "{0}.png  {1:N0} bytes" -f $scene, (Get-Item $picture).Length
    }
    $tile = Join-Path $root "scratch\msix\layout\Assets\Square150x150Logo.scale-200.png"
    if (-not (Test-Path $tile)) { throw "No tile: $tile. Make the package first (packaging\make-msix.ps1)." }
    Copy-Item $tile (Join-Path $pictures "tile-300.png") -Force
    "tile-300.png  {0:N0} bytes" -f (Get-Item $tile).Length
    exit 0
}

if ($Run -and $Program) { throw "Give -Run or -Program, not both." }
if (-not $Run -and -not $Program) { throw "Give -Run ID (a full verification) or -Program PATH." }
$picturing = if ($Run) { Join-Path $root "scratch\verification\$Run\windows\liyab.exe" } else { [System.IO.Path]::GetFullPath($Program) }
if (-not (Test-Path $picturing)) { throw "No program: $picturing" }
"program {0}, SHA-256 {1}" -f $picturing, (Get-FileHash $picturing -Algorithm SHA256).Hash.ToLowerInvariant()

# What a scene's window is given, and what is put back afterwards.
function Set-Environment([hashtable]$Values) {
    $before = @{}
    foreach ($name in $Values.Keys) {
        $before[$name] = [Environment]::GetEnvironmentVariable($name, "Process")
        [Environment]::SetEnvironmentVariable($name, $Values[$name], "Process")
    }
    return $before
}
$inherited = @{}
Get-ChildItem Env: | Where-Object { $_.Name -like "LIYAB_*" } | ForEach-Object { $inherited[$_.Name] = $null }
$common = @{ CARGO_NET_OFFLINE = "true"; CARGO_TERM_COLOR = "never"; PYTHONUTF8 = "1"; RUST_BACKTRACE = "0" }
$testHome = @{
    LIYAB_HOME = (Join-Path $root "scratch\home")
    CARGO_TARGET_DIR = (Join-Path $root "scratch\verification-target")
}
$nobody = Join-Path $store "nobody"
$noRust = @{
    LIYAB_HOME = (Join-Path $store "empty-home")
    RUSTUP_HOME = (Join-Path $nobody "rustup")
    CARGO_HOME = (Join-Path $nobody "cargo")
    RUSTUP_TOOLCHAIN = $null; RUSTC = $null; RUSTC_WRAPPER = $null; RUSTFLAGS = $null; CARGO_TARGET_DIR = $null
    PATH = (($env:PATH -split ";") | Where-Object {
        $_ -and $_ -notmatch '\\\.cargo\\bin' -and $_ -notmatch 'Microsoft Visual Studio' -and $_ -notmatch 'Windows Kits'
    }) -join ";"
}

$failed = 0
foreach ($scene in $wanted) {
    $script = Join-Path $sceneFolder "$scene.script"
    if (-not (Test-Path $script)) { throw "No scene: $script" }
    $case = Join-Path $store "runs\$scene"
    if (Test-Path $case) { Remove-Item $case -Recurse -Force }
    New-Item -ItemType Directory -Force -Path (Join-Path $case "scratch\shots"), (Join-Path $case "scratch\elsewhere\class") | Out-Null
    $values = @{}
    foreach ($set in $inherited, $common) { foreach ($name in $set.Keys) { $values[$name] = $set[$name] } }
    if ($scene -like "*-ready") {
        foreach ($folder in $noRust.LIYAB_HOME, $nobody) {
            if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
            New-Item -ItemType Directory -Force -Path $folder | Out-Null
        }
        foreach ($name in $noRust.Keys) { $values[$name] = $noRust[$name] }
    } else {
        foreach ($name in $testHome.Keys) { $values[$name] = $testHome[$name] }
    }
    $before = Set-Environment $values
    $began = Get-Date
    try {
        $window = Start-Process -FilePath $picturing `
            -ArgumentList @("--aside", "--size", $Size, "--script", "`"$script`"") `
            -WorkingDirectory $case `
            -RedirectStandardOutput (Join-Path $case "app.log") `
            -RedirectStandardError (Join-Path $case "app.err") `
            -PassThru
        # Without its handle kept, PowerShell has no exit code for a program it did not wait for.
        $null = $window.Handle
        try { $window.PriorityClass = "AboveNormal" } catch {}
        if (-not $window.WaitForExit(300000)) {
            $window.Kill()
            "{0}  stopped after five minutes" -f $scene
            $failed += 1
            continue
        }
    } finally {
        $null = Set-Environment $before
    }
    $seconds = [int]((Get-Date) - $began).TotalSeconds
    $picture = Join-Path $case "scratch\shots\$scene.png"
    $said = (Get-Content (Join-Path $case "app.err") -Raw -ErrorAction SilentlyContinue)
    if ($window.ExitCode -ne 0 -or -not (Test-Path $picture)) {
        $failed += 1
        "{0}  exit {1} in {2} s, no picture: {3}" -f $scene, $window.ExitCode, $seconds, "$said".Trim()
    } else {
        "{0}  exit 0 in {1} s, {2:N0} bytes" -f $scene, $seconds, (Get-Item $picture).Length
    }
}
"ended {0}, {1} of {2} scenes failed" -f (Get-Date -Format "HH:mm:ss"), $failed, $wanted.Count
if ($failed) { exit 1 }
