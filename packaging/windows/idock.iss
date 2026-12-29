; iDock Windows x64 Installer Script (Inno Setup 6)
; Production Readiness Contract (T13 / F23 / ADR-07):
;   - Canonical per-user installation (PrivilegesRequired=lowest, no admin override mismatch)
;   - Opt-in User PATH entry with explicit ownership tracking (only removes entries added by installer)
;   - Preserves %LOCALAPPDATA%\iDock user configuration & pairings across upgrade/uninstall
;   - Native CloseApplications file-in-use handling (no wildcard process kill)
;   - Stages full LICENSE-MIT, LICENSE-APACHE, THIRD-PARTY-NOTICES.txt, and COMPATIBILITY.md

#ifndef AppVersion
  #define AppVersion "0.8.0-beta.1"
#endif
#ifndef CoreVersion
  #define CoreVersion "0.8.0"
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
VersionInfoVersion={#CoreVersion}.0
VersionInfoProductVersion={#CoreVersion}.0
VersionInfoProductTextVersion={#AppVersion}
AppPublisher=phohoccode
AppPublisherURL=https://github.com/phohoccode/iDock
AppSupportURL=https://github.com/phohoccode/iDock/issues
AppUpdatesURL=https://github.com/phohoccode/iDock/releases
DefaultDirName={userpf}\iDock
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
CloseApplications=yes
RestartApplications=yes
ChangesEnvironment=yes
UninstallDisplayIcon={app}\idock-desktop.exe
UninstallDisplayName=iDock v{#AppVersion}
#ifdef IconFile
SetupIconFile={#IconFile}
#endif
#ifdef SignToolCommand
SignTool=idocksign
SignedUninstaller=yes
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked
Name: "addtopath"; Description: "Add &iDock CLI (idock.exe) to current user PATH"; GroupDescription: "Developer tools:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\idock-desktop.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\idock.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\COMPATIBILITY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\iDock"; Filename: "{app}\idock-desktop.exe"; Comment: "iDock - iPhone & Android Desktop Controller by phohoccode"
Name: "{group}\iDock (Classic Control Hub)"; Filename: "{app}\idock.exe"; Comment: "iDock CLI & Classic egui Control Hub"
Name: "{group}\Uninstall iDock"; Filename: "{uninstallexe}"
Name: "{userdesktop}\iDock"; Filename: "{app}\idock-desktop.exe"; Tasks: desktopicon; Comment: "iDock - iPhone & Android Desktop Controller by phohoccode"

[Run]
Filename: "{app}\idock-desktop.exe"; Description: "Launch iDock Desktop now"; Flags: nowait postinstall skipifsilent

[Code]
const
  EnvKey = 'Environment';
  OwnershipKey = 'Software\phohoccode\iDock';
  OwnedPathValue = 'OwnedPathEntry';

function NormalizeDir(Dir: string): string;
begin
  Result := Trim(Dir);
  while (Length(Result) > 3) and (Result[Length(Result)] = '\') do
    Delete(Result, Length(Result), 1);
end;

function PathContainsDir(Paths, Dir: string): Boolean;
var
  NormDir, Remaining, Entry: string;
  SepPos: Integer;
begin
  Result := False;
  NormDir := UpperCase(NormalizeDir(Dir));
  Remaining := Paths;
  while Remaining <> '' do
  begin
    SepPos := Pos(';', Remaining);
    if SepPos > 0 then
    begin
      Entry := Copy(Remaining, 1, SepPos - 1);
      Delete(Remaining, 1, SepPos);
    end else
    begin
      Entry := Remaining;
      Remaining := '';
    end;
    if UpperCase(NormalizeDir(Entry)) = NormDir then
    begin
      Result := True;
      exit;
    end;
  end;
end;

procedure AddToUserPathOwned(Dir: string);
var
  Paths, NormDir: string;
begin
  NormDir := NormalizeDir(Dir);
  if not RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    Paths := '';

  // Do not claim ownership if the user already had this directory on PATH beforehand (F23)
  if PathContainsDir(Paths, NormDir) then
    exit;

  if (Paths <> '') and (Paths[Length(Paths)] <> ';') then
    Paths := Paths + ';';
  Paths := Paths + NormDir;

  if RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
    RegWriteStringValue(HKEY_CURRENT_USER, OwnershipKey, OwnedPathValue, NormDir);
end;

procedure RemoveOwnedUserPath(Dir: string);
var
  Paths, OwnedDir, NormDir, Remaining, Entry, Rebuilt: string;
  SepPos: Integer;
begin
  if not RegQueryStringValue(HKEY_CURRENT_USER, OwnershipKey, OwnedPathValue, OwnedDir) then
    exit;

  NormDir := NormalizeDir(Dir);
  if UpperCase(NormalizeDir(OwnedDir)) <> UpperCase(NormDir) then
    exit;

  if RegQueryStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Paths) then
  begin
    Rebuilt := '';
    Remaining := Paths;
    while Remaining <> '' do
    begin
      SepPos := Pos(';', Remaining);
      if SepPos > 0 then
      begin
        Entry := Copy(Remaining, 1, SepPos - 1);
        Delete(Remaining, 1, SepPos);
      end else
      begin
        Entry := Remaining;
        Remaining := '';
      end;
      if (Trim(Entry) <> '') and (UpperCase(NormalizeDir(Entry)) <> UpperCase(NormDir)) then
      begin
        if Rebuilt <> '' then
          Rebuilt := Rebuilt + ';';
        Rebuilt := Rebuilt + Entry;
      end;
    end;
    RegWriteExpandStringValue(HKEY_CURRENT_USER, EnvKey, 'Path', Rebuilt);
  end;

  RegDeleteValue(HKEY_CURRENT_USER, OwnershipKey, OwnedPathValue);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and WizardIsTaskSelected('addtopath') then
    AddToUserPathOwned(ExpandConstant('{app}'));
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveOwnedUserPath(ExpandConstant('{app}'));
end;
