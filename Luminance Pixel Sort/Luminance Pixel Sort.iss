; Luminance Pixel Sort - Inno Setup 6 installer
; Installs the EffectCraft effect plug-in into EffectCraft's Plug-ins folder
; (%APPDATA%\EffectCraft\Plug-ins on Windows).
;
; Build the plug-in first (cargo build --release --target wasm32-unknown-unknown),
; then compile this script with Inno Setup's ISCC.exe.

#define AppName "Luminance Pixel Sort"
#define AppVersion "1.0.0"
#define WasmPath "target\wasm32-unknown-unknown\release\luminance_pixel_sort.wasm"

[Setup]
AppId={{8B5B6E5A-6B14-4F64-A08B-40EDD0BB6C40}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppName} contributors
DefaultDirName={userappdata}\EffectCraft\Plug-ins
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=LuminancePixelSort-{#AppVersion}-setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
UninstallDisplayName={#AppName} (EffectCraft plug-in)
ArchitecturesInstallIn64BitMode=x64compatible

[Files]
Source: "{#WasmPath}"; DestDir: "{app}"; DestName: "luminance_pixel_sort.wasm"; Flags: ignoreversion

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
