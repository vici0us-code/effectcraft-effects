; VFX Suite - Inno Setup 6 installer
; Installs the VFX Suite effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "VFX Suite"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\vfx_suite.wasm"

[Setup]
AppId={{D7826A21-7B50-4EC7-BD4C-016FAA1FFE85}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=VFXSuite-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "vfx_suite.wasm"; Flags: ignoreversion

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
