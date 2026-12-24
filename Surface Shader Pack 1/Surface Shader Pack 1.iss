; Surface Shader Pack 1 - Inno Setup 6 installer
; Installs the Surface Shader Pack 1 effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "Surface Shader Pack 1"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\surface_shader_pack_1.wasm"

[Setup]
AppId={{3D5F7BB5-5117-4F1D-B2D2-EA494C661363}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=SurfaceShaderPack1-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "surface_shader_pack_1.wasm"; Flags: ignoreversion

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
