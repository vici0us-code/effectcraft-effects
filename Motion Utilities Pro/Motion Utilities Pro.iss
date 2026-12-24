; Motion Utilities Pro - Inno Setup 6 installer
; Installs the Motion Utilities Pro ScriptUI panel into EffectCraft's
; Scripts\ScriptUI Panels folder (%APPDATA%\EffectCraft on Windows).
;
; Compile with Inno Setup's ISCC.exe after editing Motion Utilities Pro.jsx.

#define AppName "Motion Utilities Pro"
#define AppVersion "1.0.0"
#define PanelName "Motion Utilities Pro.jsx"

[Setup]
AppId={{0EF2FE34-A6CF-4A25-AA57-BAC8F09B5E9A}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Scripts\ScriptUI Panels
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=MotionUtilitiesPro-{#AppVersion}-setup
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
