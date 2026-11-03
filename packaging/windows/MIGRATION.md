# Migración del instalador de Windows: NSIS → Inno Setup (Biglex Modern 2.0)

**Proyecto:** Prisma Upscaler · **Rama:** `preview` · **Alcance:** solo Windows.

Este documento describe el estado de la migración, cómo se coexiste con el
instalador NSIS anterior y cómo comprobar que no quedan dos instalaciones.

---

## 1. Qué cambió

| | Antes (NSIS) | Ahora (Inno Setup) |
| --- | --- | --- |
| Escritorio | `desktop/src-tauri/tauri.conf.json` → bundle `nsis` de Tauri | `packaging\windows\setup.iss` |
| CLI | `scripts\installer\cli-installer.nsi` | `packaging\windows\setup-cli.iss` (**migrado**) |
| Plantilla visual | UI de Tauri/NSIS | Biglex Modern 2.0 (entrada → progreso → éxito) |
| Compilador | `makensis.exe` (Tauri / NSIS) | `ISCC.exe` (Inno Setup 6.7.3) |
| Script de build | `scripts\release\build-release.ps1` (NSIS) | `packaging\windows\build-installer.ps1` |

`desktop/src-tauri/tauri.conf.json` ya no genera bundle de Windows: `bundle.active`
queda en `false` y el ejecutable se compila con `tauri build --no-bundle`. Los
bundles de macOS/Linux no se tocan (ya estaban sin destino válido porque
`bundle.targets` era `["nsis"]`).

---

## 2. Identidad de los instaladores

| | Escritorio | CLI |
| --- | --- | --- |
| `AppId` (Inno) | `Biglex.PrismaUpscaler.Desktop` | `Biglex.PrismaUpscaler.Cli` |
| Nombre | Prisma Upscaler | Prisma Upscaler CLI |
| Carpeta de instalación | `%LOCALAPPDATA%\Prisma Upscaler` | `%LOCALAPPDATA%\Programs\PrismaUpscalerCLI` |
| Ejecutable | `prisma-upscaler-desktop.exe` | `prisma-upscaler-cli.exe` (+ alias `upscale.exe`) |
| Clave de desinstalación | `HKCU\...\Uninstall\Biglex.PrismaUpscaler.Desktop_is1` | `HKCU\...\Uninstall\Biglex.PrismaUpscaler.Cli_is1` |
| Archivo | `release\Prisma_Upscaler_<version>-setup.exe` | `release\Prisma_Upscaler_CLI_<version>-setup.exe` |

Los dos `AppId` son **propios y distintos**: el instalador del CLI se puede
instalar, actualizar y desinstalar sin tocar el del escritorio.

El `AppId` del escritorio coincide con la carpeta que usaba el NSIS de Tauri
(`%LOCALAPPDATA%\Prisma Upscaler`), de modo que **no hay dos copias de la
aplicación** ni accesos directos apuntando a rutas distintas.

---

## 3. Desinstalar el NSIS anterior (conservando datos)

El instalador nuevo **no borra** la instalación NSIS previa ni sus datos. Si el
usuario ya tenía la versión NSIS instalada, se deja así a propósito: la
desinstalación del NSIS es un paso opcional y explícito.

### 3.1 Qué dejó el NSIS de Tauri (escritorio)

| Elemento | Ruta / clave |
| --- | --- |
| Carpeta de instalación | `%LOCALAPPDATA%\Prisma Upscaler` |
| Ejecutable | `%LOCALAPPDATA%\Prisma Upscaler\prisma-upscaler-desktop.exe` |
| Desinstalador | `%LOCALAPPDATA%\Prisma Upscaler\uninstall.exe` |
| Clave de desinstalación | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Prisma Upscaler` |
| Acceso directo (Inicio) | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Prisma Upscaler.lnk` |
| Acceso directo (Escritorio) | `%USERPROFILE%\Desktop\Prisma Upscaler.lnk` |

### 3.2 Procedimiento recommended

1. Cerrar Prisma Upscaler (Procesos > *Prisma Upscaler*).
2. Ejecutar `%LOCALAPPDATA%\Prisma Upscaler\uninstall.exe` **después** de
   instalar la versión Inno. El desinstalador de NSIS solo borra los archivos
   que él mismo instaló; el desinstalador de Inno (`unins000.exe`) no está en su
   lista, así que sobrevive.
3. Si ya se desinstaló el NSIS **antes** de instalar Inno, la carpeta
   `%LOCALAPPDATA%\Prisma Upscaler` simplemente se reutiliza: Inno escribe
   encima y el desinstalador queda limpio.

