# Puts the program of a lesson on a real board of the Raspberry Pi Pico family, as Liyab
# gives it for that board, and prints what the board then says.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\lesson-pico.ps1 -Lessons the-memory-map,one-bit-at-a-time
#
# It is tools\hardware\lesson.ps1 for a board that takes its program as a file. What is
# built is the text a student has in the editor: `liyab-check program` writes it out for
# the board, with the pins and the addresses of that board put in. It is sent as the Upload
# button sends it: `liyab --uf2`, which asks the running board to become a drive and copies
# the file. Then the board is heard as the serial monitor hears it.
#
# Exactly one board of the family has to be plugged in and running, with a serial port. An
# upload replaces what the board was running. With -Back, a program is put back at the end:
# the file of a program that was built before, for the same board.
#
# -Files sends sketches that are files, as they are. -Say types lines to the board while it
# is heard, as the Send box of the serial monitor sends them. -Late leaves the board alone
# for so many seconds after the upload, with no monitor open, before it is heard: what a
# monitor that is opened late is shown first.
param(
    [string[]]$Lessons = @(),
    [string[]]$Files = @(),
    [string[]]$Say = @(),
    [int]$Late = 0,
    [string]$Board = "rp2040-zero",
    [int]$Flash = 2097152,
    [int]$Seconds = 8,
    [string]$Back = "",
    [string]$Check = "target\release\liyab-check.exe",
    [string]$Program = "target\release\liyab.exe"
)
$liyab = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $liyab
function Get-Port {
    $boards = @(Get-CimInstance Win32_PnPEntity | Where-Object {
            $_.PNPDeviceID -like 'USB\VID_2E8A&PID_*' -and $_.Name -match '\((COM\d+)\)'
        })
    if ($boards.Count -ne 1) { return $null }
    $null = $boards[0].Name -match '\((COM\d+)\)'
    $Matches[1]
}
function Wait-Port {
    # After a program is copied the board restarts, and its port is gone for a moment.
    foreach ($try in 1..30) {
        $found = Get-Port
        if ($found) { return $found }
        Start-Sleep -Milliseconds 500
    }
    $null
}
# The windows of File Explorer that are open before the run: one that Windows opens for the
# drive of the board is closed after it, as tools\hardware\window.ps1 does.
function Get-FolderWindows {
    $shell = New-Object -ComObject Shell.Application
    @($shell.Windows() | Where-Object { $_.FullName -like '*\explorer.exe' })
}
$before = @(Get-FolderWindows | ForEach-Object { [int64]$_.HWND })
function Close-NewFolderWindows {
    # Only a window that was not there before the run, and that shows the top of a drive
    # that is gone again or can be pulled out, or what Windows shows in such a window once
    # its drive went while it was still opening: the Desktop, or This PC. Three windows of
    # that last kind stood on the owner's screen on 15 December 2026.
    $desktop = [Environment]::GetFolderPath('Desktop')
    foreach ($window in Get-FolderWindows) {
        if ($before -contains [int64]$window.HWND) { continue }
        $where = ''
        try { $where = [string]$window.Document.Folder.Self.Path } catch { }
        $ours = $false
        if ([string]$window.LocationURL -match '^file:///([A-Za-z]):/$') {
            $letter = $Matches[1].ToUpper()
            $drive = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='${letter}:'"
            $ours = (-not $drive -or $drive.DriveType -eq 2)
        } elseif ($where -eq $desktop -or $where -like '::{20D04FE0-3AEA-1069-A2D8-08002B30309D}*') {
            $ours = $true
        }
        if ($ours) {
            try { $window.Quit() } catch { }
        }
    }
}
$port = Get-Port
if (-not $port) {
    "Expected one running board of Raspberry Pi's with a serial port. Nothing was opened or sent."
    exit 2
}
if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
$folder = Join-Path "scratch\hardware\lessons" $Board
New-Item -ItemType Directory -Force -Path $folder | Out-Null
# Copies are run, so that the program can be built again meanwhile.
Copy-Item $Check "scratch\liyab-check-hw.exe" -Force
Copy-Item $Program "scratch\liyab-hw.exe" -Force
$wrong = 0
# Started with -File, a list of names arrives as one word with commas in it.
$sketches = @()
foreach ($lesson in ($Lessons -join ',' -split ',' | Where-Object { $_ })) {
    $sketches += [pscustomobject]@{ Name = $lesson; File = (Join-Path $folder "$lesson.rs"); Lesson = $true }
}
foreach ($given in ($Files -join ',' -split ',' | Where-Object { $_ })) {
    $sketches += [pscustomobject]@{ Name = (Split-Path -Leaf $given); File = $given; Lesson = $false }
}
$typed = @()
foreach ($line in ($Say -join ',' -split ',' | Where-Object { $_ })) {
    $typed += @("--say", $line)
}
foreach ($sketch in $sketches) {
    $lesson = $sketch.Name
    $file = $sketch.File
    "== $lesson on the $Board, at $(Get-Date -Format 'HH:mm:ss')"
    if ($sketch.Lesson) {
        & "scratch\liyab-check-hw.exe" program $lesson --board $Board --to $file 2>&1 | ForEach-Object { "$_" }
        if ($LASTEXITCODE -ne 0) {
            "== no program was written for it. Nothing was sent."
            $wrong += 1
            continue
        }
    }
    $said = @(& "scratch\liyab-check-hw.exe" build $file --board $Board 2>&1 | ForEach-Object { "$_" })
    $said
    $built = $said | Where-Object { $_ -like 'The program: *' } | Select-Object -Last 1
    if (-not $built) {
        "== it did not build. Nothing was sent."
        $wrong += 1
        continue
    }
    $elf = $built.Substring('The program: '.Length)
    $port = Wait-Port
    if (-not $port) {
        "== the board is not there any more. Nothing was sent."
        exit 3
    }
    cmd /c "scratch\liyab-hw.exe --uf2 `"$elf`" $Flash $port 2>&1"
    if ($LASTEXITCODE -ne 0) {
        "== it did not get onto the board: $LASTEXITCODE"
        $wrong += 1
        continue
    }
    Close-NewFolderWindows
    $port = Wait-Port
    if (-not $port) {
        "== the board did not come back with a port."
        $wrong += 1
        continue
    }
    if ($Late -gt 0) {
        "== left alone for $Late s, with no monitor open"
        Start-Sleep -Seconds $Late
    }
    & "scratch\liyab-check-hw.exe" listen --port $port --seconds $Seconds @typed 2>&1 | ForEach-Object { "$_" }
}
if ($Back) {
    "== putting back $Back, at $(Get-Date -Format 'HH:mm:ss')"
    $port = Wait-Port
    if ($port) {
        cmd /c "scratch\liyab-hw.exe --uf2 `"$Back`" $Flash $port 2>&1"
        "== putting it back said $LASTEXITCODE"
        Close-NewFolderWindows
        $port = Wait-Port
        if ($port) {
            & "scratch\liyab-check-hw.exe" listen --port $port --seconds 4 2>&1 | ForEach-Object { "$_" }
        }
    } else {
        "== the board is not there: nothing was put back."
        $wrong += 1
    }
}
# Windows opens the window of the drive a moment after the drive is there, and sometimes
# after the board has gone again: one was left open on 14 December 2026, in front of what
# the owner was doing. So it is looked for once more, after a while.
Start-Sleep -Seconds 3
Close-NewFolderWindows
"== done at $(Get-Date -Format 'HH:mm:ss'), $wrong wrong"
exit $wrong
