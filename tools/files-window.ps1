# Shows the window of Windows that chooses a file, as File, Open and File, Save as show it,
# and answers it without a hand: to see that Liyab asks Windows rightly.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\files-window.ps1
#
# It starts `liyab --choose`, which shows that window alone. It waits for the window, reads
# its name, the kinds of file it offers, where it begins and the name it proposes, types
# the name of a file into it, presses its button, and holds what Liyab says was chosen
# against what was typed. It does so for opening, for saving, for saving over a file that
# is there, and for a window that is closed with nothing chosen.
#
# The program is started with its first window hidden, so the window of Windows is asked
# for and answered without being seen. It has the keyboard all the same, for about a
# second each time: what is typed in that second goes to a window nobody sees. And once
# Windows asks whether a file may be written over, both windows are on the screen, for the
# moment it takes to answer No. So it is run when nobody is typing.
#
# With -InTheWindow it then does what a person does: it starts Liyab itself, aside, with a
# script that presses File, Open and File, Save as, and answers the two windows of
# Windows as they come. Those two are on the screen for a moment each, and take the
# keyboard while they are: run it when nobody is typing.
#
# It works in scratch\files-window and touches nothing else. It ends with the number of
# things that were not as they should be.
param([string]$Program = "target\release\liyab.exe", [int]$Patience = 15, [switch]$InTheWindow)
$liyab = Split-Path -Parent $PSScriptRoot
Set-Location $liyab
Add-Type -Namespace Liyab -Name Windows -MemberDefinition @'
public delegate bool Each(System.IntPtr window, System.IntPtr given);
[DllImport("user32.dll")] public static extern bool EnumWindows(Each each, System.IntPtr given);
[DllImport("user32.dll")] public static extern bool EnumChildWindows(System.IntPtr parent, Each each, System.IntPtr given);
[DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(System.IntPtr window, out uint process);
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(System.IntPtr window, System.Text.StringBuilder text, int most);
[DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageTimeoutW")] public static extern System.IntPtr AskText(System.IntPtr window, uint message, System.IntPtr first, System.Text.StringBuilder second, uint flags, uint within, out System.IntPtr answer);
[DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "SendMessageTimeoutW")] public static extern System.IntPtr TellText(System.IntPtr window, uint message, System.IntPtr first, string second, uint flags, uint within, out System.IntPtr answer);
[DllImport("user32.dll", EntryPoint = "PostMessageW")] public static extern bool Post(System.IntPtr window, uint message, System.IntPtr first, System.IntPtr second);
[DllImport("user32.dll")] public static extern System.IntPtr GetDlgItem(System.IntPtr dialog, int id);
[DllImport("user32.dll")] public static extern int GetDlgCtrlID(System.IntPtr window);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(System.IntPtr window);
public static System.Collections.Generic.List<System.IntPtr> Of(uint process) {
    var found = new System.Collections.Generic.List<System.IntPtr>();
    EnumWindows(delegate(System.IntPtr window, System.IntPtr given) {
        uint whose;
        GetWindowThreadProcessId(window, out whose);
        if (whose == process) { found.Add(window); }
        return true;
    }, System.IntPtr.Zero);
    return found;
}
public static System.Collections.Generic.List<System.IntPtr> Inside(System.IntPtr parent) {
    var found = new System.Collections.Generic.List<System.IntPtr>();
    EnumChildWindows(parent, delegate(System.IntPtr window, System.IntPtr given) { found.Add(window); return true; }, System.IntPtr.Zero);
    return found;
}
public static string Kind(System.IntPtr window) {
    var text = new System.Text.StringBuilder(256);
    GetClassName(window, text, 256);
    return text.ToString();
}
public static string Text(System.IntPtr window) {
    var text = new System.Text.StringBuilder(2048);
    System.IntPtr answer;
    AskText(window, 0x000D, new System.IntPtr(2048), text, 2, 2000, out answer);
    return text.ToString();
}
public static void Type(System.IntPtr box, string text) {
    // As a hand types it: everything in the box is marked, and each letter is sent as a
    // key that was pressed. A text that is merely put into the box is not what the window
    // for saving goes by.
    Post(box, 0x00B1, System.IntPtr.Zero, new System.IntPtr(-1));
    foreach (char letter in text) { Post(box, 0x0102, new System.IntPtr(letter), System.IntPtr.Zero); }
}
public static System.IntPtr Button(System.IntPtr dialog, int id) {
    // A button by its number: 1 is the one that says yes to the window, 2 closes it, 7 is No.
    System.IntPtr near = GetDlgItem(dialog, id);
    if (near != System.IntPtr.Zero) { return near; }
    foreach (System.IntPtr part in Inside(dialog)) {
        if (Kind(part) == "Button" && GetDlgCtrlID(part) == id) { return part; }
    }
    return System.IntPtr.Zero;
}
'@
$BM_CLICK = 0x00F5
$WM_CLOSE = 0x0010
$folder = Join-Path $liyab "scratch\files-window"
if (Test-Path $folder) { Remove-Item $folder -Recurse -Force }
New-Item -ItemType Directory -Force -Path $folder | Out-Null
Set-Content -Path (Join-Path $folder "kept.rs") -Value "// a sketch that is there" -Encoding ASCII
$answer = Join-Path $folder "answer.txt"
$wrong = 0

function Wait-Dialog([uint32]$process, [string]$not = "", [string]$called = "") {
    # The window of Windows is a dialog: its kind is #32770. It is waited for: any that is
    # not called `$not`, or the one that is called `$called`.
    foreach ($try in 1..($Patience * 10)) {
        foreach ($window in [Liyab.Windows]::Of($process)) {
            if ([Liyab.Windows]::Kind($window) -eq '#32770') {
                $name = [Liyab.Windows]::Text($window)
                if ($called) {
                    if ($name -eq $called) { return $window }
                } elseif ($name -and $name -ne $not) {
                    return $window
                }
            }
        }
        Start-Sleep -Milliseconds 100
    }
    $null
}
function Get-NameBox($dialog) {
    # The box the name of the file is typed in is the first box for text in the window.
    # Windows builds the window for saving piece by piece over its first second, so the
    # box is waited for: a press before it is there does nothing.
    foreach ($try in 1..($Patience * 10)) {
        $box = [Liyab.Windows]::Inside($dialog) | Where-Object { [Liyab.Windows]::Kind($_) -eq 'Edit' } | Select-Object -First 1
        if ($box) { return $box }
        Start-Sleep -Milliseconds 100
    }
    $null
}
function Show-Dialog($dialog) {
    "the window: `"$([Liyab.Windows]::Text($dialog))`", to be seen on the screen: $([Liyab.Windows]::IsWindowVisible($dialog))"
    $box = Get-NameBox $dialog
    if (-not $box) {
        "== WRONG: the window has no box for the name of a file"
        $script:wrong += 1
        return
    }
    $inside = [Liyab.Windows]::Inside($dialog)
    # The list of the kinds of file is among the last things Windows puts into the window.
    $kinds = $null
    foreach ($try in 1..15) {
        $kinds = [Liyab.Windows]::Inside($dialog) | Where-Object { [Liyab.Windows]::Kind($_) -eq 'ComboBox' } | ForEach-Object { [Liyab.Windows]::Text($_) } | Where-Object { $_ -like '*(*.*)*' } | Select-Object -First 1
        if ($kinds) { break }
        Start-Sleep -Milliseconds 100
    }
    "the kinds of file: $kinds"
    $begins = $inside | Where-Object { [Liyab.Windows]::Kind($_) -eq 'ToolbarWindow32' } | ForEach-Object { [Liyab.Windows]::Text($_) } | Where-Object { $_ -like '*:\*' } | Select-Object -First 1
    "it begins in: $begins"
    "the name it offers: `"$([Liyab.Windows]::Text($box))`""
    foreach ($id in 1, 2) {
        $button = [Liyab.Windows]::Button($dialog, $id)
        if ($button -ne [IntPtr]::Zero) { "a button: $([Liyab.Windows]::Text($button))" }
    }
}
function Press($dialog, [int]$id) {
    $button = [Liyab.Windows]::Button($dialog, $id)
    if ($button -eq [IntPtr]::Zero) {
        "== WRONG: the window has no button number $id"
        $script:wrong += 1
        return
    }
    $null = [Liyab.Windows]::Post($button, $BM_CLICK, [IntPtr]::Zero, [IntPtr]::Zero)
}
function Type-Name($dialog, [string]$name) {
    $box = Get-NameBox $dialog
    # Windows empties the box once more while it is still building its window, so what was
    # typed too early is gone again. The box is asked what it holds, and the name is typed
    # again until it stays.
    foreach ($time in 1..6) {
        [Liyab.Windows]::Type($box, $name)
        foreach ($try in 1..12) {
            Start-Sleep -Milliseconds 100
            if ([Liyab.Windows]::Text($box) -eq $name) {
                Start-Sleep -Milliseconds 300
                if ([Liyab.Windows]::Text($box) -eq $name) { return }
            }
        }
    }
    "== WRONG: the box holds `"$([Liyab.Windows]::Text($box))`" and not what was typed"
    $script:wrong += 1
}
function Start-Choosing([string[]]$words) {
    if (Test-Path $answer) { Remove-Item $answer -Force }
    # Hidden: the first window the program shows is not put on the screen.
    Start-Process -FilePath (Join-Path $liyab $Program) -ArgumentList $words -WindowStyle Hidden -PassThru
}
function Read-Answer($running, [string]$expected) {
    # A window that is answered is gone at once. One that is not must not be left standing
    # on the screen, so it is given four seconds and no more.
    if (-not $running.WaitForExit(4000)) {
        "== WRONG: Liyab did not end within 4 s of the answer. It is stopped."
        $running.Kill()
        $script:wrong += 1
        return
    }
    $said = if (Test-Path $answer) { (Get-Content $answer -Raw).Trim() } else { "(no answer was written)" }
    "Liyab says: $said, and ends with $($running.ExitCode)"
    if ($said -eq $expected) {
        "== right"
    } else {
        "== WRONG: it should say: $expected"
        $script:wrong += 1
    }
}
function Quoted([string]$word) { '"' + $word + '"' }

"files-window.ps1, at $(Get-Date -Format 'HH:mm:ss'), with $Program"
"== File, Open: a file that is there is chosen"
$running = Start-Choosing @("--choose", "open", (Quoted $folder), (Quoted $answer))
$dialog = Wait-Dialog $running.Id
if (-not $dialog) {
    "== WRONG: no window of Windows came within $Patience s"
    if (-not $running.HasExited) { $running.Kill() }
    $script:wrong += 1
} else {
    Show-Dialog $dialog
    Type-Name $dialog (Join-Path $folder "kept.rs")
    "typed the path of kept.rs and pressed the first button"
    Press $dialog 1
    Read-Answer $running "chosen: $(Join-Path $folder 'kept.rs')"
}

"== File, Open: the window is closed with nothing chosen"
$running = Start-Choosing @("--choose", "open", (Quoted $folder), (Quoted $answer))
$dialog = Wait-Dialog $running.Id
if (-not $dialog) {
    "== WRONG: no window of Windows came within $Patience s"
    if (-not $running.HasExited) { $running.Kill() }
    $script:wrong += 1
} else {
    "pressed its second button"
    Press $dialog 2
    Read-Answer $running "nothing was chosen"
}

"== File, Save as: a new name, typed without .rs"
$running = Start-Choosing @("--choose", "save", (Quoted $folder), "first-light.rs", (Quoted $answer))
$dialog = Wait-Dialog $running.Id
if (-not $dialog) {
    "== WRONG: no window of Windows came within $Patience s"
    if (-not $running.HasExited) { $running.Kill() }
    $script:wrong += 1
} else {
    Show-Dialog $dialog
    Type-Name $dialog (Join-Path $folder "door-bell")
    "typed the path of door-bell, with no .rs, and pressed the first button"
    Press $dialog 1
    Read-Answer $running "chosen: $(Join-Path $folder 'door-bell.rs')"
}

"== File, Save as: the name of a file that is there. Windows has to ask first"
$running = Start-Choosing @("--choose", "save", (Quoted $folder), "kept.rs", (Quoted $answer))
$dialog = Wait-Dialog $running.Id
if (-not $dialog) {
    "== WRONG: no window of Windows came within $Patience s"
    if (-not $running.HasExited) { $running.Kill() }
    $script:wrong += 1
} else {
    Show-Dialog $dialog
    Type-Name $dialog (Join-Path $folder "kept.rs")
    "pressed the first button, with the path of kept.rs in the box"
    Press $dialog 1
    $name = [Liyab.Windows]::Text($dialog)
    $asks = Wait-Dialog $running.Id $name
    if (-not $asks) {
        "== WRONG: Windows did not ask before writing over a file"
        $script:wrong += 1
        if (-not $running.HasExited) { $running.Kill() }
    } else {
        $words = ([Liyab.Windows]::Inside($asks) | ForEach-Object { [Liyab.Windows]::Text($_) } | Where-Object { $_ }) -join ' | '
        "Windows asks, in a window called `"$([Liyab.Windows]::Text($asks))`": $($words -replace '\s+', ' ')"
        # Its two buttons are Yes and No, in that order, in whatever language Windows speaks.
        $no = [Liyab.Windows]::Inside($asks) | Where-Object { [Liyab.Windows]::Kind($_) -eq 'Button' } | Select-Object -Last 1
        "pressed its last button, $([Liyab.Windows]::Text($no)), and then closed the first window"
        $null = [Liyab.Windows]::Post($no, $BM_CLICK, [IntPtr]::Zero, [IntPtr]::Zero)
        Start-Sleep -Milliseconds 600
        Press $dialog 2
        Read-Answer $running "nothing was chosen"
    }
}
"kept.rs still says: $((Get-Content (Join-Path $folder 'kept.rs') -Raw).Trim())"