> El desinstalador de Inno **no** borra `uninstall.exe` (NSIS) ni la clave
> `Uninstall\Prisma Upscaler`. Es intencional: no se tocan instalaciones
> previas. La clave residual se puede eliminar a mano en *Configuración >
> Aplicaciones* (ver 3.4).

### 3.3 Qué dejó el NSIS del CLI

| Elemento | Ruta / clave |
| --- | --- |
| Carpeta de instalación | `%LOCALAPPDATA%\Programs\PrismaUpscalerCLI` |
| Ejecutables | `prisma-upscaler-cli.exe`, `upscale.exe` |
| Desinstalador | `%LOCALAPPDATA%\Programs\PrismaUpscalerCLI\uninstall-cli.exe` |
| Clave de desinstalación | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\PrismaUpscalerCLI` |
| PATH del usuario | `HKCU\Environment\Path` (se añade la carpeta de instalación) |

El instalador Inno del CLI reproduce ese comportamiento: añade la carpeta al
`Path` de `HKCU\Environment` tras instalar y la quita al desinstalar, avisa a
Windows con `WM_SETTINGCHANGE` y **no requiere elevación**.

El aviso se envía con `PostMessage`, **no** con `SendMessage`. `SendMessage` contra
`HWND_BROADCAST` es síncrono: espera a que respondan todas las ventanas de primer nivel
del escritorio y, si alguna no responde, el instalador se queda colgado indefinidamente.
Pasó en la instalación limpia del 22-10-2026: el setup del CLI se quedó 32 minutos sin
terminar en `/VERYSILENT`, con los archivos, la clave de desinstalación y la entrada del
PATH ya escritos y el log de Inno con 0 bytes (el búfer sin volcar). `PostMessage` encola
el aviso y no bloquea: la misma instalación recompilada termina en 2 segundos.

### 3.4 Cómo comprobar que no quedan dos instalaciones

```powershell
# 1) Entradas en "Aplicaciones y características" de esta app
Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' |
  Where-Object { $_.PSChildName -match 'Prisma' } |
  ForEach-Object {
    $p = Get-ItemProperty $_.PSPath
    "{0}  ->  {1}" -f $p.DisplayName, $p.InstallLocation
  }

# 2) Carpetas de instalacion en disco
Get-ChildItem "$env:LOCALAPPDATA\Prisma Upscaler",
              "$env:LOCALAPPDATA\Programs\PrismaUpscalerCLI" -ErrorAction SilentlyContinue

# 3) Procesos de la app
Get-Process | Where-Object { $_.Path -match 'Prisma' }
```

**Instalación única esperada** (escritorio): una entrada de desinstalación de
Inno (`Biglex.PrismaUpscaler.Desktop_is1`) y, si el NSIS no se ha desinstalado
todavía, la entrada residual `Prisma Upscaler`. Ambos apuntan a la **misma**
carpeta `%LOCALAPPDATA%\Prisma Upscaler`, así que hay una sola copia del
ejecutable, no dos.

Para dejar solo la entrada de Inno:

1. Instalar la versión Inno.
2. Ejecutar `%LOCALAPPDATA%\Prisma Upscaler\uninstall.exe` (NSIS) para quitar
   su entrada.
3. Si la entrada `Uninstall\Prisma Upscaler` persiste vacía, se borra a mano:

```powershell
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Prisma Upscaler' -Recurse
```

### 3.5 Accesos directos

El NSIS de Tauri y el instalador de Inno crean **los mismos** accesos directos
(con el mismo nombre):

- `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Prisma Upscaler.lnk`
- `%USERPROFILE%\Desktop\Prisma Upscaler.lnk`

Al instalar Inno, sus accesos directos **sustituyen** a los del NSIS (mismo
nombre). Al desinstalar Inno, esos accesos directos se borran, y los del NSIS
no se recrean: si se quiere recuperarlos, hay que reinstalar la versión NSIS o
volver a crear el acceso directo a mano. El resto de la instalación NSIS
(ejecutable y `uninstall.exe`) **no** se toca.

### 3.6 Estado verificado en esta máquina (21-10-2026)

Después de instalar con Inno sobre una instalación NSIS previa:

```
%LOCALAPPDATA%\Prisma Upscaler\
  prisma-upscaler-desktop.exe   (payload de Inno)
  unins000.exe / unins000.dat   (desinstalador de Inno)
  uninstall.exe                 (desinstalador del NSIS, INTACTO)
