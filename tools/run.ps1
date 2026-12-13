# Runs one command at a lower priority and keeps what it says, for work that takes long.
#
#   powershell -ExecutionPolicy Bypass -File tools\run.ps1 -Log scratch\build.log -Command "tools\build-and-test.cmd"
#
# The command is given as a path from Liyab's folder: a path with a space in it breaks cmd.
# The last line of the log is "exit=<code> seconds=<how long>".
param([string]$Log, [string]$Command)
$liyab = Split-Path -Parent $PSScriptRoot
(Get-Process -Id $PID).PriorityClass = "BelowNormal"
Set-Location $liyab
# Nothing a run does should land in the home of the person's own Liyab.
if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent (Join-Path $liyab $Log)) | Out-Null
$started = Get-Date
cmd /c "$Command > `"$Log`" 2>&1"
$code = $LASTEXITCODE
Add-Content -Path $Log -Value "exit=$code seconds=$([int]((Get-Date) - $started).TotalSeconds)" -Encoding utf8
