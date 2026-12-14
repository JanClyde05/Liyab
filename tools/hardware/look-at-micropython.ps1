# Looks at what is on a Raspberry Pi Pico-family board while it still runs MicroPython, and
# keeps a copy of its files, before anything is written to the board.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\hardware\look-at-micropython.ps1
#
# Only a port whose USB device says it is a MicroPython board of Raspberry Pi's (2E8A:0005)
# is opened, and only when there is exactly one. No other port is touched.
param(
    [string]$Keep = "scratch\hardware\rp2040-zero-as-it-came",
    [int]$MostBytes = 400000
)

$ErrorActionPreference = "Stop"
$liyab = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Set-Location $liyab

$devices = @(Get-CimInstance Win32_PnPEntity | Where-Object {
        $_.PNPDeviceID -like 'USB\VID_2E8A&PID_0005*' -and $_.Name -match '\((COM\d+)\)'
    })
if ($devices.Count -ne 1) {
    "Expected one MicroPython board of Raspberry Pi's, found $($devices.Count). Nothing was opened."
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

$port = New-Object System.IO.Ports.SerialPort $name, 115200, 'None', 8, 'One'
$port.Encoding = [System.Text.Encoding]::GetEncoding(28591)
$port.ReadTimeout = 500
$port.WriteTimeout = 2000
$port.DtrEnable = $true
$port.RtsEnable = $true

function Read-UntilQuiet([int]$QuietMs = 300, [int]$AtMostMs = 4000) {
    $text = New-Object System.Text.StringBuilder
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    $last = 0
    while ($watch.ElapsedMilliseconds -lt $AtMostMs) {
        if ($port.BytesToRead -gt 0) {
            [void]$text.Append($port.ReadExisting())
            $last = $watch.ElapsedMilliseconds
        }
        elseif ($watch.ElapsedMilliseconds - $last -gt $QuietMs) {
            break
        }
        else {
            Start-Sleep -Milliseconds 20
        }
    }
    $text.ToString()
}

# Runs Python on the board in its raw mode: what it printed, and what went wrong.
function Invoke-Board([string]$Code, [int]$AtMostMs = 20000) {
    $bytes = [System.Text.Encoding]::UTF8.GetBytes($Code)
    for ($at = 0; $at -lt $bytes.Length; $at += 128) {
        $count = [Math]::Min(128, $bytes.Length - $at)
        $port.Write($bytes, $at, $count)
        Start-Sleep -Milliseconds 15
    }
    $port.Write([byte[]](4), 0, 1)
    $text = New-Object System.Text.StringBuilder
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    while ($watch.ElapsedMilliseconds -lt $AtMostMs) {
        if ($port.BytesToRead -gt 0) {
            [void]$text.Append($port.ReadExisting())
            $soFar = $text.ToString()
            if (($soFar.Split([char]4).Count -ge 3) -and $soFar.EndsWith(">")) {
                break
            }
        }
        else {
            Start-Sleep -Milliseconds 20
        }
    }
    $parts = $text.ToString().Split([char]4)
    $printed = $parts[0]
    if ($printed.StartsWith("OK")) {
        $printed = $printed.Substring(2)
    }
    $wrong = ""
    if ($parts.Count -gt 1) {
        $wrong = $parts[1]
    }
    [pscustomobject]@{ Printed = $printed; Wrong = $wrong }
}

$port.Open()
try {
    # Stop whatever it runs, then ask for the mode that takes a whole program at once.
    $port.Write([byte[]](13, 3, 3), 0, 3)
    Start-Sleep -Milliseconds 400
    $null = Read-UntilQuiet
    $port.Write([byte[]](1), 0, 1)
    $greeting = Read-UntilQuiet -QuietMs 400
    if ($greeting -notmatch "raw REPL") {
        "The board did not answer as MicroPython does. It said: [$($greeting.Trim())]"
        exit 4
    }

    $look = @'
import os, machine, ubinascii
print("uname", os.uname())
print("id", ubinascii.hexlify(machine.unique_id()).decode())
try:
    s = os.statvfs("/")
    print("files-room", s[0] * s[2], "free", s[0] * s[3])
except Exception as e:
    print("files-room-error", e)
def walk(d):
    for name in os.listdir(d):
        p = d + ("" if d.endswith("/") else "/") + name
        st = os.stat(p)
        if st[0] & 0x4000:
            print("DIR", p)
            walk(p)
        else:
            print("FILE", st[6], p)
walk("/")
'@
    $seen = Invoke-Board $look
    "--- what the board says of itself ---"
    $seen.Printed.Trim()
    if ($seen.Wrong.Trim()) {
        "--- and what went wrong ---"
        $seen.Wrong.Trim()
    }

    $files = @()
    foreach ($line in ($seen.Printed -split "`n")) {
        if ($line.Trim() -match '^FILE (\d+) (.+)$') {
            $files += [pscustomobject]@{ Bytes = [int]$Matches[1]; Path = $Matches[2].Trim() }
        }
    }
    $total = ($files | Measure-Object -Property Bytes -Sum).Sum
    if (-not $total) {
        $total = 0
    }
    "--- $($files.Count) files, $total bytes ---"
    if ($total -gt $MostBytes) {
        "More than $MostBytes bytes: nothing was copied. Run again with -MostBytes."
    }
    else {
        New-Item -ItemType Directory -Force -Path $Keep | Out-Null
        foreach ($file in $files) {
            $quoted = $file.Path.Replace("\", "\\").Replace("'", "\'")
            $read = "import ubinascii`nf = open('$quoted', 'rb')`nwhile True:`n    b = f.read(192)`n    if not b:`n        break`n    print(ubinascii.hexlify(b).decode())`nf.close()`n"
            $got = Invoke-Board $read 40000
            $hex = $got.Printed -replace '\s', ''
            $bytes = New-Object byte[] ([int]($hex.Length / 2))
            for ($at = 0; $at -lt $bytes.Length; $at++) {
                $bytes[$at] = [Convert]::ToByte($hex.Substring(2 * $at, 2), 16)
            }
            $to = Join-Path $Keep ($file.Path.TrimStart("/").Replace("/", "\"))
            New-Item -ItemType Directory -Force -Path (Split-Path -Parent $to) | Out-Null
            [System.IO.File]::WriteAllBytes((Join-Path $liyab $to), $bytes)
            $state = "kept"
            if ($bytes.Length -ne $file.Bytes) {
                $state = "NOT WHOLE: $($bytes.Length) of $($file.Bytes)"
            }
            "{0,8}  {1}  {2}" -f $file.Bytes, $file.Path, $state
        }
    }
    # Back to its ordinary prompt. Nothing was written to the board.
    $port.Write([byte[]](2), 0, 1)
    Start-Sleep -Milliseconds 200
}
finally {
    $port.Close()
}
"Closed $name."
