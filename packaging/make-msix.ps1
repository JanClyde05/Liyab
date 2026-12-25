# Makes Liyab's Microsoft Store package (MSIX) from the release build, with the Windows SDK's
# own tools (MakePri, MakeAppx, SignTool).
#
# What goes in: liyab.exe (with Lia's voice built in), tools\espflash.exe (built by
# packaging\bundled-tools.ps1) with its two licences, Liyab's licence, the notices of everything
# built into liyab.exe (packaging\notices.py), the logos drawn by `liyab --logos`, the manifest
# (packaging\AppxManifest.xml) and the resource index.
#
# The Store signs the package it publishes. -TestSign signs a copy here with a test certificate
# made for this (in the current user's certificate store, no administrator needed), so that it
# can be installed on a test computer that trusts that certificate, as Windows Sandbox does in
# packaging\sandbox-test.ps1.
#
# The version of the package is not the version of Liyab. The Store does not take a package whose
# first number is 0 ("except for the first section, which cannot be 0", Microsoft Learn, App package
# requirements for MSIX app, read on 21 December 2026), and keeps the fourth number for itself. So
# the package of Liyab A.B.C is A+1.B.C.0: Liyab 0.1.0 is package 1.1.0.0, and a later 0.2.0 is
# 1.2.0.0, which the Store takes as an update.
#
# Which program goes in. The package is made from the very file a full verification worked, not from a
# fresh build. Until 21 December 2026 every cargo build linked liyab.exe again with another hash; since
# the deep check of that day two builds of one source give the same file, and the rule stands:
#   -Run ID        the file the window stage of that full verification worked,
#                  scratch\verification\ID\windows\liyab.exe. Refused unless the run is a full one that
#                  passed and the file still has the hash the run wrote down. For the Store, use this.
#   -Program PATH  any other file, for a trial.
#   neither        target\release\liyab.exe.
#
# Usage: powershell -NoProfile -ExecutionPolicy Bypass -File packaging\make-msix.ps1 [-TestSign]
#        [-Run ID | -Program PATH] [-IdentityName NAME -Publisher "CN=..." -PublisherDisplayName NAME]
#        (the three names are on the Product identity page of Partner Center, for the Store)
param(
    [string]$Version = "1.1.0.0",
    [string]$IdentityName = "JanClydeTTalosig.LiyabIDE.Test",
    [string]$Publisher = "CN=Liyab Test Signing",
    [string]$PublisherDisplayName = "Jan Clyde T. Talosig",
    [string]$Out = (Join-Path $PSScriptRoot "..\scratch\msix"),
    [string]$Sdk = "C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64",
    [string]$Program = "",
    [string]$Run = "",
    [switch]$TestSign
)
$ErrorActionPreference = "Stop"
$root = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$Out = [System.IO.Path]::GetFullPath($Out)
$layout = Join-Path $Out "layout"
# PowerShell names ignore case, so the parameter is not called Exe: $Exe and $exe would be one variable.
$exe = if ($Program) { [System.IO.Path]::GetFullPath($Program) } else { Join-Path $root "target\release\liyab.exe" }
if ($Run -and $Program) { throw "Give -Run or -Program, not both." }
if ($Run) {
    $runFolder = Join-Path $root "scratch\verification\$Run"
    $reportFile = Join-Path $runFolder "report.json"
    $matrixFile = Join-Path $runFolder "windows\matrix.json"
    foreach ($needed in $reportFile, $matrixFile) {
        if (-not (Test-Path $needed)) { throw "Run ${Run}: $needed is not there." }
    }
    $report = Get-Content $reportFile -Raw -Encoding UTF8 | ConvertFrom-Json
    if ($report.profile -ne "full" -or $report.status -ne "Passed") {
        throw "Run $Run is not a full verification that passed: profile $($report.profile), status $($report.status)."
    }
    $matrix = Get-Content $matrixFile -Raw -Encoding UTF8 | ConvertFrom-Json
    $exe = Join-Path $runFolder "windows\liyab.exe"
    if (-not (Test-Path $exe)) { throw "Run ${Run}: the program its window stage worked is not kept: $exe" }
    $worked = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
    if (-not $matrix.complete -or $worked -ne $matrix.app_sha) {
        throw "Run ${Run}: $exe is not the program its window stage worked ($worked, the run says $($matrix.app_sha))."
    }
    "From full verification $Run, which passed: the program its window stage worked, source mark $($report.source)"
}
if ($Version -match '^0\.') { throw "The Store does not take a package version that begins with 0: $Version" }
if ($Version -notmatch '^\d+\.\d+\.\d+\.0$') { throw "A package version is four numbers and ends in .0, which the Store keeps: $Version" }
$espflash = Join-Path $root "scratch\bundled\espflash-4.7.0\bin\espflash.exe"
$espflashSha = "f083dbba924e2dbbb8692415929d12f8a22bfd462814df860c898ea4689fa8cb"
$espflashSource = Join-Path $env:USERPROFILE ".cargo\registry\src\index.crates.io-1949cf8c6b5b557f\espflash-4.7.0"
foreach ($tool in "makeappx.exe", "makepri.exe", "signtool.exe") {
    if (-not (Test-Path (Join-Path $Sdk $tool))) { throw "The Windows SDK tool $tool is not in $Sdk" }
}

