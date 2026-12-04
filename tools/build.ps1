# Builds the app on Windows.
#
# The Windows GNU toolchain that ships with rustup has no C compiler, and the
# Python parser in `tree-sitter` is written in C. The MSVC toolchain works, so
# this script loads the Visual Studio build tools first and then runs cargo.
#
#   .\tools\build.ps1            build everything in debug
#   .\tools\build.ps1 --release  build the release
#   .\tools\build.ps1 test       run the tests

param([Parameter(ValueFromRemainingArguments = $true)][string[]]$Args = @("build"))

$ErrorActionPreference = "Stop"

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (Test-Path $vswhere) {
    $install = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    if ($install) {
        $vcvars = Join-Path $install "VC\Auxiliary\Build\vcvars64.bat"
        if (Test-Path $vcvars) {
            # Load the build tools into this process, then hand over to cargo.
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
if ((rustup toolchain list) -match $toolchain) {
    $Args = @("+$toolchain") + $Args
}

Push-Location (Join-Path $PSScriptRoot "..")
try {
    & cargo @Args
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
