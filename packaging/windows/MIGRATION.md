# Empaquetado de Prisma Upscaler para Windows

La aplicación 2.0 se compila desde `src/` con GPUI. Inno Setup instala `prisma-upscaler-desktop.exe` y conserva el AppId, el directorio heredado y los accesos directos. La instalación de GPUI prescinde de WebView2. La rama `v-tauri` y la etiqueta `v1.0.2` conservan la generación anterior.

## Distribución local

`mise release` compila la workspace Rust con el lockfile y pasa los binarios a `build-installer.ps1`. La versión proviene de `Cargo.toml`. Inno Setup usa la plantilla Biglex Modern y los recursos oficiales preparados en el staging de `temp/`.

En `release/` quedan los instaladores de escritorio y CLI, junto con `SHA256SUMS.txt`. El instalador del escritorio conserva la ejecución vía Explorer al terminar, y el de CLI registra `upscale` en el PATH del usuario.

Si ya compilaste la misma versión, `mise release -SkipBuild` reutiliza los binarios. El instalador verifica que estén al día con respecto a las fuentes. `mise publish --check` comprueba los requisitos para publicar sin publicar artefactos.

## Canal de actualizaciones

Cuando exista una URL HTTPS pública para el instalador firmado o aprobado para distribuir, `mise release -InstallerUrl <URL>` genera también `windows-x64.json` con la versión, el tamaño y el SHA-256 del ejecutable empaquetado. El manifiesto se sirve desde `/desarrollo/prisma-upscaler/updates/windows-x64.json` en la ficha oficial, o desde la URL fijada al compilar con `PRISMA_UPDATE_MANIFEST_URL`. La descarga reanudable requiere rangos HTTP y un ETag fuerte. La ficha oficial sigue siendo la fuente secundaria para comparar versiones.
