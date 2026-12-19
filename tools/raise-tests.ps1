param([int]$Verify)
# For a computer whose processor other long jobs fill at above-normal priority: the timing limits of a
# verification then fail for want of processor, not for a fault (docs/TESTS.md, 20 December 2026).
# While the verifier with process id $Verify runs, this gives above-normal priority to every program it
# starts, and to every program those start: cargo, rustc, the test programs, liyab-check, the Liyab
# window and the compiled models. Windows does not pass that priority on to the programs a program
# starts, so each is raised as it appears. No other program is touched.
#
#   $run = Start-Process python -ArgumentList '-u tools\verify.py --profile quick' -PassThru
#   $run.PriorityClass = 'AboveNormal'
#   powershell -ExecutionPolicy Bypass -File tools\raise-tests.ps1 -Verify $run.Id
try { (Get-Process -Id $PID).PriorityClass = 'AboveNormal' } catch {}
while (Get-Process -Id $Verify -ErrorAction SilentlyContinue) {
    $started = @{}
    $children = @{}
    foreach ($process in Get-CimInstance Win32_Process -Property ProcessId, ParentProcessId, CreationDate) {
        $id = [int]$process.ProcessId
        $parent = [int]$process.ParentProcessId
        $started[$id] = $process.CreationDate
        if (-not $children.ContainsKey($parent)) { $children[$parent] = New-Object System.Collections.Generic.List[int] }
        $children[$parent].Add($id)
    }
    # Every program under the verifier. A program counts as started by another only when it is the
    # younger of the two: Windows gives the number of a program that has ended to a new one.
    $mine = New-Object System.Collections.Generic.List[int]
    $queue = New-Object System.Collections.Generic.Queue[int]
    $queue.Enqueue($Verify)
    $seen = @{ $Verify = $true }
    while ($queue.Count -gt 0) {
        $parent = $queue.Dequeue()
        if (-not $children.ContainsKey($parent)) { continue }
        foreach ($id in $children[$parent]) {
            if ($seen.ContainsKey($id) -or $id -eq $PID) { continue }
            if ($started[$id] -and $started[$parent] -and $started[$id] -lt $started[$parent]) { continue }
            $seen[$id] = $true
            $mine.Add($id)
            $queue.Enqueue($id)
        }
    }
    foreach ($id in $mine) {
        $process = Get-Process -Id $id -ErrorAction SilentlyContinue
        if ($process -and $process.PriorityClass -ne 'AboveNormal') {
            try { $process.PriorityClass = 'AboveNormal' } catch {}
        }
    }
    Start-Sleep -Milliseconds 750
}
