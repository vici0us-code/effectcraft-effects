; Element 3D - Inno Setup 6 installer
; Installs the Element 3D effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "Element 3D"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\element_3d.wasm"

[Setup]
AppId={{FAABE81B-701A-4BCE-ADE4-60F0A122F95A}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=Element3D-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "element-3d.wasm"; Flags: ignoreversion

[Code]
function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if (CurPageID = wpSelectDir) and not DirExists(ExpandConstant('{userappdata}\EffectCraft')) then
  begin
    if MsgBox('The EffectCraft settings folder was not found. The plug-in will not load until EffectCraft has run once. Install anyway?',
      mbConfirmation, MB_YESNO) = IDNO then
      Result := False;
  end;
end;
