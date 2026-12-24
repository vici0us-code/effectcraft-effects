; Quick Export - Inno Setup 6 installer
; Installs the Quick Export ScriptUI panel into EffectCraft's
; Scripts\ScriptUI Panels folder (%APPDATA%\EffectCraft on Windows).
;
; Compile with Inno Setup's ISCC.exe after editing Quick Export.jsx.

#define AppName "Quick Export"
#define AppVersion "1.0.0"
#define PanelName "Quick Export.jsx"

[Setup]
AppId={{029B7A33-F0C6-42C9-A0B7-D08CD8628EA8}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Scripts\ScriptUI Panels
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=QuickExport-{#AppVersion}-setup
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