```

Claves en `HKCU\...\Uninstall`:

```
Biglex.PrismaUpscaler.Desktop_is1   ->  %LOCALAPPDATA%\Prisma Upscaler\   (Inno)
Prisma Upscaler                      ->  %LOCALAPPDATA%\Prisma Upscaler    (NSIS, residual)
```

Tras desinstalar Inno (verificado): se borran el ejecutable y `unins000.*`, se
elimina la clave `Biglex.PrismaUpscaler.Desktop_is1` y **se conservan**
`uninstall.exe` (NSIS), la clave `Prisma Upscaler` (NSIS) y todos los datos de
usuario.

**Instalación única esperada** (CLI): una sola entrada,
`Biglex.PrismaUpscaler.Cli_is1`. El NSIS del CLI se puede desinstalar igual
que antes con `%LOCALAPPDATA%\Programs\PrismaUpscalerCLI\uninstall-cli.exe`.

---

## 4. Datos del usuario que nunca se tocan

Ninguna de las dos desinstalaciones (Inno) borra datos de usuario:

| Dato | Ubicación |
| --- | --- |
| Perfil de WebView2 / runtime de la app | `%LOCALAPPDATA%\com.biglexj.prisma-upscaler` |
| Motores y modelos NCNN | `%LOCALAPPDATA%\PrismaUpscaler\engine` (o `%PRISMA_ENGINE_DIR%`) |
| Salidas de imagen del usuario | carpeta que elija el usuario |

El motor se puede descargar aparte con `scripts\setup-local-engine.ps1`.

---

## 5. winget

**No existe manifiesto winget de Prisma Upscaler.** En `winget list` la app solo
aparece con origen `ARP\User\X64\Prisma Upscaler`, es decir, detectada por su
propia clave de desinstalación del registro, no por un manifiesto publicado.
Por tanto **no hay nada que cambiar de tipo de manifiesto** (de `installer`/
`exe` a `inno`) en esta migración.

Si en el futuro se publica un manifiesto winget:

- `InstallerType` debe ser `inno` (no `nullsoft`/NSIS).
- `UpgradeBehavior: install` es lo correcto: Inno actualiza en sitio porque el
  `AppId` es estable.
- El instalador se referencia por URL, no por hash local.

---

## 6. WebView2

El NSIS de Tauri instalaba el runtime de WebView2 si faltaba. Inno no lo
empaqueta, así que `setup.iss` comprueba el runtime en
`HKLM\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}`
y, si no está, descarga el bootstrapper oficial de Microsoft y lo instala en
silencio (`/silent /install`). Si la descarga falla, se muestra un aviso con el
enlace oficial.

---

## 7. Compilar

```powershell
# Instalador de escritorio + instalador del CLI
pwsh -File packaging\windows\build-installer.ps1

