; ============================================================================
; setup-cli.iss - Instalador de Windows de Prisma Upscaler CLI
; ----------------------------------------------------------------------------
; Sustituye a scripts\installer\cli-installer.nsi (NSIS). Conserva el
; comportamiento funcional del NSIS:
;   - instala prisma-upscaler-cli.exe y upscale.exe
;   - registra la carpeta en el PATH del usuario (HKCU\Environment\Path)
;   - no requiere privilegios de administrador
;   - no crea accesos directos (el NSIS tampoco los creaba)
;
; Plantilla compartida: Biglex Modern 2.0. Copia autocontenida.
; ============================================================================

#include "version-cli.iss"
#include "identity-cli.iss"

[Setup]
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher=Biglex
AppPublisherURL=https://biglexj.com
AppSupportURL=https://biglexj.com
DefaultDirName={#MyAppDefaultDir}
DefaultGroupName={#MyAppName}
DisableWelcomePage=yes
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
OutputDir={#MyAppOutputDir}
OutputBaseFilename={#MyAppSetupBaseName}_{#MyAppVersion}-setup
SetupIconFile={#MyAppIcon}
UninstallDisplayIcon={app}\{#MyAppExe}
UninstallDisplayName={#MyAppName}
Compression=lzma2/max
SolidCompression=yes
ShowLanguageDialog=no
WizardStyle=modern {#MyAppTheme}
#if MyAppTheme == "dark"
WizardBackColor=#15191C
WizardImageBackColor=#15191C
#else
WizardBackColor=#F7F9FA
WizardImageBackColor=clWhite
#endif
WizardBackColorDynamicDark=#15191C
WizardImageBackColorDynamicDark=#15191C
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
CloseApplications=yes
RestartApplications=no
SetupLogging=yes
VersionInfoDescription={#MyAppName} instalador
VersionInfoProductName={#MyAppName}
VersionInfoCompany=Biglex

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[Messages]
spanish.FinishedHeadingLabel=Instalación completada
spanish.FinishedLabel={#MyAppName} se instaló correctamente.
spanish.FinishedLabelNoIcons={#MyAppName} se instaló correctamente.
spanish.ClickFinish=Pulsa Finalizar para cerrar el instalador.

[CustomMessages]
spanish.RunApp=Ejecutar {#MyAppName}

[Files]
; Extraído explícitamente por la UI; al principio para evitar descomprimir payload solid.
Source: "{#MyAppIcon}"; Flags: dontcopy
; Payload real preparado por build-installer.ps1 (carpeta "cli\").
Source: "cli\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

#include "BiglexModernUI.iss"

[Code]
const
  CliWM_SETTINGCHANGE = $001A;

{ Quita una entrada exacta de una lista separada por punto y coma. }
function RemovePathEntry(const PathValue, Entry: String): String;
var
  Items: TArrayOfString;
  I, Count, SeparatorPos: Integer;
  Rest, Built: String;
begin
  SetArrayLength(Items, 0);
  Count := 0;
  Rest := PathValue;
  while True do
  begin
    SeparatorPos := Pos(';', Rest);
    if SeparatorPos = 0 then
    begin
      if Rest <> '' then
      begin
        SetArrayLength(Items, Count + 1);
        Items[Count] := Rest;
        Inc(Count);
      end;
      Break;
    end;
    SetArrayLength(Items, Count + 1);
    Items[Count] := Copy(Rest, 1, SeparatorPos - 1);
    Inc(Count);
    Rest := Copy(Rest, SeparatorPos + 1, MaxInt);
  end;
  Built := '';
  for I := 0 to Count - 1 do
  begin
    if (Items[I] <> '') and (Items[I] <> Entry) then
    begin
      if Built <> '' then
        Built := Built + ';';
      Built := Built + Items[I];
    end;
  end;
  Result := Built;
end;

procedure AddCliToUserPath();
var
  ExistingPath: String;
  InstallDir: String;
begin
  InstallDir := ExpandConstant('{app}');
  if RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', ExistingPath) then
  begin
    if Pos(';' + InstallDir + ';', ';' + ExistingPath + ';') > 0 then
      Exit;
    if ExistingPath <> '' then
      RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path',
        ExistingPath + ';' + InstallDir)
    else
      RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path',
        InstallDir);
  end
  else
    RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path',
      InstallDir);
  { Aviso asincrono del cambio del PATH.
    SendMessage(HWND_BROADCAST, ...) es sincronico: espera a TODAS las ventanas
    de primer nivel. Si alguna no responde, el instalador se queda colgado
    indefinidamente (asi se quedo el setup-cli, 32 minutos sin terminar, en
    /VERYSILENT). PostMessage encola el aviso y no bloquea. }
  PostMessage(HWND_BROADCAST, CliWM_SETTINGCHANGE, 0, 0);
end;

procedure RemoveCliFromUserPath();
var
  ExistingPath: String;
  InstallDir: String;
begin
  InstallDir := ExpandConstant('{app}');
  if RegQueryStringValue(HKEY_CURRENT_USER, 'Environment', 'Path', ExistingPath) then
  begin
    if Pos(';' + InstallDir + ';', ';' + ExistingPath + ';') = 0 then
      Exit;
    RegWriteExpandStringValue(HKEY_CURRENT_USER, 'Environment', 'Path',
      RemovePathEntry(ExistingPath, InstallDir));
    { Aviso asincrono del cambio del PATH.
      SendMessage(HWND_BROADCAST, ...) es sincronico: espera a TODAS las ventanas
      de primer nivel. Si alguna no responde, el instalador se queda colgado
      indefinidamente (asi se quedo el setup-cli, 32 minutos sin terminar, en
      /VERYSILENT). PostMessage encola el aviso y no bloquea. }
    PostMessage(HWND_BROADCAST, CliWM_SETTINGCHANGE, 0, 0);
  end;
end;

procedure InitializeWizard();
begin
  ModernInitialize;
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  ModernPageChanged(CurPageID);
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := ModernNextButtonClick(CurPageID);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
    AddCliToUserPath();
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RemoveCliFromUserPath();
end;

[Code]
procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  ModernCancelButtonClick(CurPageID, Cancel, Confirm);
end;
