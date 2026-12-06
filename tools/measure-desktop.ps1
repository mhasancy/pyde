# Compare two builds of the Windows check_desktop example on the same desktop.
param(
    [Parameter(Mandatory)][string]$Baseline,
    [string]$Updated = 'target/debug/examples/check_desktop.exe'
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
Add-Type -TypeDefinition @'
using System.Runtime.InteropServices;
public static class PydeMeasureWindow {
    [StructLayout(LayoutKind.Sequential)]
    public struct Rect { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool GetWindowRect(System.IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll", SetLastError = true)]
    public static extern bool SetWindowPos(System.IntPtr hwnd, System.IntPtr after,
        int x, int y, int width, int height, uint flags);
}
'@

function Measure-Resize($app, $root, $build) {
    $rect = New-Object 'PydeMeasureWindow+Rect'
    if (![PydeMeasureWindow]::GetWindowRect($app.MainWindowHandle, [ref]$rect)) {
        throw 'Could not read the workspace bounds'
    }
    $width = $rect.Right - $rect.Left
    $height = $rect.Bottom - $rect.Top
    $runName = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::NameProperty, 'Run')
    $button = [System.Windows.Automation.PropertyCondition]::new(
        [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
        [System.Windows.Automation.ControlType]::Button)
    $runButton = [System.Windows.Automation.AndCondition]::new($button, $runName)
    $descendants = [System.Windows.Automation.TreeScope]::Descendants
    # Windows exposes both the menu heading and the toolbar action as buttons.
    # At both test widths the toolbar action is the rightmost button named Run.
    $runPosition = {
        $positions = foreach ($element in $root.FindAll($descendants, $runButton)) {
            $bounds = $element.Current.BoundingRectangle
            if (!$bounds.IsEmpty) { $bounds.Left }
        }
        if (!$positions) { throw 'No visible Run button' }
        ($positions | Measure-Object -Maximum).Maximum
    }
    $durations = @()
    $cpu = $app.TotalProcessorTime
    for ($sample = 0; $sample -lt 12; $sample++) {
        $oldX = & $runPosition
        $targetWidth = if ($sample % 2 -eq 0) { $width - 120 } else { $width }
        $elapsed = [Diagnostics.Stopwatch]::StartNew()
        # Keep the window on its monitor and leave keyboard focus alone.
        if (![PydeMeasureWindow]::SetWindowPos($app.MainWindowHandle, [IntPtr]::Zero,
            0, 0, $targetWidth, $height, 0x16)) { throw 'Window resize failed' }
        do {
            $newX = & $runPosition
            if ([math]::Abs($newX - $oldX) -gt 20) { break }
            Start-Sleep -Milliseconds 5
            if ($elapsed.ElapsedMilliseconds -ge 3000) {
                throw "Run stayed at $newX after requesting width $targetWidth (sample $sample)"
            }
        } while ($true)
        $durations += $elapsed.Elapsed.TotalMilliseconds
    }
    $app.Refresh()
    $sorted = @($durations | Sort-Object)
    $median = ($sorted[5] + $sorted[6]) / 2
    Write-Output ("{0} | 12 resizes to observable Run position | median {1:N1} ms | max {2:N1} ms | process CPU {3:N1} ms" -f
        $build, $median, $sorted[-1], ($app.TotalProcessorTime - $cpu).TotalMilliseconds)
}

$programs = [ordered]@{
    Baseline = (Resolve-Path -LiteralPath $Baseline).Path
    Updated = (Resolve-Path -LiteralPath $Updated).Path
}

for ($sample = 1; $sample -le 5; $sample++) {
    foreach ($entry in $programs.GetEnumerator()) {
        $frame = & $entry.Value
        if ($LASTEXITCODE -ne 0) { throw "Could not measure the $($entry.Key) build" }
        Write-Output "$($entry.Key) sample $sample | $frame"
    }
}

foreach ($entry in $programs.GetEnumerator()) {
    # Suppress the console window so MainWindowHandle identifies the workspace.
    $start = [Diagnostics.ProcessStartInfo]::new($entry.Value, '--inspect')
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $app = [Diagnostics.Process]::Start($start)
    try {
        Start-Sleep -Seconds 4
        $app.Refresh()
        if ($app.HasExited) { throw "$($entry.Key) exited before observation" }
        $cpu = $app.TotalProcessorTime
        Start-Sleep -Seconds 5
        $app.Refresh()
        Write-Output ("{0} | idle CPU {1} ms / 5 s | working set {2:N2} MiB | private {3:N2} MiB" -f
            $entry.Key, ($app.TotalProcessorTime - $cpu).TotalMilliseconds,
            ($app.WorkingSet64 / 1MB), ($app.PrivateMemorySize64 / 1MB))

        if ($app.MainWindowHandle -eq 0) { throw "$($entry.Key) has no visible workspace window" }
        $root = [System.Windows.Automation.AutomationElement]::FromHandle($app.MainWindowHandle)
        $deadline = [datetime]::UtcNow.AddSeconds(5)
        do {
            $elements = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants,
                [System.Windows.Automation.Condition]::TrueCondition)
            $names = @($elements | ForEach-Object { $_.Current.Name })
            if ($names -contains 'Run') { break }
            Start-Sleep -Milliseconds 200
        } while ([datetime]::UtcNow -lt $deadline)
        foreach ($label in 'Run', 'untitled.py', 'Side panel width', 'Bottom panel height') {
            Write-Output "$($entry.Key) | UI Automation | $label | $($names -contains $label)"
        }
        $types = $elements | ForEach-Object { $_.Current.ControlType.ProgrammaticName } | Sort-Object -Unique
        Write-Output "$($entry.Key) | UI Automation roles | $($types -join ', ')"
        Measure-Resize $app $root $entry.Key
    }
    finally {
        if (!$app.HasExited) {
            [void]$app.CloseMainWindow()
            if (!$app.WaitForExit(5000)) { $app.Kill(); $app.WaitForExit() }
        }
        $app.Dispose()
    }
}