if ($InTheWindow) {
    "== In the window: a script presses File, Open and then File, Save as, and each window of Windows is answered"
    $script = Join-Path $folder "in-the-window.script"
    Set-Content -Path $script -Encoding ASCII -Value @(
        "board esp32-c3-supermini",
        "example kit-blink",
        "wait 0.5",
        "choose open",
        "wait 0.6",
        "expect file kept.rs: a sketch, kept in",
        "expect editor // a sketch that is there",
        "expect bar Opened kept.rs, from",
        "choose save",
        "wait 0.6",
        "expect file late-light.rs: a sketch, kept in",
        "expect bar Saved as late-light.rs, in",
        "quit"
    )
    Copy-Item (Join-Path $liyab $Program) (Join-Path $liyab "scratch\liyab-run.exe") -Force
    $env:LIYAB_SCRIPT_MAY_SHOW = "files"
    if (-not $env:LIYAB_HOME) { $env:LIYAB_HOME = Join-Path $liyab "scratch\home" }
    $said = Join-Path $folder "in-the-window.txt"
    $running = Start-Process -FilePath (Join-Path $liyab "scratch\liyab-run.exe") -ArgumentList @("--aside", "--size", "1280x720", "--script", (Quoted $script)) -RedirectStandardOutput $said -PassThru
    # Asked for now, so that how the program ended can be read when it has.
    $null = $running.Handle
    $env:LIYAB_SCRIPT_MAY_SHOW = ""
    $dialog = Wait-Dialog $running.Id "" "Open a sketch"
    if (-not $dialog) {
        "== WRONG: File, Open showed no window of Windows within $Patience s"
        $script:wrong += 1
    } else {
        "File, Open: the window `"$([Liyab.Windows]::Text($dialog))`" came, to be seen on the screen: $([Liyab.Windows]::IsWindowVisible($dialog))"
        Type-Name $dialog (Join-Path $folder "kept.rs")
        Press $dialog 1
        "typed the path of kept.rs and pressed the first button"
        $dialog = Wait-Dialog $running.Id "" "Save the sketch as"
        if (-not $dialog) {
            "== WRONG: File, Save as showed no window of Windows within $Patience s"
            $script:wrong += 1
        } else {
            # The name it offers is put into its box a moment after the box is there.
            $box = Get-NameBox $dialog
            foreach ($try in 1..20) {
                if ([Liyab.Windows]::Text($box)) { break }
                Start-Sleep -Milliseconds 100
            }
            "File, Save as: the window `"$([Liyab.Windows]::Text($dialog))`" came, offering `"$([Liyab.Windows]::Text($box))`""
            Type-Name $dialog (Join-Path $folder "late-light")
            Press $dialog 1
            "typed the path of late-light, with no .rs, and pressed the first button"
        }
    }
    if (-not $running.WaitForExit(8000)) {
        "== WRONG: Liyab did not end within 8 s. It is stopped."
        $running.Kill()
        $script:wrong += 1
    } else {
        $running.WaitForExit()
        "the script ended with $($running.ExitCode)"
        if ($running.ExitCode -ne 0) {
            Get-Content $said | Select-Object -First 8
            "== WRONG: the window did not say what the script expects"
            $script:wrong += 1
        } else {
            $saved = Join-Path $folder "late-light.rs"
            if ((Test-Path $saved) -and ((Get-Content $saved -Raw).Trim() -eq (Get-Content (Join-Path $folder "kept.rs") -Raw).Trim())) {
                "late-light.rs is there, and holds what kept.rs holds: the sketch that was opened is the sketch that was saved"
                "== right"
            } else {
                "== WRONG: late-light.rs is not what was opened and saved"
                $script:wrong += 1
            }
        }
    }
}
"== done at $(Get-Date -Format 'HH:mm:ss'), $wrong wrong"
exit $wrong
