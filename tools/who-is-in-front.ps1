# Writes down which program has the window in front, four times a second, for so many
# seconds: only when it changes. It is run beside a run of the scripts, to see that the
# window a script works off the screen is never the one that has the keyboard.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\who-is-in-front.ps1 -Seconds 1500
#
# It ends with how many times it looked, and how many of those found a window of Liyab's
# in front. It opens nothing and changes nothing.
param([int]$Seconds = 60)
Add-Type -Namespace Liyab -Name Front -MemberDefinition @'
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
'@
$began = Get-Date
$last = ''
$looked = 0
$ours = 0
while (((Get-Date) - $began).TotalSeconds -lt $Seconds) {
    $window = [Liyab.Front]::GetForegroundWindow()
    $id = 0
    $null = [Liyab.Front]::GetWindowThreadProcessId($window, [ref]$id)
    $name = if ($id -ne 0) { (Get-Process -Id $id -ErrorAction SilentlyContinue).ProcessName } else { 'nothing' }
    if (-not $name) { $name = 'gone' }
    $looked += 1
    if ($name -like 'liyab*') { $ours += 1 }
    if ($name -ne $last) {
        "{0}  {1}" -f (Get-Date -Format 'HH:mm:ss'), $name
        $last = $name
    }
    Start-Sleep -Milliseconds 250
}
"looked $looked times, and a window of Liyab's was in front in $ours of them"
