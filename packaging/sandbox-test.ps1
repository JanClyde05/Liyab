# The clean-PC test of Liyab's package, in Windows Sandbox: a fresh Windows with no Rust, no
# Visual Studio and no Liyab, thrown away when it is closed. Windows Sandbox has to be turned on
# once (Windows features, then a restart), and only one can be open at a time.
#
# This copies the package made by packaging\make-msix.ps1 -TestSign, its test certificate and
# packaging\sandbox-inside.ps1 into a folder the sandbox sees, and opens the sandbox. Inside, the
# package is installed and each board goes through Get ready and Verify; the log and pictures come
# back into scratch\sandbox\liyab-out. Close the sandbox window when it says DONE.
#
# Keep the computer quiet while the sandbox starts: on 19 December it refused its logon command
# with "0x800705b4, the timeout period expired" while a folder survey kept the disk busy. The
# command only starts the script (cmd /c start) and returns at once, which also helps.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File packaging\sandbox-test.ps1
#        [-Boards "rp2040-zero,esp32-c3-supermini"] [-MemoryMB 8192] [-Gpu]
param(
    [string]$Boards = "rp2040-zero,esp32-c3-supermini",
    [int]$MemoryMB = 0,
    [switch]$Gpu,
    [string]$Work = (Join-Path $PSScriptRoot "..\scratch\sandbox")
)
$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$Work = [System.IO.Path]::GetFullPath($Work)
$msix = Join-Path $root "scratch\msix"
$inDir = Join-Path $Work "liyab-in"
$outDir = Join-Path $Work "liyab-out"
if (Get-Process -Name "WindowsSandbox", "WindowsSandboxClient" -ErrorAction SilentlyContinue) {
    throw "Windows Sandbox is open already: close it first, only one can run."
}
$package = Get-ChildItem $msix -Filter "Liyab_*.msix" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $package) { throw "No package in ${msix}. Run packaging\make-msix.ps1 -TestSign first." }
$certificate = Join-Path $msix "LiyabTestSigning.cer"
if (-not (Test-Path $certificate)) { throw "No test certificate: run packaging\make-msix.ps1 -TestSign." }

New-Item -ItemType Directory -Force -Path $Work | Out-Null
if (Test-Path $inDir) { Remove-Item $inDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $inDir | Out-Null
if (Test-Path $outDir) {
    $earlier = Join-Path $Work ("liyab-out-" + (Get-Item $outDir).LastWriteTime.ToString("yyyyMMdd-HHmmss"))
    Move-Item $outDir $earlier
    "Earlier results kept in $earlier"
}
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
Copy-Item $package.FullName, $certificate, (Join-Path $PSScriptRoot "sandbox-inside.ps1") $inDir
# Get ready from a terminal as well, outside the package, to compare with the window's.
$checkExe = Join-Path $root "target\release\liyab-check.exe"
if (Test-Path $checkExe) { Copy-Item $checkExe $inDir }
# If the sandbox cannot start the test by itself, a person double-clicks this inside it.
Copy-Item (Join-Path $PSScriptRoot "sandbox-START-HERE.cmd") (Join-Path $inDir "START-HERE.cmd")

$inside = "C:\Users\WDAGUtilityAccount\Desktop\liyab-in\sandbox-inside.ps1"
# Without -Gpu the sandbox draws with Windows' own software renderer, as a computer without a
# graphics driver does. It also starts faster.
$vgpu = if ($Gpu) { "Enable" } else { "Disable" }
$memory = if ($MemoryMB -gt 0) { "`n  <MemoryInMB>$MemoryMB</MemoryInMB>" } else { "" }
$configuration = @"
<Configuration>
  <VGpu>$vgpu</VGpu>
  <Networking>Enable</Networking>$memory
  <MappedFolders>
    <MappedFolder>
      <HostFolder>$inDir</HostFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
    <MappedFolder>
      <HostFolder>$outDir</HostFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>cmd.exe /c start "Liyab clean-PC test" powershell.exe -NoProfile -ExecutionPolicy Bypass -File $inside -Boards $Boards</Command>
  </LogonCommand>
</Configuration>
"@
$wsb = Join-Path $Work "liyab-clean-pc.wsb"
[System.IO.File]::WriteAllText($wsb, $configuration, (New-Object System.Text.UTF8Encoding($false)))
Start-Process -FilePath (Join-Path $env:windir "System32\WindowsSandbox.exe") -ArgumentList "`"$wsb`""
"Windows Sandbox is starting with $($package.Name) for: $Boards"
"Log: $(Join-Path $outDir 'inside.log')"
