# Runs inside Windows Sandbox, a clean Windows with nothing of Rust, Visual Studio or Liyab:
# it trusts the test certificate, installs Liyab's package as a student would get it, and for
# each board opens Liyab, presses Get ready, waits, presses Verify, and takes pictures. What it
# sees goes to the shared folder liyab-out on the Desktop, which is a folder of the host.
# Started by packaging\sandbox-test.ps1; never run on a real computer.
param([string]$Boards = "rp2040-zero,esp32-c3-supermini", [int]$MinutesPerBoard = 45)
$rustupUrl = "https://static.rust-lang.org/rustup/archive/1.29.4/x86_64-pc-windows-msvc/rustup-init.exe"
$ErrorActionPreference = "Continue"
$desk = "C:\Users\WDAGUtilityAccount\Desktop"
$in = Join-Path $desk "liyab-in"
$out = Join-Path $desk "liyab-out"
$log = Join-Path $out "inside.log"
function Say([string]$Line) {
    $stamped = "{0} {1}" -f (Get-Date -Format "HH:mm:ss"), $Line
    Add-Content -Path $log -Value $stamped
}
function Folder-Size([string]$Path) {
    if (-not (Test-Path $Path)) { return "absent" }
    $bytes = (Get-ChildItem $Path -Recurse -File -Force -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    return "{0:N0} MB" -f ($bytes / 1MB)
}

Say "Windows $([Environment]::OSVersion.Version), user $env:USERNAME, $([Environment]::ProcessorCount) processors"
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Say "administrator: $admin"
Say ("before: cargo {0}, rustc {1}, link.exe {2}, VCRUNTIME140 {3}, Visual Studio {4}" -f `
    [bool](Get-Command cargo -ErrorAction SilentlyContinue), [bool](Get-Command rustc -ErrorAction SilentlyContinue),
    [bool](Get-Command link.exe -ErrorAction SilentlyContinue), (Test-Path "$env:windir\System32\vcruntime140.dll"),
    (Test-Path "${env:ProgramFiles(x86)}\Microsoft Visual Studio"))
$gpu = (Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join "; "
Say "graphics: $gpu"
# Can this computer reach rust-lang.org, as Get ready will ask it to?
function Probe {
    $answer = & "$env:windir\System32\curl.exe" -sS -o NUL -w "HTTP %{http_code} in %{time_total} s" $rustupUrl 2>&1
    Say "curl.exe to static.rust-lang.org: $answer"
}
Probe

Import-Certificate -FilePath (Join-Path $in "LiyabTestSigning.cer") -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
$package = Get-ChildItem $in -Filter "Liyab_*.msix" | Select-Object -First 1
$started = Get-Date
try {
    Add-AppxPackage -Path $package.FullName -ErrorAction Stop
    Say ("installed {0} in {1:N0} s" -f $package.Name, ((Get-Date) - $started).TotalSeconds)
} catch {
    Say "install failed: $($_.Exception.Message)"
    Set-Content (Join-Path $out "DONE") "install failed"
    exit 1
}
$installed = Get-AppxPackage | Where-Object { $_.Name -like "*Liyab*" } | Select-Object -First 1
Say "package: $($installed.PackageFullName)"
Say "installed in: $($installed.InstallLocation)"
$alias = Join-Path $env:LOCALAPPDATA "Microsoft\WindowsApps\liyab.exe"
Say "the alias liyab.exe is there: $(Test-Path $alias)"
# A packaged Liyab keeps its home in the package's LocalCache (crates/liyab-core/src/paths.rs).
$kept = Join-Path $env:LOCALAPPDATA ("Packages\{0}\LocalCache\Liyab" -f $installed.PackageFamilyName)

foreach ($board in ($Boards -split ",")) {
    $board = $board.Trim()
    $prefix = Join-Path $out $board
    $commands = "board $board; rail tools; wait 3; shot $prefix-1-offer.png; get-ready; wait 10; shot $prefix-2-working.png; wait-ready; wait 1; shot $prefix-3-done.png; verify; wait-build; wait 1; shot $prefix-4-verified.png; quit"
    Say "$board : starting Liyab"
    $started = Get-Date
    $liyab = Start-Process -FilePath $alias -ArgumentList @("--size", "1366x768", "--do", "`"$commands`"") -PassThru
    # Taken now, or PowerShell has no exit code to give at the end.
    $null = $liyab.Handle
    if (-not $liyab.WaitForExit($MinutesPerBoard * 60 * 1000)) {
        Say "$board : still running after $MinutesPerBoard minutes; stopped"
        Stop-Process -Id $liyab.Id -Force -ErrorAction SilentlyContinue
    }
    Say ("{0} : Liyab ended with {1} after {2:N0} s" -f $board, $liyab.ExitCode, ((Get-Date) - $started).TotalSeconds)
    Say "$board : Liyab's home inside the package: $(Folder-Size $kept)"
    if (-not (Test-Path (Join-Path $kept "rustup"))) { Probe }
    foreach ($part in "rustup", "cargo", "target", "build", "downloads") {
        Say ("    {0}: {1}" -f $part, (Folder-Size (Join-Path $kept $part)))
    }
}
Say ("after: Liyab's home, seen without the package, at {0}: {1}" -f (Join-Path $env:LOCALAPPDATA "Liyab"), (Folder-Size (Join-Path $env:LOCALAPPDATA "Liyab")))
# The same Get ready from a terminal, outside the package, for the first board: every line it
# says goes to a log. When the window's Get ready stopped, this tells whether the package is why.
$check = Join-Path $in "liyab-check.exe"
if (Test-Path $check) {
    $first = ($Boards -split ",")[0].Trim()
    $env:LIYAB_HOME = "C:\liyab-check-home"
    $started = Get-Date
    & $check setup --board $first --yes *> (Join-Path $out "liyab-check-setup.log")
    Say ("liyab-check setup --board {0} --yes, outside the package: exit {1} after {2:N0} s" -f $first, $LASTEXITCODE, ((Get-Date) - $started).TotalSeconds)
    Remove-Item Env:LIYAB_HOME
}
Get-ChildItem $kept -Directory -ErrorAction SilentlyContinue | ForEach-Object { Say "    kept: $($_.Name)" }
Say "DONE"
Set-Content (Join-Path $out "DONE") "done"
