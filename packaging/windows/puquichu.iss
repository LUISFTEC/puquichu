; Instalador de Puquichu para Windows (Inno Setup 6)
; Compilar con: iscc /DAppVersion=2.0.2 packaging\windows\puquichu.iss

#ifndef AppVersion
  #define AppVersion "2.0.2"
#endif

#ifndef SourceDir
  #define SourceDir "..\..\build\dist\puquichu"
#endif

[Setup]
AppId={{8C3E9F4A-7D1B-4F62-9A2E-5E1B8D4C2F91}}
AppName=Puquichu
AppVersion={#AppVersion}
AppVerName=Puquichu {#AppVersion}
AppPublisher=LUISFTEC
AppPublisherURL=https://github.com/LUISFTEC/puquichu
AppSupportURL=https://github.com/LUISFTEC/puquichu/issues
AppUpdatesURL=https://github.com/LUISFTEC/puquichu/releases
DefaultDirName={autopf}\Puquichu
DefaultGroupName=Puquichu
AllowNoIcons=yes
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\..\build
OutputBaseFilename=Puquichu-{#AppVersion}-Setup
SetupIconFile=..\..\assets\puquichu.ico
UninstallDisplayIcon={app}\Puquichu.exe
UninstallDisplayName=Puquichu
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Puquichu"; Filename: "{app}\Puquichu.exe"; IconFilename: "{app}\assets\puquichu.ico"
Name: "{autodesktop}\Puquichu"; Filename: "{app}\Puquichu.exe"; IconFilename: "{app}\assets\puquichu.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\Puquichu.exe"; Description: "{cm:LaunchProgram,Puquichu}"; Flags: nowait postinstall skipifsilent
