; Optical Retime Pro - Inno Setup 6 installer
; Installs the Optical Retime Pro ScriptUI panel into EffectCraft's
; Scripts\ScriptUI Panels folder (%APPDATA%\EffectCraft on Windows).
;
; Compile with Inno Setup's ISCC.exe after editing Optical Retime Pro.jsx.

#define AppName "Optical Retime Pro"
#define AppVersion "1.0.0"
#define PanelName "Optical Retime Pro.jsx"

[Setup]
AppId={{397A9FCE-E5BB-4741-A42F-0D5EA397997B}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Scripts\ScriptUI Panels
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=OpticalRetimePro-{#AppVersion}-setup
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
