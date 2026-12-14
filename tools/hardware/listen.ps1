# Reads what a board of the Raspberry Pi Pico family says over its USB serial port, for
# so many seconds, each line with the moment it came.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\listen.ps1 -Seconds 10
#
# Only a port whose USB device is Raspberry Pi's (vendor 2E8A) is opened, and only when
# there is exactly one. No other port is touched.
param([double]$Seconds = 8, [string]$Send = "")

$ErrorActionPreference = "Stop"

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
"Listening on $name [$($devices[0].PNPDeviceID)] for $Seconds s."

$port = New-Object System.IO.Ports.SerialPort $name, 115200, 'None', 8, 'One'
$port.Encoding = [System.Text.Encoding]::UTF8
$port.DtrEnable = $true
$port.RtsEnable = $true
$port.Open()
try {
    if ($Send) {
        $port.Write($Send)
    }
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $pending = ""
    $count = 0
    while ($watch.Elapsed.TotalSeconds -lt $Seconds) {
        if ($port.BytesToRead -gt 0) {
            $pending += $port.ReadExisting()
            while ($pending.Contains("`n")) {
                $end = $pending.IndexOf("`n")
                $line = $pending.Substring(0, $end).TrimEnd("`r")
                $pending = $pending.Substring($end + 1)
                $count += 1
                "{0,7:N2} s  {1}" -f $watch.Elapsed.TotalSeconds, $line
            }
        }
        else {
            Start-Sleep -Milliseconds 10
        }
    }
    if ($pending) {
        "{0,7:N2} s  {1}  (no line end yet)" -f $watch.Elapsed.TotalSeconds, $pending
    }
    "$count lines in $Seconds s."
}
finally {
    $port.Close()
}
