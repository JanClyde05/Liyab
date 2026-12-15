# Works the application through one or more scripts, one after another, and saves the pictures
# they ask for in scratch\shots.
#
#   powershell -ExecutionPolicy Bypass -File tools\run-scripts.ps1 -Names 01-start,02-lesson
#   powershell -ExecutionPolicy Bypass -File tools\run-scripts.ps1 -Names 07-sizes -Size 1100x620
#
# A copy of the application is run, so that it can be built again while a script is working.
# With -Size the window is that many points wide and high, and what a script saves in
# scratch\shots\sizes is moved to scratch\shots\sizes-<size> when it ends.
#
# The program that is run is the one cargo built: in target\release, or, when
# CARGO_TARGET_DIR names another folder to build in, in the release folder of that one.
# That is how a new program is tried while the one in target\release is open and in use.
param([string[]]$Names, [string]$Size = "")
$liyab = Split-Path -Parent $PSScriptRoot
Set-Location $liyab
if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
New-Item -ItemType Directory -Force -Path "scratch\shots" | Out-Null
$built = "target\release"
if ($env:CARGO_TARGET_DIR) { $built = Join-Path $env:CARGO_TARGET_DIR "release" }
Copy-Item (Join-Path $built "liyab.exe") "scratch\liyab-run.exe" -Force
$window = ""
if ($Size) { $window = "--size $Size" }
# -File hands a list like a,b over as one string, so it is split here.
foreach ($name in ($Names -join "," -split ",")) {
    $started = Get-Date
    if ($Size) { New-Item -ItemType Directory -Force -Path "scratch\shots\sizes" | Out-Null }
    cmd /c "scratch\liyab-run.exe --aside $window --script tools\scripts\$name.script > scratch\app-run-$name.log 2>&1"
    $code = $LASTEXITCODE
    "$name exit=$code seconds=$([int]((Get-Date) - $started).TotalSeconds)"
    Get-Content "scratch\app-run-$name.log" | Select-Object -First 12
    if ($Size -and (Test-Path "scratch\shots\sizes")) {
        # Only a script that saved something there replaces what an earlier run kept.
        if (Get-ChildItem "scratch\shots\sizes" -File) {
            $kept = "scratch\shots\sizes-$Size"
            if (Test-Path $kept) { Remove-Item $kept -Recurse -Force }
            Move-Item "scratch\shots\sizes" $kept
        } else {
            Remove-Item "scratch\shots\sizes" -Force
        }
    }
}
