; ============================================================================
; setup.iss - Instalador de Windows de Prisma Upscaler (escritorio, Tauri v2)
; ----------------------------------------------------------------------------
; Plantilla compartida: Biglex Modern 2.0
;   D:\Proyectos\biglexj\Scripts\tools\inno\BiglexModern.iss
; Copia autocontenida: BiglexModernUI.iss, identity.iss y version.iss viven
; junto a este archivo. No se referencia ninguna ruta de la carpeta compartida.
;
; Payload: la carpeta "app\" que prepara packaging\windows\build-installer.ps1
; con el ejecutable compilado por Tauri (bun run tauri build --no-bundle).
;
; Compilar a mano (deja el .exe en ..\..\release):
;   & "D:\Proyectos\biglexj\Scripts\tools\InnoSetup\ISCC.exe" setup.iss
; ============================================================================

#include "version.iss"
#include "identity.iss"

[Setup]
; --- IDENTIDAD DE ACTUALIZACION: unica y estable por app -------------------
; Mantenerla para que una version nueva actualice la anterior y no cree una
; instalacion paralela. (Migracion desde NSIS de Tauri: ver MIGRATION.md)
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher=Biglex
AppPublisherURL=https://biglexj.com
AppSupportURL=https://biglexj.com
DefaultDirName={#MyAppDefaultDir}
DefaultGroupName={#MyAppName}
; --- Pantallas: solo la nuestra + progreso + exito --------------------------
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
; --- Identidad visual moderna + tema claro/oscuro automatico (IS 6.6+) ---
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
; --- Instalacion por usuario (sin privilegios de administrador) -------------
; PrivilegesRequiredOverridesAllowed se deja vacio a proposito: abrir el
; dialogo "Seleccion del Modo de Instalacion" anade una pantalla extra.
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; --- Comportamiento --------------------------------------------------------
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
spanish.WebView2Missing=No se pudo instalar automáticamente el runtime de WebView2, que es necesario para ejecutar {#MyAppName}. Descárgalo desde https://go.microsoft.com/fwlink/p/?LinkId=2124703 e instálalo antes de abrir la aplicación.

[Files]
; Extraído explícitamente por la UI; al principio para evitar descomprimir payload solid.
Source: "{#MyAppIcon}"; Flags: dontcopy
; Payload real de la distribucion, preparado por build-installer.ps1.
Source: "app\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
; Se conservan los accesos directos que creaba el instalador NSIS de Tauri.
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"
Name: "{userdesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExe}"

[Run]
; Ejecución directa del EXE sin depender de asociaciones del shell.
; Directorio de trabajo explícito para resolver recursos locales.
; Lanza la app via el shell del escritorio: heredar el contexto del instalador
; hace que el proceso falle con 0xc00004bc. explorer.exe vive en {win}, no en {sys}.
Filename: "{win}\explorer.exe"; Parameters: """{app}\{#MyAppExe}"""; WorkingDir: "{app}"; Description: "{cm:RunApp}"; Flags: postinstall nowait skipifsilent

; Si ya hay eventos en la app, integrar estas llamadas sin borrar sus hooks.
#include "BiglexModernUI.iss"

[Code]
const
  WebView2ClientGuid = '{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';
  WebView2SetupUrl = 'https://go.microsoft.com/fwlink/p/?LinkId=2124703';

{ El runtime de WebView2 lo instalaba el NSIS de Tauri al instalar. Inno no
  empaqueta ese runtime, asi que se comprueba y se instala en silencio. }
function WebView2RuntimePresent(): Boolean;
var
  Version: String;
begin
  Result :=
    (RegQueryStringValue(HKEY_LOCAL_MACHINE,
      'SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\' + WebView2ClientGuid,
      'pv', Version) and (Version <> '')) or
    (RegQueryStringValue(HKEY_LOCAL_MACHINE,
      'SOFTWARE\Microsoft\EdgeUpdate\Clients\' + WebView2ClientGuid,
      'pv', Version) and (Version <> ''));
end;

procedure EnsureWebView2Runtime();
var
  SetupFile: String;
  Downloaded: Int64;
  ResultCode: Integer;
begin
  if WebView2RuntimePresent() then Exit;
  SetupFile := ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe');
  Downloaded := 0;
  try
    Downloaded := DownloadTemporaryFile(WebView2SetupUrl,
      'MicrosoftEdgeWebview2Setup.exe', '', nil);
  except
    Downloaded := 0;
  end;
  if (Downloaded <= 0) or not FileExists(SetupFile) then
  begin
    MsgBox(CustomMessage('WebView2Missing'), mbError, MB_OK);
    Exit;
  end;
  if not Exec(SetupFile, '/silent /install', '', SW_HIDE,
    ewWaitUntilTerminated, ResultCode) then
    MsgBox(CustomMessage('WebView2Missing'), mbError, MB_OK);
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
    EnsureWebView2Runtime();
end;

[Code]
procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);
begin
  ModernCancelButtonClick(CurPageID, Cancel, Confirm);
end;
