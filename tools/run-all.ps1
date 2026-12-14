# Works the application through every script at each size of window asked for, and keeps the
# pictures of each size apart, in scratch\shots\at-<size>.
#
#   powershell -ExecutionPolicy Bypass -File tools\run-all.ps1
#   powershell -ExecutionPolicy Bypass -File tools\run-all.ps1 -Sizes 1280x720,1100x620,960x540
#   powershell -ExecutionPolicy Bypass -File tools\run-all.ps1 -Sizes 1366x705 -Names 09-intro,10-lia
#
# It ends with the number of scripts that did not end well: 0 when every one of them did.
# No script opens a serial port or writes to a board.
param([string[]]$Sizes = @("1280x720"), [string[]]$Names = @())
$liyab = Split-Path -Parent $PSScriptRoot
Set-Location $liyab
if (-not $Names) {
    $Names = Get-ChildItem "tools\scripts\*.script" | Sort-Object Name | ForEach-Object { $_.BaseName }
}
$wrong = 0
foreach ($size in ($Sizes -join "," -split ",")) {
    $began = Get-Date
    "== $size"
    $kept = "scratch\shots\at-$size"
    New-Item -ItemType Directory -Force -Path $kept | Out-Null
    $said = & powershell -NoProfile -ExecutionPolicy Bypass -File "tools\run-scripts.ps1" `
        -Names ($Names -join ",") -Size $size
    foreach ($line in $said) {
        if ($line -match "^(\S+) exit=(-?\d+) seconds=\d+$") {
            $line
            if ($Matches[2] -ne "0") { $wrong += 1 }
        } elseif ($line -match "expected|cannot|error|panicked") {
            "   $line"
        }
    }
    # The pictures of this run, and only of this run, go with their size, and are counted.
    $taken = 0
    Get-ChildItem "scratch\shots\*.png" |
        Where-Object { $_.LastWriteTime -ge $began } |
        ForEach-Object {
            Move-Item $_.FullName (Join-Path $kept $_.Name) -Force
            $taken += 1
        }
    $sizes = "scratch\shots\sizes-$size"
    if (Test-Path $sizes) {
        Get-ChildItem "$sizes\*.png" | ForEach-Object {
            Move-Item $_.FullName (Join-Path $kept ("07-" + $_.Name)) -Force
            $taken += 1
        }
        Remove-Item $sizes -Recurse -Force
    }
    "   $taken pictures of this run in $kept"
}
"wrong=$wrong"
exit $wrong
