; Volumetric Light Rays - Inno Setup 6 installer
; Installs the Volumetric Light Rays effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "Volumetric Light Rays"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\volumetric_light_rays.wasm"

[Setup]
AppId={{B510C255-B93F-44B5-9034-E5F7F636B0D7}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=VolumetricLightRays-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "volumetric_light_rays.wasm"; Flags: ignoreversion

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
