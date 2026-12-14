# Asks a running board of the Raspberry Pi Pico family to restart as a drive, the way the
# Arduino IDE does: its serial port is opened at 1200 baud and let go of. Then waits for
# the drive and says what it is.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\ask-for-the-loader.ps1
#
# Only a port whose USB device is Raspberry Pi's (vendor 2E8A) is opened, and only when
# there is exactly one. No other port is touched.
#
# A board that runs MicroPython does not answer that sign (seen on 1.19.1, 13 December 2026).
# It is asked in its own words instead: `machine.bootloader()` at its prompt.
param([int]$WaitSeconds = 12)

$ErrorActionPreference = "Stop"

function Get-LoaderDrives {
    Get-CimInstance Win32_LogicalDisk -Filter "DriveType=2" | ForEach-Object {
        $info = Join-Path ($_.DeviceID + "\") "INFO_UF2.TXT"
        if (Test-Path -LiteralPath $info) {
            [pscustomobject]@{ Root = $_.DeviceID + "\"; Label = $_.VolumeName; Info = (Get-Content -LiteralPath $info) -join " | " }
        }
    }
}

$already = @(Get-LoaderDrives)
if ($already.Count -gt 0) {
    "A board is already waiting as a drive: $($already[0].Root) [$($already[0].Info)]"
    exit 0
}

$devices = @(Get-CimInstance Win32_PnPEntity | Where-Object {
        $_.PNPDeviceID -like 'USB\VID_2E8A&PID_*' -and $_.Name -match '\((COM\d+)\)'
    })
if ($devices.Count -ne 1) {
    "Expected one running board of Raspberry Pi's with a serial port, found $($devices.Count). Nothing was opened."
    exit 2
}
$null = $devices[0].Name -match '\((COM\d+)\)'
$name = $Matches[1]
$claimed = @(Get-CimInstance Win32_PnPEntity | Where-Object {
        $_.Name -match "\($name\)" -and $_.PNPDeviceID -notlike 'USB\VID_2E8A*'
    })
if ($claimed.Count -gt 0) {
    "$name is also the name of another device. Nothing was opened."
    exit 3
}
"The board is on $name [$($devices[0].PNPDeviceID)]."

if ($devices[0].PNPDeviceID -like 'USB\VID_2E8A&PID_0005*') {
    $port = New-Object System.IO.Ports.SerialPort $name, 115200, 'None', 8, 'One'
    $port.DtrEnable = $true
    $port.RtsEnable = $true
    $port.WriteTimeout = 1000
    try {
        $port.Open()
        # Stop what it runs, take its mode for whole programs, and say the word.
        $port.Write([byte[]](13, 3, 3), 0, 3)
        Start-Sleep -Milliseconds 300
        $port.Write([byte[]](1), 0, 1)
        Start-Sleep -Milliseconds 200
        $port.Write("import machine`nmachine.bootloader()`n")
        $port.Write([byte[]](4), 0, 1)
        Start-Sleep -Milliseconds 200
    }
    catch {
        # A board that restarts takes its port away in the middle of this. That is the answer.
        "While asking: $($_.Exception.Message)"
    }
    finally {
        try { $port.Close() } catch { }
    }
    "Asked MicroPython for its loader: machine.bootloader()."
}
else {
    $port = New-Object System.IO.Ports.SerialPort $name, 1200, 'None', 8, 'One'
    $port.DtrEnable = $true
    $port.RtsEnable = $true
    try {
        $port.Open()
        Start-Sleep -Milliseconds 120
        $port.DtrEnable = $false
        $port.RtsEnable = $false
        Start-Sleep -Milliseconds 120
    }
    catch {
        # A board that restarts takes its port away in the middle of this. That is the answer.
        "While asking: $($_.Exception.Message)"
    }
    finally {
        try { $port.Close() } catch { }
    }
    "Asked at 1200 baud and let go."
}

$watch = [System.Diagnostics.Stopwatch]::StartNew()
while ($watch.Elapsed.TotalSeconds -lt $WaitSeconds) {
    $drives = @(Get-LoaderDrives)
    if ($drives.Count -gt 0) {
        "After {0:N1} s the board is a drive: {1} label '{2}' [{3}]" -f $watch.Elapsed.TotalSeconds, $drives[0].Root, $drives[0].Label, $drives[0].Info
        exit 0
    }
    Start-Sleep -Milliseconds 250
}
"No drive came in $WaitSeconds seconds. This board does not answer the sign at 1200 baud."
exit 1
