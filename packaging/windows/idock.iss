; iDock Windows x64 Installer Script (Inno Setup 6)
; Builds a self-contained per-user installer (no Admin UAC required) with:
;   - Desktop & Start Menu shortcuts
;   - Optional "Add iDock CLI to User PATH" (cleanly removed on uninstall)
;   - Standard Windows Add/Remove Programs uninstaller
;   - LZMA2 ultra-compact compression (~7 MB)

#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef SourceDir
  #define SourceDir "..\..\dist\stage"
#endif
#ifndef OutputDir
  #define OutputDir "..\..\dist"
#endif
#ifndef OutputBaseFilename
  #define OutputBaseFilename "iDock-v" + AppVersion + "-windows-x64-setup"
#endif

[Setup]
AppId={{8F6D5A7E-4B1C-4C2E-9D3A-2E7B1A6F4C89}
AppName=iDock
AppVersion={#AppVersion}
AppVerName=iDock v{#AppVersion}
AppPublisher=phohoccode
AppPublisherURL=https://github.com/phohoccode/iDock
AppSupportURL=https://github.com/phohoccode/iDock/issues
AppUpdatesURL=https://github.com/phohoccode/iDock/releases
DefaultDirName={autopf}\iDock
DefaultGroupName=iDock
AllowNoIcons=yes
LicenseFile={#SourceDir}\LICENSE-MIT
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseFilename}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ChangesEnvironment=yes
UninstallDisplayIcon={app}\idock.exe
UninstallDisplayName=iDock v{#AppVersion}
#ifdef IconFile
SetupIconFile={#IconFile}
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional shortcuts:"
Name: "addtopath"; Description: "Add &iDock CLI (idock.exe) to User PATH"; GroupDescription: "Developer tools:"

[Files]
Source: "{#SourceDir}\idock.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\iDock"; Filename: "{app}\idock.exe"; Comment: "iDock - iPhone Desktop Controller by phohoccode"
Name: "{group}\Uninstall iDock"; Filename: "{uninstallexe}"
Name: "{autodesktop}\iDock"; Filename: "{app}\idock.exe"; Tasks: desktopicon; Comment: "iDock - iPhone Desktop Controller by phohoccode"

[Run]
Filename: "{app}\idock.exe"; Description: "Launch iDock Control Hub now"; Flags: nowait postinstall skipifsilent

[Code]
const
  EnvKey = 'Environment';

procedure AddToUserPath(Dir: string);
var
  Paths: string;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    Paths := '';
  if Pos(';' + UpperCase(Dir) + ';', ';' + UpperCase(Paths) + ';') > 0 then
    exit;
  if (Paths <> '') and (Paths[Length(Paths)] <> ';') then
    Paths := Paths + ';';
  Paths := Paths + Dir;
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths);
end;

procedure RemoveFromUserPath(Dir: string);
var
  Paths, UpperPaths, UpperDir: string;
  P: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    exit;
  UpperPaths := ';' + UpperCase(Paths) + ';';
  UpperDir := ';' + UpperCase(Dir) + ';';
  P := Pos(UpperDir, UpperPaths);
  if P = 0 then
    exit;
  Delete(Paths, P, Length(Dir));
  StringChangeEx(Paths, ';;', ';', True);
  if (Length(Paths) > 0) and (Paths[1] = ';') then
    Delete(Paths, 1, 1);
  if (Length(Paths) > 0) and (Paths[Length(Paths)] = ';') then
    Delete(Paths, Length(Paths), 1);
  RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToUserPath(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveFromUserPath(ExpandConstant('{app}'));
end;