# Solo recompilar los instaladores con los binarios ya compilados
pwsh -File packaging\windows\build-installer.ps1 -SkipBuild
```

El script:

1. Regenera `version.iss` y `version-cli.iss` con la versión real
   (`desktop\package.json`).
2. Compila la app con `bun run tauri build --no-bundle` y el CLI con
   `cargo build --release -p prisma-upscaler-cli`.
3. Prepara el staging en `temp\inno-stage` (`app\` y `cli\`).
4. Invoca `ISCC.exe` y deja los `.exe` en `release\`.
5. Verifica con `git check-ignore -v` que todo lo de `packaging\windows\` queda
   versionado (`release\` y `temp\` sí están ignorados: son salida de build).

El flujo oficial de release (`scripts\release\build-release.ps1`) y
`scripts\build-desktop.ps1` ya llaman a este script, de modo que los cuatro
artefactos oficiales se generan igual que antes, pero con Inno Setup.

### Nota sobre la ruta del script de release

La regla `release/` de `.gitignore` (línea 26) ignora **cualquier** carpeta
llamada `release`, incluida `scripts\release\`. Por eso
`scripts\release\build-release.ps1` y `scripts\release\ReleaseTools.ps1` **no
están versionados** (es una situación previa de este repo, no de esta
migración).

Por esa razón la integración **versionada** del empaquetado Inno está en:

| Ruta | Estado en git | Función |
| --- | --- | --- |
| `packaging\windows\build-installer.ps1` | versionado (nuevo) | Build autoritativo de los dos instaladores |
| `scripts\build-desktop.ps1` | versionado (modificado) | Punto de integración que llama al build de Inno |
| `desktop\src-tauri\tauri.conf.json` | versionado (modificado) | `bundle.active: false`: Tauri ya no empaqueta en Windows |
| `scripts\release\build-release.ps1` | **ignorado por git** | Actualizado en local, pero el cambio no viaja con el repo |

`build-installer.ps1` verifica en cada ejecución, con `git check-ignore -v`,
que ninguna de sus rutas de integración caiga en una zona ignorada.

---

## 8. Detalles de implementación que difieren del NSIS

| Tema | NSIS (antes) | Inno Setup (ahora) |
| --- | --- | --- |
| Lanzar la app al terminar | Tauri lo hacía con su propio mecanismo | `[Run]` con `shellexec` + `waituntilidle` y `WorkingDir: {app}` |
| WebView2 | Tauri lo descargaba al instalar | `setup.iss` lo comprueba en el registro y, si falta, descarga el bootstrapper oficial de Microsoft y lo instala en silencio |
| Accesos directos | Menú Inicio + Escritorio | Menú Inicio + Escritorio (mismos nombres) |
| PATH del CLI | NSIS modificaba `HKCU\Environment\Path` | `setup-cli.iss` hace lo mismo al instalar y lo revierte al desinstalar |

### Nota sobre el lanzamiento automático de la app

En la máquina de validación (varios agentes instalando en paralelo a la vez) el
proceso lanzado desde la casilla «Ejecutar Prisma Upscaler» de la pantalla de
éxito **no siempre abre la ventana**: el proceso se queda esperando y termina
sin ventana. La app **sí** abre con normalidad cuando se lanza desde la ruta
instalada o desde el acceso directo del Menú Inicio (verificado con captura).
No es un problema del empaquetado: el binario arranca bien con cualquiera de
los dos mecanismos, y en la máquina había 19 procesos `msedgewebview2`
concurrentes de otras aplicaciones.

---

## 9. Validación física realizada (21-10-2026)

Capturas en `packaging\windows\capturas\`:

| Captura | Qué demuestra |
| --- | --- |
| `01-entrada-oscuro.png` | Pantalla de entrada en tema oscuro, icono centrado en su recuadro de 64×64 |
| `02-entrada-claro.png` | La misma pantalla en tema claro (tema automático de Windows) |
| `03-selector-carpeta.png` | El selector de carpeta abriéndose de verdad |
| `04-progreso-nativo.png` | Pantalla nativa de progreso ("Instalando", barra de avance) |
| `05-exito-nativo.png` | Pantalla nativa de éxito con el foco en "Finalizar" |
| `06-app-abierta.png` | La aplicación instalada, abierta y funcionando |
| `07-nombre-largo.png` | Compilación de prueba con un nombre de aplicación largo |

Comprobado físicamente en esta máquina:

- El recorrido `Tab` / `Shift+Tab` va ruta → carpeta → instalar → ruta, y el
  foco es real (se lee con `GetGUIThreadInfo`).
- `Enter` y `Espacio` sobre la carpeta abren el selector; `Esc` lo cierra y
  devuelve el foco al botón.
- El campo de ruta es editable con teclado real (`SendInput`): se reemplazó el
  texto por `C:\Users\biglexj\AppData\Local\PrismaUpscaler-QA` y se instaló
  ahí.
- `Enter` en el campo de ruta instala; en la pantalla de éxito el foco queda en
  "Finalizar" y `Enter` **cierra el instalador** sin tabular antes (registrado
  con un sonificador de foco a 60 ms).
- Instalación por usuario, sin elevación, en la misma carpeta que el NSIS.
- Reinstalación con el mismo `AppId`: el log de Inno indica
  *"Will append to existing uninstall log"*, es decir, actualiza en sitio; no
  hay dos instalaciones.
- Desinstalación limpia: se borran el ejecutable y `unins000.*`, y **se
  conservan** `uninstall.exe` (NSIS), la clave NSIS y los datos de usuario.

## 10. Pendientes

- **Escala 125 %, 150 % y 200 %**: pendiente. La máquina está al 100 % (96 DPI)
  y cambiar la escala exige reiniciar sesión. El código escala con
  `ScaleX`/`ScaleY`, pero eso no prueba esos casos físicamente.
- **Nombres largos**: comprobado con una compilación de prueba
  (`07-nombre-largo.png`). La descripción pasa a dos líneas y el texto del
  botón se auto-ajusta para caber. **Observación heredada de la plantilla
  compartida**: el nombre de la aplicación en la cabecera se recorta a los
  310 px de su caja ("Prisma Upscaler Edición Profesional de IA para Fot…");
  no afecta al nombre real ("Prisma Upscaler"), pero conviene corregirlo en la
  plantilla para las apps con nombres largos.
- Publicación del manifiesto winget (no existe hoy).
- `scripts\installer\cli-installer.nsi` se conserva en el repo como
  referencia histórica del NSIS; el flujo oficial ya no lo usa.
