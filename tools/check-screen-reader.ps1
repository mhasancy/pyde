# Checks what a screen reader such as Narrator can read in PyDE on Windows.
#
# Narrator reads the UI Automation tree. This script starts the debug build
# on an example that ends in an error, presses Run the way Narrator would,
# and lists the tree. It fails when a control or a piece of text has no name,
# because Narrator would then say only "button" or nothing at all.
#
#   .\tools\build.ps1 build -p pyde-app
#   .\tools\check-screen-reader.ps1
#
# GPUI's test platform never turns accessibility on, so `cargo test` cannot
# check this; the real window is needed.

param([string]$Exe = "target\debug\pyde-app.exe")

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]
$Scope = [System.Windows.Automation.TreeScope]

$root = Split-Path $PSScriptRoot -Parent
# A whole path, so the program finds its file from its own folder.
$example = Join-Path $root "examples\error_demo.py"
$process = Start-Process -FilePath (Join-Path $root $Exe) -ArgumentList "`"$example`"" -PassThru

try {
    $cond = New-Object System.Windows.Automation.PropertyCondition($A::ProcessIdProperty, $process.Id)
    $window = $null
    for ($i = 0; $i -lt 40 -and -not $window; $i++) {
        Start-Sleep -Milliseconds 500
        $window = $A::RootElement.FindFirst($Scope::Children, $cond)
    }
    if (-not $window) { throw "PyDE's window did not open." }
    # AccessKit builds its tree on the first request.
    Start-Sleep -Seconds 2

    # The toolbar's Run button comes after the Run menu.
    $named = New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, "Run")
    $runs = $window.FindAll($Scope::Descendants, $named)
    $runs[$runs.Count - 1].GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
    Start-Sleep -Seconds 6

    $walker = [System.Windows.Automation.TreeWalker]::RawViewWalker
    $unnamed = New-Object System.Collections.Generic.List[string]
    $texts = 0
    function Walk($element, $depth) {
        $current = $element.Current
        $type = $current.ControlType.ProgrammaticName -replace "ControlType\.", ""
        $name = $current.Name
        # A document is read through its text, not its name.
        if ($type -eq "Document") {
            $pattern = $null
            if ($element.TryGetCurrentPattern([System.Windows.Automation.TextPattern]::Pattern, [ref]$pattern)) {
                $name = $pattern.DocumentRange.GetText(200).Trim() -replace "\s+", " "
            }
        }
        "{0}{1} [{2}]" -f ("  " * $depth), $type, $name
        if ($type -eq "Text" -or $type -eq "Document") { $script:texts++ }
        $speaks = $current.IsKeyboardFocusable -or $type -eq "Text" -or $type -eq "Document"
        # A tooltip is named by what it points at.
        if ($speaks -and -not $name -and $type -ne "ToolTip") {
            $unnamed.Add("$type at $($current.BoundingRectangle)")
        }
        $child = $walker.GetFirstChild($element)
        while ($child) {
            Walk $child ($depth + 1)
            $child = $walker.GetNextSibling($child)
        }
    }
    Walk $window 0
} finally {
    Stop-Process -Id $process.Id -ErrorAction SilentlyContinue
}

if ($texts -eq 0) { throw "No text reached the screen reader." }
if ($unnamed.Count -gt 0) {
    "Without a name:"
    $unnamed | ForEach-Object { "  $_" }
    exit 1
}
"Every control and every piece of text has a name."
