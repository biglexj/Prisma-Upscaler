; ============================================================================
; identity.iss - Prisma Upscaler (aplicacion de escritorio, Tauri v2)
; ----------------------------------------------------------------------------
; Datos reales de la app. MyAppId debe permanecer estable entre versiones:
; es la clave con la que Inno Setup reconoce la instalacion anterior y la
; actualiza en el sitio, sin crear una instalacion paralela.
;
; Este archivo lo regenera/usa packaging\windows\build-installer.ps1.
; Las definiciones siguen el patron "#ifndef" de la plantilla compartida para
; que puedan sobrescribirse con /D en la linea de comandos.
; ============================================================================
#ifndef MyAppName
  #define MyAppName "Prisma Upscaler"
#endif
#ifndef MyAppId
  #define MyAppId "Biglex.PrismaUpscaler.Desktop"
#endif
#ifndef MyAppDirectory
  #define MyAppDirectory "Prisma-Upscaler"
#endif
#ifndef MyAppExe
  #define MyAppExe "prisma-upscaler-desktop.exe"
#endif
#ifndef MyAppIcon
  #define MyAppIcon "icon.ico"
#endif
#ifndef MyAppTheme
  #define MyAppTheme "dynamic"
#endif
; Carpeta de instalacion por defecto. Es la MISMA que usaba el instalador
; NSIS de Tauri (%LOCALAPPDATA%\Prisma Upscaler) para no dejar dos copias de
; la aplicacion en paralelo. Ver packaging\windows\MIGRATION.md.
#ifndef MyAppDefaultDir
  #define MyAppDefaultDir "{localappdata}\Prisma Upscaler"
#endif
; Prefijo del archivo de instalador generado: <prefijo>_<version>-setup.exe
#ifndef MyAppSetupBaseName
  #define MyAppSetupBaseName "Prisma_Upscaler"
#endif
; Carpeta de salida por defecto (repo\release). El script de build la sobrescribe
; con /O y deja el .exe final en release\.
#ifndef MyAppOutputDir
  #define MyAppOutputDir "..\..\release"
#endif

#ifndef MyAppSubtitle
  #define MyAppSubtitle "Más detalle para tus imágenes."
#endif
