# Runs inside Windows Sandbox, started by packaging\sandbox-wack.ps1; never run on a real computer.
# It installs the Windows App Certification Kit from its own installers, trusts Liyab's test
# certificate, and has the kit test Liyab's package. The kit installs the package, looks at its
# manifest, its pictures and its programs, and takes it off again. What it says goes to the shared
# folder wack-out on the Desktop, which is a folder of the host.
param([int]$MinutesForTheKit = 40)
$ErrorActionPreference = "Continue"
$desk = "C:\Users\WDAGUtilityAccount\Desktop"
$in = Join-Path $desk "wack-in"
$out = Join-Path $desk "wack-out"
$log = Join-Path $out "inside.log"
function Say([string]$Line) {
    Add-Content -Path $log -Value ("{0} {1}" -f (Get-Date -Format "HH:mm:ss"), $Line)
}
Say "Windows $([Environment]::OSVersion.Version), user $env:USERNAME, $([Environment]::ProcessorCount) processors"
$admin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
Say "administrator: $admin"

# The kit's installers read their cabinet files from beside them, so each is copied to the disk of the
# sandbox first: the shared folder is read-only, and Windows Installer wants to open its files itself.
$work = "C:\wack"
New-Item -ItemType Directory -Force -Path $work | Out-Null
foreach ($folder in (Get-ChildItem $in -Directory -Filter "kit-*" | Sort-Object Name)) {
    $local = Join-Path $work $folder.Name
    Copy-Item $folder.FullName $local -Recurse
    $installer = Get-ChildItem $local -Filter "*.msi" | Select-Object -First 1
    $installLog = Join-Path $out ($folder.Name + "-install.log")
    $started = Get-Date
    $setup = Start-Process -FilePath "msiexec.exe" -ArgumentList @("/i", "`"$($installer.FullName)`"", "/qn", "/norestart", "/l*", "`"$installLog`"") -Wait -PassThru
    Say ("installed {0}: exit {1} after {2:N0} s" -f $installer.Name, $setup.ExitCode, ((Get-Date) - $started).TotalSeconds)
}
$kit = "C:\Program Files (x86)\Windows Kits\10\App Certification Kit"
$appcert = Join-Path $kit "appcert.exe"
Say "appcert.exe is there: $(Test-Path $appcert)"
# The metadata of Windows that six of the kit's tests read. The SDK's installers should have brought it,
# and said in the registry where the SDK is. What is missing of the two is put there as the SDK has it.
$kits = "C:\Program Files (x86)\Windows Kits\10"
$union = Join-Path $kits "UnionMetadata"
$winmd = Get-ChildItem $union -Recurse -Filter "Windows.winmd" -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 1MB } | Select-Object -First 1
Say "platform metadata after the installers: $(if ($winmd) { $winmd.FullName } else { 'none' })"
if (-not $winmd -and (Test-Path (Join-Path $in "UnionMetadata"))) {
    New-Item -ItemType Directory -Force -Path $kits | Out-Null
    Copy-Item (Join-Path $in "UnionMetadata") $kits -Recurse -Force
    $winmd = Get-ChildItem $union -Recurse -Filter "Windows.winmd" -ErrorAction SilentlyContinue | Where-Object { $_.Length -gt 1MB } | Select-Object -First 1
    Say "platform metadata copied from the host's SDK: $(if ($winmd) { $winmd.FullName } else { 'none' })"
}
foreach ($key in "HKLM:\SOFTWARE\WOW6432Node\Microsoft\Microsoft SDKs\Windows\v10.0", "HKLM:\SOFTWARE\Microsoft\Microsoft SDKs\Windows\v10.0") {
    $said = Get-ItemProperty $key -ErrorAction SilentlyContinue
    Say "$key : folder '$($said.InstallationFolder)', version '$($said.ProductVersion)'"
    if (-not $said.InstallationFolder -and $winmd) {
        New-Item -Path $key -Force | Out-Null
        Set-ItemProperty -Path $key -Name "InstallationFolder" -Value ($kits + "\")
        Set-ItemProperty -Path $key -Name "ProductVersion" -Value ($winmd.Directory.Name -replace '\.0$', '')
        Set-ItemProperty -Path $key -Name "ProductName" -Value "Microsoft Windows SDK for Windows $($winmd.Directory.Name -replace '\.0$', '')"
        Say "    written here, as the SDK writes it"
    }
}
if (-not (Test-Path $appcert)) {
    Say "The kit did not install: nothing was tested."
    Say "DONE"
    Set-Content (Join-Path $out "DONE") "the kit did not install"
    exit 1
}
Say "kit version: $((Get-Item $appcert).VersionInfo.FileVersion)"

Import-Certificate -FilePath (Join-Path $in "LiyabTestSigning.cer") -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
$package = Get-ChildItem $in -Filter "Liyab_*.msix" | Select-Object -First 1
$local = Join-Path $work $package.Name
Copy-Item $package.FullName $local
Say ("package: {0}, {1:N1} MB" -f $package.Name, ($package.Length / 1MB))
$report = Join-Path $work "report.xml"
if (Test-Path $report) { Remove-Item $report -Force }

Push-Location $kit
$reset = Start-Process -FilePath $appcert -ArgumentList @("reset") -Wait -PassThru -RedirectStandardOutput (Join-Path $out "appcert-reset.out") -RedirectStandardError (Join-Path $out "appcert-reset.err")
Say "appcert.exe reset: exit $($reset.ExitCode)"
$started = Get-Date
$test = Start-Process -FilePath $appcert -ArgumentList @("test", "-appxpackagepath", "`"$local`"", "-reportoutputpath", "`"$report`"") -PassThru -RedirectStandardOutput (Join-Path $out "appcert-test.out") -RedirectStandardError (Join-Path $out "appcert-test.err")
$null = $test.Handle
if (-not $test.WaitForExit($MinutesForTheKit * 60 * 1000)) {
    Say "appcert.exe test: still running after $MinutesForTheKit minutes; stopped"
    Stop-Process -Id $test.Id -Force -ErrorAction SilentlyContinue
}
Say ("appcert.exe test: exit {0} after {1:N0} s" -f $test.ExitCode, ((Get-Date) - $started).TotalSeconds)
Pop-Location

if (Test-Path $report) {
    Copy-Item $report (Join-Path $out "report.xml")
    Get-ChildItem $work -Filter "report*" | Where-Object { $_.Name -ne "report.xml" } | ForEach-Object { Copy-Item $_.FullName $out }
    try {
        [xml]$read = Get-Content $report -Raw
        Say "OVERALL_RESULT: $($read.REPORT.OVERALL_RESULT)"
        foreach ($entry in $read.SelectNodes("//TEST")) {
            $result = $entry.RESULT
            if ($result -is [System.Xml.XmlElement]) { $result = $result.InnerText }
            Say ("    {0,-8} {1} {2}" -f $result, $entry.NAME, $(if ($entry.OPTIONAL -eq "TRUE") { "(optional)" } else { "" }))
        }
    } catch {
        Say "The report could not be read here: $($_.Exception.Message)"
    }
} else {
    Say "No report was written."
}
$left = Get-AppxPackage | Where-Object { $_.Name -like "*Liyab*" } | Select-Object -First 1
Say "Liyab is still installed after the kit: $([bool]$left)"
Say "DONE"
Set-Content (Join-Path $out "DONE") "done"
