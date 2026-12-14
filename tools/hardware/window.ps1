# Works the real window on a real board. The script it runs may press Upload and open the
# serial monitor, on one port and on no other: the port of the board that is found here.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\window.ps1 -Script tools\hardware\rp2040-zero.script
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\window.ps1 -Script tools\hardware\esp32-c3.script -Serial AA:BB:CC:DD:EE:FF
#
# Without -Serial the board is one of the Raspberry Pi Pico family (USB maker 2E8A), and
# exactly one of those has to be plugged in. With -Serial it is the one board of Espressif's
# with that number, and tools\hardware\port-of.ps1 decides whether it may be used.
#
# In the script, {PORT} stands for the port that was found. The window is off the screen and
# silent, as in every run by a script. An upload replaces what the board was running.
#
# With -Hold a second program has the port open while the window works, as the serial monitor
# of another tool would: `liyab-check listen`, which only reads. That is for the scripts that
# show what Lia says when the port is taken, and they send nothing to the board.
param(
    [Parameter(Mandatory = $true)][string]$Script,
    [string]$Serial = "",
    [string]$Size = "1280x720",
    [string]$Program = "target\release\liyab.exe",
    [switch]$Hold
)
$liyab = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $liyab
if ($Serial) {
    $port = & tools\hardware\port-of.ps1 -Serial $Serial
    if ($LASTEXITCODE -ne 0) {
        $port
        exit 1
    }
}
else {
    $boards = @(Get-CimInstance Win32_PnPEntity | Where-Object {
            $_.PNPDeviceID -like 'USB\VID_2E8A&PID_*' -and $_.Name -match '\((COM\d+)\)'
        })
    if ($boards.Count -ne 1) {
        "Expected one running board of Raspberry Pi's with a serial port, found $($boards.Count). Nothing was opened."
        exit 2
    }
    $null = $boards[0].Name -match '\((COM\d+)\)'
    $port = $Matches[1]
}
if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
New-Item -ItemType Directory -Force -Path "scratch\hardware", "scratch\shots" | Out-Null
$run = Join-Path "scratch\hardware" ((Split-Path -Leaf $Script) + ".run")
(Get-Content $Script) -replace '\{PORT\}', $port | Set-Content $run -Encoding ascii
# A copy is run, so that the program can be built again meanwhile.
Copy-Item $Program "scratch\liyab-hw.exe" -Force
# The windows of File Explorer that are open before the run. An upload to a board that becomes
# a drive can have Windows open one for that drive (AutoPlay). The window of the program asks
# Windows not to, but only the window in front is asked, and the window of a run by a script
# is never in front. So what such a run leaves is closed after it: a window that was not
# there before, and that shows the top of a drive that is gone again or can be pulled out,
# or what Windows shows in its place once the drive is gone.
function Get-FolderWindows {
    $shell = New-Object -ComObject Shell.Application
    @($shell.Windows() | Where-Object { $_.FullName -like '*\explorer.exe' })
}
$before = @(Get-FolderWindows | ForEach-Object { [int64]$_.HWND })
$holder = $null
if ($Hold) {
    # A copy of the tool is run, for the same reason as the copy of the program.
    Copy-Item "target\release\liyab-check.exe" "scratch\liyab-check-hw.exe" -Force
    $holder = Start-Process -FilePath "scratch\liyab-check-hw.exe" -ArgumentList "listen", "--port", $port, "--seconds", "90" `
        -WindowStyle Hidden -PassThru -RedirectStandardOutput "scratch\hardware\holder.log"
    Start-Sleep -Seconds 2
    if ($holder.HasExited) {
        "The second program could not open $port to hold it. Nothing else was done."
        Get-Content "scratch\hardware\holder.log"
        exit 6
    }
    "== $port is held open by a second program"
}
"== the window on $port, with $Script, at $(Get-Date -Format 'HH:mm:ss')"
# Only this one port may be opened or written to by the script.
$env:LIYAB_SCRIPT_MAY_USE = $port
cmd /c "scratch\liyab-hw.exe --aside --size $Size --script $run 2>&1"
$code = $LASTEXITCODE
Remove-Item Env:\LIYAB_SCRIPT_MAY_USE
if ($holder -and -not $holder.HasExited) {
    Stop-Process -Id $holder.Id -Force
}
Start-Sleep -Milliseconds 800
# The window Windows opened for the drive of the board closes by itself when the drive goes,
# most times. When the drive went while that window was still opening, Windows leaves it
# standing and shows the Desktop in it, or This PC: three such stood on the owner's screen
# on 15 December 2026. So a window that was not there before the run is closed when it shows
# the top of a drive that is gone or can be pulled out, the Desktop, or This PC.
$desktop = [Environment]::GetFolderPath('Desktop')
foreach ($window in Get-FolderWindows) {
    if ($before -contains [int64]$window.HWND) { continue }
    $where = ''
    try { $where = [string]$window.Document.Folder.Self.Path } catch { }
    $shows = ''
    if ([string]$window.LocationURL -match '^file:///([A-Za-z]):/$') {
        $letter = $Matches[1].ToUpper()
        $drive = Get-CimInstance Win32_LogicalDisk -Filter "DeviceID='${letter}:'"
        if (-not $drive -or $drive.DriveType -eq 2) { $shows = "the drive ${letter}:" }
    } elseif ($where -eq $desktop) {
        $shows = "a drive that was gone, and showed the Desktop"
    } elseif ($where -like '::{20D04FE0-3AEA-1069-A2D8-08002B30309D}*') {
        $shows = "a drive that was gone, and showed This PC"
    }
    if ($shows) {
        try { $window.Quit() } catch { }
        "== closed the window Windows had opened for $shows"
    }
}
"== the window ended with $code at $(Get-Date -Format 'HH:mm:ss')"
exit $code
