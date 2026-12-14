# Says which serial port one board is on, by the number its maker gave that one board, and
# refuses when anything is unclear. Everything here that touches a board of Espressif's asks
# this first.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\port-of.ps1 -Serial AA:BB:CC:DD:EE:FF
#
# An ESP32-C3 and an ESP32-S3 show the same two USB numbers (303A:1001), so the kind of a
# board cannot be told from them. The number of the one board can: it is its address, and it
# is in what the computer knows of the device. Reading that opens nothing.
#
# It answers with the name of the port, and ends with 0, only when all of this holds:
#   - exactly one board of Espressif's (303A) is plugged in,
#   - its number is the one that was asked for,
#   - that number is not in scratch\never-touch.txt, a list kept on this computer of boards
#     that are busy with other work and must never be opened or written to.
# Otherwise it says why and ends with a number that is not 0, and nothing was opened.
param([Parameter(Mandatory = $true)][string]$Serial)

$ErrorActionPreference = "Stop"
$liyab = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$never = @()
$list = Join-Path $liyab "scratch\never-touch.txt"
if (Test-Path $list) {
    $never = @(Get-Content $list | ForEach-Object { ($_ -split "#")[0].Trim().ToUpper() } | Where-Object { $_ })
}
$wanted = $Serial.Trim().ToUpper()
if ($never -contains $wanted) {
    "$wanted is on the list of boards that are never touched. Nothing was opened."
    exit 4
}
# The boards themselves, each with its number at the end of its name.
$boards = @(Get-CimInstance Win32_PnPEntity | Where-Object { $_.PNPDeviceID -match '^USB\\VID_303A&PID_[0-9A-F]{4}\\' })
$numbers = @($boards | ForEach-Object { ($_.PNPDeviceID -split '\\')[-1].ToUpper() })
foreach ($number in $numbers) {
    if ($never -contains $number) {
        "A board that is never touched is plugged in ($number). Nothing was opened."
        exit 4
    }
}
if ($boards.Count -ne 1) {
    "Expected one board of Espressif's, found $($boards.Count). Nothing was opened."
    exit 2
}
if ($numbers[0] -ne $wanted) {
    "The board that is plugged in is $($numbers[0]), not $wanted. Nothing was opened."
    exit 3
}
$ports = @(Get-CimInstance Win32_PnPEntity | Where-Object {
        $_.PNPDeviceID -match '^USB\\VID_303A&PID_[0-9A-F]{4}&MI_' -and $_.Name -match '\((COM\d+)\)'
    })
if ($ports.Count -ne 1) {
    "The board has $($ports.Count) serial ports where one was expected. Nothing was opened."
    exit 5
}
$null = $ports[0].Name -match '\((COM\d+)\)'
$Matches[1]
exit 0
