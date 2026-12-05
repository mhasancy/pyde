; The Windows installer. It installs for one learner, so it needs no
; administrator password, which school computers often do not give.
;
;   ISCC.exe /DVersion=0.4.0 packaging\windows\pyde.iss
;
; Build the release first: .\tools\build.ps1 build --release

#ifndef Version
  #error Pass the version: /DVersion=x.y.z
#endif

[Setup]
AppId={{7B1E5C0A-6D1F-4B8E-9C53-2F0A4E9D71B6}
AppName=PyDE
AppVersion={#Version}
AppPublisher=Mahadi Hasan
AppPublisherURL=https://github.com/mhasancy/pyde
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
OutputDir=..\..\target\package
OutputBaseFilename=PyDE_{#Version}_x64-setup

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\..\target\release\pyde-app.exe"; DestDir: "{app}"; DestName: "pyde.exe"; Flags: ignoreversion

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
