; Production Utility Suite - Inno Setup 6 installer
; Installs the Production Utility Suite ScriptUI panel into EffectCraft's
; Scripts\ScriptUI Panels folder (%APPDATA%\\EffectCraft on Windows).
;
; Compile with Inno Setup's ISCC.exe after editing Production Utility Suite.jsx.

#define AppName "Production Utility Suite"
#define AppVersion "1.0.0"
#define PanelName "Production Utility Suite.jsx"

[Setup]
AppId={{9AF60B98-28E9-46DA-A0F4-D4A38D8F2B4E}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Scripts\ScriptUI Panels
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=ProductionUtilitySuite-{#AppVersion}-setup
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
