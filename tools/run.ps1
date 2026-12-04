# Runs the app on Windows.
#
# The Windows GNU toolchain that ships with rustup has no C compiler, and the
# Python parser in `tree-sitter` is written in C, so the MSVC toolchain is
# used. This script loads the Visual Studio build tools first.
#
#   .\tools\run.ps1                       run the app
#   .\tools\run.ps1 --debug               run it without the optimisations
#   .\tools\run.ps1 .\examples\debug_demo.py   open a file
#
# On macOS and Linux, use `cargo run --release -p pyde-app` instead.

param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Args = @())

$ErrorActionPreference = "Stop"

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vswhere) {
    $install = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($install) {
        $vcvars = Join-Path $install "VC\Auxiliary\Build\vcvars64.bat"
        if (Test-Path $vcvars) {
            $lines = & cmd /c "call `"$vcvars`" >nul 2>&1 && set"
            foreach ($line in $lines) {
                if ($line -match '^([^=]+)=(.*)$') {
                    Set-Item -Path "Env:$($matches[1])" -Value $matches[2]
                }
            }
        }
    }
}

$toolchain = "stable-x86_64-pc-windows-msvc"
$prefix = @()
if ((rustup toolchain list) -match $toolchain) {
    $prefix = @("+$toolchain")
}

$profile = "release"
if ($Args -contains "--debug") {
    $profile = "dev"
    $Args = $Args | Where-Object { $_ -ne "--debug" }
}

# The toolchain has to come first, and the file names after the `--`.
$command = $prefix + @("run", "--profile", $profile, "-p", "pyde-app", "--") + $Args

Push-Location (Join-Path $PSScriptRoot "..")
try {
    & cargo @command
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
