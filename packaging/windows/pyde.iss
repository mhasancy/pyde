; The Windows installer. It installs for one learner, so it needs no
; administrator password, which school computers often do not give.
;
;   ISCC.exe /DVersion=0.4.0 packaging\windows\pyde.iss
;
; Build the release and fetch the Python that ships inside it first:
;
;   .\tools\build.ps1 build --release
;   python tools\fetch_python.py

#ifndef Version
  #error Pass the version: /DVersion=x.y.z
#endif

; A full Python with Tk and pip, so a learner needs nothing else and turtle
; works. The learner's packages go to PyDE's data folder, not here.
#define PythonDir "..\..\target\python\x86_64-pc-windows-msvc\python"
#if !FileExists(AddBackslash(SourcePath) + PythonDir + "\python.exe")
  #error The bundled Python is missing: run python tools\fetch_python.py
#endif

[Setup]
AppId={{7B1E5C0A-6D1F-4B8E-9C53-2F0A4E9D71B6}
AppName=PyDE
AppVersion={#Version}
AppPublisher=Mahadi Hasan
AppPublisherURL=https://github.com/mhasancy/pyde
AppSupportURL=https://github.com/mhasancy/pyde/releases
AppCopyright=Copyright (C) 2026 Mahadi Hasan
VersionInfoVersion={#Version}.0
VersionInfoCompany=Mahadi Hasan
VersionInfoDescription=PyDE Setup
VersionInfoProductName=PyDE
UninstallDisplayName=PyDE
DisableWelcomePage=no
DisableDirPage=no
DefaultDirName={autopf}\PyDE
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
SetupIconFile=..\..\crates\pyde-app\resources\pyde.ico
UninstallDisplayIcon={app}\pyde.exe
ChangesAssociations=yes
; A PyDE window with unsaved work must never be closed by the installer.
CloseApplications=no
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; Pictures drawn by tools\make_installer_art.py, one for each screen sharpness.
WizardImageFile=wizard-large.bmp,wizard-large@2x.bmp
WizardSmallImageFile=wizard-small.bmp,wizard-small@2x.bmp
OutputDir=..\..\target\package
OutputBaseFilename=PyDE_{#Version}_x64-setup

[Messages]
WelcomeLabel1=Welcome to PyDE {#Version}
WelcomeLabel2=This will install PyDE, a Python IDE for beginners, on your computer.%n%nIt is a good idea to close other programs before you go on.
FinishedHeadingLabel=PyDE is ready
FinishedLabel=PyDE has been installed. Choose Finish to close Setup.

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\target\release\pyde-app.exe"; DestDir: "{app}"; DestName: "pyde.exe"; Flags: ignoreversion
Source: "{#PythonDir}\*"; DestDir: "{app}\python"; Excludes: ".pyde-archive"; Flags: ignoreversion recursesubdirs createallsubdirs

; An update replaces the whole Python, so no file of an older release is left
; behind to be imported by mistake.
[InstallDelete]
Type: filesandordirs; Name: "{app}\python"

; Python may write compiled files next to its own modules, which the
; installer did not put there.
[UninstallDelete]
Type: filesandordirs; Name: "{app}\python"

[Icons]
Name: "{autoprograms}\PyDE"; Filename: "{app}\pyde.exe"
Name: "{autodesktop}\PyDE"; Filename: "{app}\pyde.exe"; Tasks: desktopicon

; PyDE is offered under "Open with" for Python files. It does not take them
; over: the learner chooses the default in Windows.
[Registry]
Root: HKA; Subkey: "Software\Classes\PyDE.Python"; ValueType: string; ValueData: "Python source file"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\PyDE.Python\DefaultIcon"; ValueType: string; ValueData: "{app}\pyde.exe,0"
Root: HKA; Subkey: "Software\Classes\PyDE.Python\shell\open\command"; ValueType: string; ValueData: """{app}\pyde.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.py\OpenWithProgids"; ValueType: string; ValueName: "PyDE.Python"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.pyw\OpenWithProgids"; ValueType: string; ValueName: "PyDE.Python"; ValueData: ""; Flags: uninsdeletevalue

[Run]
Filename: "{app}\pyde.exe"; Description: "Open PyDE"; Flags: nowait postinstall skipifsilent
; An update from inside PyDE installs silently, then opens PyDE again.
Filename: "{app}\pyde.exe"; Flags: nowait; Check: WizardSilent
