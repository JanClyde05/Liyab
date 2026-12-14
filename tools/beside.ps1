# Starts a command file beside the chat, at a low priority, with everything it says in a log.
# The last line of the log says how it ended: "ended with 0" is well.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\beside.ps1 -Run scratch\build-9\build-1.cmd -Log scratch\build-9\build-1.log
#
# Both names are given from Liyab's folder, which has a space in the path above it: a full
# path in a list of arguments is split at that space.
param([Parameter(Mandatory = $true)][string]$Run, [Parameter(Mandatory = $true)][string]$Log)
$liyab = Split-Path -Parent $PSScriptRoot
if (-not $env:LIYAB_HOME) {
    $env:LIYAB_HOME = Join-Path $liyab "scratch\home"
}
$line = "start `"`" /belownormal /b /wait cmd /c $Run > $Log 2>&1 & echo ended with !errorlevel! >> $Log"
Start-Process -FilePath "cmd.exe" -ArgumentList "/v:on", "/c", $line -WorkingDirectory $liyab -WindowStyle Hidden
"started $Run, log in $Log"