# Puts a file in the Recycle Bin of Windows as deleting a sketch from the Sketches list
# does, looks into the bin for it, and takes it back out: to see that Liyab asks Windows
# rightly, and that what a student deletes can be had back.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\recycle-bin.ps1
#
# It writes a file of its own into scratch\recycle-bin, starts `liyab --recycle` on it,
# and holds what Liyab says against what is true afterwards: the file is gone from its
# folder, and the bin holds a file of that name that came from that folder, with what
# was written in it. Then it takes that one file back out of the bin, and deletes it for
# good. A file that is not there is tried as well: Liyab has to say so, and the bin is
# left as it was.
#
# Nothing else in the bin is touched or read beyond its name and where it came from. No
# window is shown: Windows is told not to ask, since Liyab has asked already.
#
# The program is the one cargo built: in target\release, or, when CARGO_TARGET_DIR names
# another folder to build in, in the release folder of that one. It ends with the number
# of things that were not as they should be.
param([string]$Program = "")
$liyab = Split-Path -Parent $PSScriptRoot
Set-Location $liyab
if (-not $Program) {
    $built = "target\release"
    if ($env:CARGO_TARGET_DIR) { $built = Join-Path $env:CARGO_TARGET_DIR "release" }
    $Program = Join-Path $built "liyab.exe"
}
$work = Join-Path $liyab "scratch\recycle-bin"
New-Item -ItemType Directory -Force -Path $work | Out-Null
$wrong = 0
function Say([bool]$good, [string]$what) {
    if ($good) { "  ok    $what" } else { "  WRONG $what"; $script:wrong++ }
}
# What the bin holds that came from the folder this tool works in, by its name.
function In-The-Bin([string]$name) {
    $bin = (New-Object -ComObject Shell.Application).NameSpace(10)
    foreach ($item in @($bin.Items())) {
        $from = $bin.GetDetailsOf($item, 1)
        if ($item.Name -eq $name -or $item.Name -eq [IO.Path]::GetFileNameWithoutExtension($name)) {
            if ($from -eq $work) { return $item }
        }
    }
    return $null
}

$name = "deleted-by-liyab-$([Guid]::NewGuid().ToString('N').Substring(0, 8)).rs"
$file = Join-Path $work $name
$answer = Join-Path $work "answer.txt"
$words = "// A sketch that is deleted, to be taken back. $name"
Set-Content -Path $file -Value $words -Encoding UTF8
"A file is put in the Recycle Bin: $name"
Remove-Item $answer -ErrorAction SilentlyContinue
$run = Start-Process -FilePath $Program -ArgumentList "--recycle", "`"$file`"", "`"$answer`"" -PassThru -Wait -WindowStyle Hidden
Say ($run.ExitCode -eq 0) "liyab --recycle ended with $($run.ExitCode)"
$said = if (Test-Path $answer) { (Get-Content $answer -Raw).Trim() } else { "(nothing)" }
Say ($said -eq "in the Recycle Bin") "it says: $said"
Say (-not (Test-Path $file)) "the file is gone from its folder"
$item = In-The-Bin $name
Say ($null -ne $item) "the bin holds a file of that name, from that folder"
if ($null -ne $item) {
    # Taken back out: the file in the bin is moved to where it came from.
    $kept = $item.Path
    $back = Get-Content $kept -Raw -ErrorAction SilentlyContinue
    Say (($back -replace "\s+$", "") -eq $words) "what is in the bin is what was written"
    Move-Item -LiteralPath $kept -Destination $file -Force
    Say (Test-Path $file) "it was taken back out, to where it came from"
    # The note Windows keeps beside a file in the bin goes with it.
    $note = Join-Path (Split-Path $kept) ((Split-Path $kept -Leaf) -replace '^\$R', '$I')
    if (Test-Path -LiteralPath $note) { Remove-Item -LiteralPath $note -Force -ErrorAction SilentlyContinue }
    Say ($null -eq (In-The-Bin $name)) "the bin no longer holds it"
}
Remove-Item $file -Force -ErrorAction SilentlyContinue

"A file that is not there:"
$gone = Join-Path $work "never-was.rs"
Remove-Item $answer -ErrorAction SilentlyContinue
$run = Start-Process -FilePath $Program -ArgumentList "--recycle", "`"$gone`"", "`"$answer`"" -PassThru -Wait -WindowStyle Hidden
Say ($run.ExitCode -eq 1) "liyab --recycle ended with $($run.ExitCode)"
$said = if (Test-Path $answer) { (Get-Content $answer -Raw).Trim() } else { "(nothing)" }
Say ($said -like "*never-was.rs is not there any more.") "it says: $(Split-Path $said -Leaf)"
Remove-Item $answer -ErrorAction SilentlyContinue
if ($wrong -eq 0) { "The Recycle Bin is asked rightly, and what is deleted can be had back." } else { "$wrong things were not as they should be." }
exit $wrong
