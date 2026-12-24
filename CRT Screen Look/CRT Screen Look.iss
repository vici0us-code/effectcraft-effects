; CRT Screen Look - Inno Setup 6 installer
; Installs the CRT Screen Look effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "CRT Screen Look"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\crt_screen_look.wasm"

[Setup]
AppId={{F6A63393-0F57-4CDF-BDF9-1145A81EEDC8}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=CRTScreenLook-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "crt_screen_look.wasm"; Flags: ignoreversion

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