# What goes in, checked first.
if (-not (Test-Path $exe)) { throw "No release build: $exe. Build it with cargo build --release." }
$said = (& $exe --version | Out-String).Trim()
"liyab.exe: {0:N1} MB, says: {1}" -f ((Get-Item $exe).Length / 1MB), $said
"liyab.exe: {0}, SHA-256 {1}" -f $exe, (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
if ($said -match "recordings are not in this program") { throw "This liyab.exe was built without Lia's voice (assets\lia.bank)." }
if ($said -match "encoder is not in this program") { throw "This liyab.exe was built without Lia's encoder (assets\lia-sense.bin, made by tools\make_sense.py): she would answer without the gate of meaning." }
if ($said -match "judge is not in this program") { throw "This liyab.exe was built without Lia's judge (assets\lia-check.bin, made by tools\make_sense.py): she would say a note without reading it with the question." }
if (-not (Test-Path $espflash)) { throw "No $espflash. Make it with packaging\bundled-tools.ps1." }
$sha = (Get-FileHash $espflash -Algorithm SHA256).Hash.ToLowerInvariant()
if ($sha -ne $espflashSha) { throw "espflash.exe is not the one that was checked: $sha" }
foreach ($licence in "LICENSE-MIT", "LICENSE-APACHE") {
    if (-not (Test-Path (Join-Path $espflashSource $licence))) { throw "espflash's $licence is not in $espflashSource" }
}

# The layout: the files as they will be on the student's computer.
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $layout "tools"), (Join-Path $layout "Assets") | Out-Null
Copy-Item $exe (Join-Path $layout "liyab.exe")
Copy-Item $espflash (Join-Path $layout "tools\espflash.exe")
Copy-Item (Join-Path $espflashSource "LICENSE-MIT") (Join-Path $layout "tools\espflash-LICENSE-MIT.txt")
Copy-Item (Join-Path $espflashSource "LICENSE-APACHE") (Join-Path $layout "tools\espflash-LICENSE-APACHE.txt")
Copy-Item (Join-Path $root "LICENSE") (Join-Path $layout "LICENSE.txt")
# The licences of everything built into liyab.exe, from Cargo's own list (packaging\notices.py).
$python = @("C:\Python314\python.exe", "python") | Where-Object { Get-Command $_ -ErrorAction SilentlyContinue } | Select-Object -First 1
if (-not $python) { throw "Python is needed to write THIRD-PARTY-NOTICES.txt (packaging\notices.py)." }
$notices = Join-Path $Out "THIRD-PARTY-NOTICES.txt"
& $python -B (Join-Path $PSScriptRoot "notices.py") $notices
if ($LASTEXITCODE -ne 0) { throw "packaging\notices.py failed" }
# What is built into liyab.exe besides the crates has to be named there too: the encoder was in the
# program from Round 16 on and in no notice until 21 December 2026.
foreach ($named in "all-MiniLM-L6-v2", "Kokoro", "PlusJakartaSans", "JetBrainsMono") {
    if (-not (Select-String -Path $notices -SimpleMatch $named -Quiet)) { throw "THIRD-PARTY-NOTICES.txt does not name $named" }
}
Copy-Item $notices (Join-Path $layout "THIRD-PARTY-NOTICES.txt")
# liyab.exe is a windowed program: PowerShell does not wait for it unless told to.
$drawing = Start-Process -FilePath $exe -ArgumentList @("--logos", "`"$(Join-Path $layout 'Assets')`"") -Wait -PassThru
if ($drawing.ExitCode -ne 0) { throw "liyab --logos failed" }
"Logos: {0}" -f (Get-ChildItem (Join-Path $layout "Assets")).Count
$manifest = Get-Content (Join-Path $PSScriptRoot "AppxManifest.xml") -Raw
$manifest = $manifest.Replace("{IdentityName}", $IdentityName).Replace("{Publisher}", $Publisher)
$manifest = $manifest.Replace("{Version}", $Version).Replace("{PublisherDisplayName}", $PublisherDisplayName)
[System.IO.File]::WriteAllText((Join-Path $layout "AppxManifest.xml"), $manifest, (New-Object System.Text.UTF8Encoding($false)))

# The resource index, so that Windows picks the logo of the right scale and size.
$priConfig = Join-Path $Out "priconfig.xml"
& (Join-Path $Sdk "makepri.exe") createconfig /cf $priConfig /dq en-US /pv 10.0.0 /o | Out-Null
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed" }
# One package, not a bundle: every scale stays in the one resources.pri. Split into resource
# packs, the logos of other scales would only be found in packages that are never installed.
$config = Get-Content $priConfig -Raw
$config = [regex]::Replace($config, "(?s)\s*<packaging>.*?</packaging>", "")
[System.IO.File]::WriteAllText($priConfig, $config, (New-Object System.Text.UTF8Encoding($false)))
& (Join-Path $Sdk "makepri.exe") new /pr $layout /cf $priConfig /mn (Join-Path $layout "AppxManifest.xml") /of (Join-Path $layout "resources.pri") /o
if ($LASTEXITCODE -ne 0) { throw "makepri new failed" }

$package = Join-Path $Out ("Liyab_{0}_x64.msix" -f $Version)
& (Join-Path $Sdk "makeappx.exe") pack /d $layout /p $package /o /h SHA256
if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed" }

if ($TestSign) {
    $certificate = Get-ChildItem Cert:\CurrentUser\My | Where-Object { $_.Subject -eq $Publisher -and $_.NotAfter -gt (Get-Date) } | Select-Object -First 1
    if (-not $certificate) {
        $certificate = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature `
            -FriendlyName "Liyab test signing (not for the Store)" -CertStoreLocation "Cert:\CurrentUser\My" `
            -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}") -NotAfter (Get-Date).AddYears(1)
    }
    Export-Certificate -Cert $certificate -FilePath (Join-Path $Out "LiyabTestSigning.cer") | Out-Null
    & (Join-Path $Sdk "signtool.exe") sign /fd SHA256 /sha1 $certificate.Thumbprint /s My $package
    if ($LASTEXITCODE -ne 0) { throw "signtool sign failed" }
}

$item = Get-Item $package
"Package: {0} ({1:N1} MB), SHA-256 {2}" -f $item.FullName, ($item.Length / 1MB), (Get-FileHash $package -Algorithm SHA256).Hash.ToLowerInvariant()
