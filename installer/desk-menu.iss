; Desk Menu Windows installer (Inno Setup 6)
; Built by .github/workflows/release.yml: ISCC.exe /DAppVersion=<version> installer\desk-menu.iss

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif

#define AppName "Desk Menu"
#define AppPublisher "munanshang"
#define AppURL "https://github.com/munanshang/desk-menu"
#define AppExeName "desk-menu.exe"

[Setup]
AppId={{B0A2797D-5A1D-4C0E-AF23-7E965D6D2B1F}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}/issues
AppUpdatesURL={#AppURL}/releases
DefaultDirName={localappdata}\Programs\Desk Menu
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
MinVersion=10.0
OutputDir=..\dist
OutputBaseFilename=DeskMenu-Setup-{#AppVersion}
SetupIconFile=..\assets\desk-menu.ico
UninstallDisplayIcon={app}\desk-menu.ico
UninstallDisplayName={#AppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
AllowNoIcons=yes
SetupLogging=yes
UsePreviousAppDir=yes
VersionInfoProductName={#AppName}
VersionInfoProductTextVersion={#AppVersion}
VersionInfoDescription={#AppName} Setup
VersionInfoCompany={#AppPublisher}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\desk-menu.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\desk-menu.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Desk Menu"; Filename: "{app}\desk-menu.exe"; IconFilename: "{app}\desk-menu.ico"; Comment: "Desk Menu - home app launcher"
Name: "{group}\Uninstall Desk Menu"; Filename: "{uninstallexe}"
Name: "{autodesktop}\Desk Menu"; Filename: "{app}\desk-menu.exe"; IconFilename: "{app}\desk-menu.ico"; Comment: "Desk Menu - home app launcher"; Tasks: desktopicon

[Run]
Filename: "{app}\desk-menu.exe"; Description: "{cm:LaunchProgram,Desk Menu}"; Flags: nowait postinstall

[UninstallRun]
Filename: "{sys}\reg.exe"; Parameters: "delete ""HKCU\Software\Microsoft\Windows\CurrentVersion\Run"" /v DeskMenu /f"; Flags: runhidden; RunOnceId: "RemoveDeskMenuAutoStart"
