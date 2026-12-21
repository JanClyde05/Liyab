# The Windows App Certification Kit on Liyab's package, in Windows Sandbox: a clean Windows where the
# script is an administrator, so nobody has to answer a question of Windows on the real computer.
#
# The kit is part of the Windows SDK. Its four installers are in the computer's package cache, where the
# SDK's own setup left them; this copies them, the test-signed package (packaging\make-msix.ps1 -TestSign),
# its certificate and packaging\sandbox-wack-inside.ps1 into a folder the sandbox sees, and opens the
# sandbox. Six of the kit's tests read the metadata of Windows itself, which the SDK brings (UnionMetadata):
# with the kit alone they fail with "The platform metadata directory does not exist", whatever the package
# is (first run, 21 December 2026). So four small installers of the SDK go in as well, and the metadata
# folder of this computer beside them, in case they do not bring it.
# Inside, the kit is installed and run on the package as Microsoft's page says:
#     appcert.exe reset
#     appcert.exe test -appxpackagepath PACKAGE -reportoutputpath REPORT
# (https://learn.microsoft.com/windows/uwp/debug-test-perf/windows-app-certification-kit, read on
# 21 December 2026). The report and a log come back into scratch\sandbox\wack-out. Close the sandbox
# window when the log says DONE. Only one sandbox can be open at a time, and the computer should be
# quiet while it starts (see packaging\sandbox-test.ps1).
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File packaging\sandbox-wack.ps1 [-MemoryMB 8192]
param(
    [int]$MemoryMB = 0,
    [string]$Work = (Join-Path $PSScriptRoot "..\scratch\sandbox"),
    [string]$Cache = "C:\ProgramData\Package Cache"
)
$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$Work = [System.IO.Path]::GetFullPath($Work)
$msix = Join-Path $root "scratch\msix"
$inDir = Join-Path $Work "wack-in"
$outDir = Join-Path $Work "wack-out"
if (Get-Process -Name "WindowsSandbox", "WindowsSandboxClient" -ErrorAction SilentlyContinue) {
    throw "Windows Sandbox is open already: close it first, only one can run."
}
$package = Get-ChildItem $msix -Filter "Liyab_*.msix" | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $package) { throw "No package in ${msix}. Run packaging\make-msix.ps1 -TestSign first." }
$certificate = Join-Path $msix "LiyabTestSigning.cer"
if (-not (Test-Path $certificate)) { throw "No test certificate: run packaging\make-msix.ps1 -TestSign." }
$installers = @(Get-ChildItem $Cache -Recurse -Filter "Windows App Certification Kit*.msi" -ErrorAction SilentlyContinue)
if (-not $installers) { throw "The installers of the Windows App Certification Kit are not in ${Cache}. Is the Windows SDK installed?" }
# The part of the SDK that the kit's metadata tests read. The SDK itself first: it says where the kits are.
foreach ($name in "Windows SDK-x86_en-us.msi", "Windows SDK for Windows Store Apps Metadata-x86_en-us.msi",
                  "Windows SDK for Windows Store Apps Contracts-x86_en-us.msi", "Windows SDK Facade Windows WinMD Versioned-x86_en-us.msi") {
    $found = Get-ChildItem $Cache -Recurse -Filter $name -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($found) { $installers += $found } else { "Not in the package cache: $name" }
}

New-Item -ItemType Directory -Force -Path $Work | Out-Null
if (Test-Path $inDir) { Remove-Item $inDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $inDir | Out-Null
if (Test-Path $outDir) {
    $earlier = Join-Path $Work ("wack-out-" + (Get-Item $outDir).LastWriteTime.ToString("yyyyMMdd-HHmmss"))
    Move-Item $outDir $earlier
    "Earlier results kept in $earlier"
}
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
Copy-Item $package.FullName, $certificate, (Join-Path $PSScriptRoot "sandbox-wack-inside.ps1") $inDir
# Each installer with the cabinet files beside it, in a folder of its own.
$number = 0
foreach ($installer in $installers) {
    $number += 1
    $folder = Join-Path $inDir ("kit-" + $number)
    New-Item -ItemType Directory -Force -Path $folder | Out-Null
    Copy-Item (Join-Path $installer.DirectoryName "*") $folder
    "Installer {0}: {1}" -f $number, $installer.Name
}
# The metadata of Windows as the SDK on this computer has it, for the sandbox to fall back on.
$metadata = "C:\Program Files (x86)\Windows Kits\10\UnionMetadata"
if (Test-Path $metadata) {
    Copy-Item $metadata (Join-Path $inDir "UnionMetadata") -Recurse
    "Platform metadata of this computer: {0:N1} MB" -f ((Get-ChildItem (Join-Path $inDir "UnionMetadata") -Recurse -File | Measure-Object Length -Sum).Sum / 1MB)
}

$inside = "C:\Users\WDAGUtilityAccount\Desktop\wack-in\sandbox-wack-inside.ps1"
$memory = if ($MemoryMB -gt 0) { "`n  <MemoryInMB>$MemoryMB</MemoryInMB>" } else { "" }
$configuration = @"
<Configuration>
  <VGpu>Disable</VGpu>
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
    <Command>cmd.exe /c start "Liyab certification kit" powershell.exe -NoProfile -ExecutionPolicy Bypass -File $inside</Command>
  </LogonCommand>
</Configuration>
"@
$wsb = Join-Path $Work "liyab-wack.wsb"
[System.IO.File]::WriteAllText($wsb, $configuration, (New-Object System.Text.UTF8Encoding($false)))
Start-Process -FilePath (Join-Path $env:windir "System32\WindowsSandbox.exe") -ArgumentList "`"$wsb`""
"Windows Sandbox is starting with $($package.Name) and the certification kit"
"Log: $(Join-Path $outDir 'inside.log')"
