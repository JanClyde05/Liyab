# One sketch built for two boards of the same chip, turn about: the first, the second, the
# first again, the second again. The program of each board must be its own. The sketch says
# the name of its board, so the program has that name in it, and must not have the other's.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\two-boards.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\two-boards.ps1 -Check scratch\an-older-liyab-check.exe -Home scratch\another-home
#
# On 14 December 2026 this was not so. Two boards of one chip shared the folder in which the
# compiler keeps its work, and a blink built for the Raspberry Pi Pico had the light of the
# RP2040-Zero in it. Each board has a folder of its own now. This builds for real, so the
# first run in an empty home takes minutes. Nothing here uploads or opens a port.
param(
    [string]$Check = "target\release\liyab-check.exe",
    [string]$LiyabHome = "scratch\home"
)
$liyab = Split-Path -Parent $PSScriptRoot
Set-Location $liyab
$env:LIYAB_HOME = Join-Path $liyab $LiyabHome
$sketch = "kit-first-light"
$pairs = @(
    @{ Boards = @("rp2040-zero", "pico"); Names = @("Waveshare RP2040-Zero", "Raspberry Pi Pico"); Chip = "rp2040" },
    @{ Boards = @("esp32-c3-supermini", "esp32-c3-devkitm-1"); Names = @("ESP32-C3 Super Mini", "ESP32-C3-DevKitM-1"); Chip = "esp32c3" }
)
$wrong = 0
foreach ($pair in $pairs) {
    foreach ($turn in 0, 1, 0, 1) {
        $board = $pair.Boards[$turn]
        $said = & $Check examples --board $board --only $sketch | Select-Object -Last 1
        # The program: in the folder of the board, or, as it was before, in the folder of its chip.
        $found = @(Get-ChildItem (Join-Path $env:LIYAB_HOME "target\*-$board\*\release\example-$sketch") -ErrorAction SilentlyContinue)
        if (-not $found) {
            $found = @(Get-ChildItem (Join-Path $env:LIYAB_HOME "target\*-$($pair.Chip)\*\release\example-$sketch") -ErrorAction SilentlyContinue)
        }
        if (-not $found) {
            "{0,-20} no program was found. {1}" -f $board, "$said".Trim()
            $wrong += 1
            continue
        }
        $text = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes($found[0].FullName))
        $own = $text.Contains($pair.Names[$turn])
        $others = $text.Contains($pair.Names[1 - $turn])
        $verdict = "its own program"
        if (-not $own -or $others) {
            $verdict = "NOT its own program"
            $wrong += 1
        }
        "{0,-20} {1,-52} its own name in it: {2,-5} the other board's: {3,-5} {4}" -f $board, "$said".Trim(), $own, $others, $verdict
    }
}
"wrong=$wrong"
exit $wrong
