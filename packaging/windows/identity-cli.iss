; ============================================================================
; identity-cli.iss - Prisma Upscaler CLI (instalador separado)
; ----------------------------------------------------------------------------
; Instalador independiente del escritorio: su propio AppId y su propia
; carpeta de instalacion, de modo que ambos conviven sin interferir.
;
; AppId: Biglex.PrismaUpscaler.Cli
; Carpeta: %LOCALAPPDATA%\Programs\PrismaUpscalerCLI (la misma que usaba el
; instalador NSIS del CLI, para no dejar dos instalaciones del CLI).
; ============================================================================
#ifndef MyAppName
  #define MyAppName "Prisma Upscaler CLI"
#endif
#ifndef MyAppId
  #define MyAppId "Biglex.PrismaUpscaler.Cli"
#endif
#ifndef MyAppDirectory
  #define MyAppDirectory "Prisma-Upscaler-CLI"
#endif
#ifndef MyAppExe
  #define MyAppExe "prisma-upscaler-cli.exe"
#endif
#ifndef MyAppIcon
  #define MyAppIcon "icon.ico"
#endif
#ifndef MyAppTheme
  #define MyAppTheme "dynamic"
#endif
#ifndef MyAppDefaultDir
  #define MyAppDefaultDir "{localappdata}\Programs\PrismaUpscalerCLI"
#endif
#ifndef MyAppSetupBaseName
  #define MyAppSetupBaseName "Prisma_Upscaler_CLI"
#endif
#ifndef MyAppOutputDir
  #define MyAppOutputDir "..\..\release"
#endif
