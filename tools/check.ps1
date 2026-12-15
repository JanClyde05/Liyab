# Individual developer checks. For the full offline release gate with a live report,
# run Verify Liyab.cmd or python tools/verify.py --profile full from the project folder.
# This smaller entry point still works on a checkout without the local voice bank.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\check.ps1 -Window -Boards
#
# Without a switch it runs what takes minutes: the kit, the build and the tests. -Window adds
# the scripts that work the window at four sizes. -Boards adds every example and every lesson
# for every board, which takes hours. Nothing here uploads or opens a serial port.
param(
    [switch]$Window,
    [switch]$Boards,
    [string]$Sizes = "1280x720,1366x705,1100x620,960x540"
)

$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
# Everything is done in a home of its own, so nothing lands in the Liyab of the person.
$env:LIYAB_HOME = Join-Path $root "scratch\home"
$logs = Join-Path $root "scratch\check"
New-Item -ItemType Directory -Force -Path $logs | Out-Null

$steps = @(
    @{ Name = "The kit, tested on this computer"; Log = "kit.log"; Dir = "crates\liyab-core\kit";
       Command = "cargo test --target-dir `"$root\scratch\kit-target`"" },
    @{ Name = "Liyab builds"; Log = "build.log"; Dir = ".";
       Command = "cargo build --release -j 3 --workspace" },
    # Every crate is tested even when one of them fails: without --no-fail-fast a failure
    # in the first crate hides the tests of the others.
    @{ Name = "The tests of Liyab"; Log = "tests.log"; Dir = ".";
       Command = "cargo test --release -j 3 --workspace --no-fail-fast" }
)
if ($Window) {
    $steps += @{ Name = "The window, worked by its scripts"; Log = "window.log"; Dir = ".";
                 Command = "powershell -NoProfile -ExecutionPolicy Bypass -File tools\run-all.ps1 -Sizes $Sizes" }
}
if ($Boards) {
    $steps += @{ Name = "Every example and lesson, for every board"; Log = "boards.log"; Dir = ".";
                 Command = "tools\check-all.cmd" }
}

$results = @()
foreach ($step in $steps) {
    $log = Join-Path $logs $step.Log
    Write-Host ("{0} ..." -f $step.Name)
    $started = Get-Date
    Push-Location (Join-Path $root $step.Dir)
    $line = "$($step.Command) > `"$log`" 2>&1"
    & cmd /c $line
    $code = $LASTEXITCODE
    Pop-Location
    $seconds = [int]((Get-Date) - $started).TotalSeconds

    # What the step said of itself, where it counts something.
    $said = ""
    $counted = Select-String -Path $log -Pattern "test result: ok\. (\d+) passed"
    if ($counted) {
        $tests = 0
        foreach ($found in $counted) { $tests += [int]$found.Matches[0].Groups[1].Value }
        $said = "$tests tests pass"
    }
    $result = "passed"
    if ($code -ne 0) { $result = "FAILED ($code)" }
    $results += [pscustomobject]@{ Step = $step.Name; Result = $result; Seconds = $seconds; Said = $said; Log = $log }
    if ($code -ne 0) { break }
}

$results | Format-Table -AutoSize Step, Result, Seconds, Said | Out-String -Width 200 | Write-Host
$failed = @($results | Where-Object { $_.Result -ne "passed" })
if ($failed.Count -gt 0) {
    Write-Host ("It stopped there. The log is {0}" -f $failed[0].Log)
    exit 1
}
Write-Host "All of it passed."
exit 0
