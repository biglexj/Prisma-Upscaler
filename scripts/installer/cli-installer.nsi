; ==============================================================================
; cli-installer.nsi — Instalador ligero para Prisma Upscaler CLI (Windows x64)
; Autor: biglexj (2026) - Licencia MIT
; ------------------------------------------------------------------------------
; DEPRECADO: el instalador oficial del CLI ya no es este script NSIS.
; El flujo de release usa Inno Setup (plantilla Biglex Modern 2.0):
;     packaging\windows\setup-cli.iss
;     packaging\windows\build-installer.ps1
; Este archivo se conserva como referencia histórica del comportamiento
; (registro en el PATH del usuario, alias "upscale.exe") y para poder generar
; un instalador NSIS antiguo si fuera necesario. NO lo usa ningún script.
; Ver packaging\windows\MIGRATION.md.
; ==============================================================================

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WinMessages.nsh"

!ifndef VERSION
  !define VERSION "1.0.2"
!endif

!ifndef OUTFILE
  !define OUTFILE "Prisma_Upscaler_CLI_${VERSION}_x64-setup.exe"
!endif

!ifndef CLISOURCE
  !define CLISOURCE "..\..\target\release"
!endif

Name "Prisma Upscaler CLI"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\PrismaUpscalerCLI"
RequestExecutionLevel user
SetCompressor /SOLID lzma

; ── Icono y UI ──
!define MUI_ICON "..\..\desktop\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\..\desktop\src-tauri\icons\icon.ico"

!define MUI_ABORTWARNING
!define MUI_HEADERIMAGE
!define MUI_WELCOMEPAGE_TITLE "Instalación de Prisma Upscaler CLI v${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Este instalador configurará los ejecutables 'upscale.exe' y 'prisma-upscaler-cli.exe' en tu carpeta de usuario y los registrará automáticamente en el PATH de Windows.$\r$\n$\r$\nNo requiere permisos de administrador."

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "¡Prisma Upscaler CLI Instalado!"
!define MUI_FINISHPAGE_TEXT "Se ha agregado Prisma Upscaler CLI a tu PATH de Windows exitosamente.$\r$\n$\r$\nPuedes abrir cualquier terminal (PowerShell, CMD) y ejecutar:$\r$\n  > upscale --help$\r$\n  > prisma-upscaler-cli --help"
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "Spanish"

; ── Sección de Instalación ──
Section "Prisma Upscaler CLI" SecCLI
  SetOutPath "$INSTDIR"
  
  ; Copiar binarios
  File "${CLISOURCE}\prisma-upscaler-cli.exe"
  File "${CLISOURCE}\upscale.exe"
  
  ; Crear desinstalador
  WriteUninstaller "$INSTDIR\uninstall-cli.exe"
  
  ; Agregar al PATH de usuario en HKCU\Environment
  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} $0 == ""
    WriteRegExpandStr HKCU "Environment" "Path" "$INSTDIR"
  ${Else}
    ; Comprobar si ya existe en la cadena
    Push $0
    Push "$INSTDIR"
    Call StrStr
    Pop $1
    ${If} $1 == ""
      WriteRegExpandStr HKCU "Environment" "Path" "$0;$INSTDIR"
    ${EndIf}
  ${EndIf}
  
  ; Notificar a Windows del cambio de entorno
  SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=3000

  ; Registro en Programas y Características (Panel de Control / Configuración de Windows)
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "DisplayName" "Prisma Upscaler CLI"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "Publisher" "biglexj"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "UninstallString" '"$INSTDIR\uninstall-cli.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "DisplayIcon" '"$INSTDIR\prisma-upscaler-cli.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI" "NoRepair" 1
SectionEnd

; ── Función Auxiliar StrStr ──
Function StrStr
  Exch $R1 ; cadena buscada
  Exch
  Exch $R2 ; cadena completa
  Push $R3
  Push $R4
  Push $R5
  StrLen $R3 $R1
  StrLen $R4 $R2
  StrCpy $R5 0
  loop:
    StrCpy $R0 $R2 $R3 $R5
    StrCmp $R0 $R1 done
    IntOp $R5 $R5 + 1
    IntCmp $R5 $R4 done done loop
  done:
  StrCpy $R1 $R2 "" $R5
  Pop $R5
  Pop $R4
  Pop $R3
  Pop $R2
  Exch $R1
FunctionEnd

; ── Sección de Desinstalación ──
Section "Uninstall"
  Delete "$INSTDIR\prisma-upscaler-cli.exe"
  Delete "$INSTDIR\upscale.exe"
  Delete "$INSTDIR\uninstall-cli.exe"
  RMDir "$INSTDIR"
  
  ; Quitar del PATH de usuario
  ReadRegStr $0 HKCU "Environment" "Path"
  ${If} $0 != ""
    ; Invocar PowerShell rápido para limpiar la entrada exacta de la variable
    ExecWait 'powershell.exe -NoProfile -Command "$$p = [Environment]::GetEnvironmentVariable(\"Path\", \"User\"); if ($$p -like \"*$INSTDIR*\") { $$clean = ($$p.Split(\";\") | Where-Object { $$_ -and $$_ -ne \"$INSTDIR\" }) -join \";\"; [Environment]::SetEnvironmentVariable(\"Path\", $$clean, \"User\") }"'
    SendMessage ${HWND_BROADCAST} ${WM_SETTINGCHANGE} 0 "STR:Environment" /TIMEOUT=3000
  ${EndIf}

  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI"
SectionEnd
