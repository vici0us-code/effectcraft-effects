; Lock and Stabilize - Inno Setup 6 installer
; Installs the Lock and Stabilize ScriptUI panel into EffectCraft's
; Scripts\ScriptUI Panels folder (%APPDATA%\EffectCraft on Windows).
;
; Compile with Inno Setup's ISCC.exe after editing Lock and Stabilize.jsx.

#define AppName "Lock and Stabilize"
#define AppVersion "1.0.0"
#define PanelName "Lock and Stabilize.jsx"

[Setup]
AppId={{F5A08D42-1147-4096-91CB-464619193F3C}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Scripts\ScriptUI Panels
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=LockAndStabilize-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft panel)

[Files]
Source: "{#PanelName}"; DestDir: "{app}"; Flags: ignoreversion

[Code]
function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpSelectDir) and not DirExists(ExpandConstant('{userappdata}\EffectCraft')) then
  begin
    if MsgBox('The EffectCraft settings folder was not found. The panel will not show until EffectCraft has run once. Install anyway?',
      mbConfirmation, MB_YESNO) = IDNO then
      Result := False;
  end;
end;
