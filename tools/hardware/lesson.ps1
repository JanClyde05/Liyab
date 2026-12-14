# Puts the program of a lesson on a real board of Espressif's, as Liyab gives it for that
# board, and prints what the board then says.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\lesson.ps1 -Serial AA:BB:CC:DD:EE:FF -Lessons the-memory-map,one-bit-at-a-time
#
# What is built is the text a student has in the editor: `liyab-check program` writes it out
# for the board, with the pins and the addresses of that board put in. It is sent with the
# command the Upload button runs, and heard as the serial monitor hears. So a sentence of a
# lesson about what a real chip prints can be held against a real chip.
#
# The board is the one board of Espressif's with that number, and tools\hardware\port-of.ps1
# decides whether it may be used. An upload replaces what the board was running: a board
# that holds somebody's program is copied first, and the copy is put back after.
#
# -Say types lines to the board while it is heard, as the Send box of the serial monitor
# sends them.
param(
    [Parameter(Mandatory = $true)][string]$Serial,
    [Parameter(Mandatory = $true)][string[]]$Lessons,
    [string[]]$Say = @(),
    [string]$Board = "esp32-c3-supermini",
    [int]$Seconds = 8,
    [string]$Check = "target\release\liyab-check.exe"
)
$liyab = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $liyab
$port = & tools\hardware\port-of.ps1 -Serial $Serial
if ($LASTEXITCODE -ne 0) {
    $port
    exit 1
}
if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
$folder = Join-Path "scratch\hardware\lessons" $Board
New-Item -ItemType Directory -Force -Path $folder | Out-Null
# Started with -File, a list of names arrives as one word with commas in it.
$typed = @()
foreach ($line in ($Say -join ',' -split ',' | Where-Object { $_ })) {
    $typed += @("--say", $line)
}
foreach ($lesson in ($Lessons -join ',' -split ',')) {
    $file = Join-Path $folder "$lesson.rs"
    "== $lesson on the $Board, at $(Get-Date -Format 'HH:mm:ss')"
    & $Check program $lesson --board $Board --to $file 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) {
        "== no program was written for it. Nothing was sent."
        exit 2
    }
    & $Check upload $file --board $Board --port $port 2>&1 | ForEach-Object { "$_" }
    if ($LASTEXITCODE -ne 0) {
        "== it did not get onto the board: $LASTEXITCODE"
        exit 3
    }
    & $Check listen --port $port --seconds $Seconds @typed 2>&1 | ForEach-Object { "$_" }
}
"== done at $(Get-Date -Format 'HH:mm:ss')"
