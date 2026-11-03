# Plan — Lanzamiento Oficial Prisma Upscaler v1.0.2

Consolidar la versión `1.0.2` (mota ya implementada) sin ampliar el alcance
funcional: alinear manifiestos, metadatos del ejecutable, nombres de
instaladores, README, hoja de ruta, notas y mensaje de lanzamiento, y dejar
los artefactos de distribución con sus sumas de verificación listas.

## Alcance

1. **Auditoría de versión publicada**: confirmar en GitHub Releases qué versiones
   están publicadas y decidir si `1.0.2` se conserva o si el parche avanza.
2. **Alineación de manifiestos y metadatos**: `package.json` (raíz y
   `desktop/`), `Cargo.toml` (`cli/`, `server/`, `processing/`,
   `desktop/src-tauri/`), `tauri.conf.json`, `types.ts` (`APP_VERSION`),
   `packaging/windows/version*.iss` y el NSIS histórico del CLI.
3. **Nombres de instaladores y paquetes**: verificar que los 4 artefactos
   oficiales de `release/` y `SHA256SUMS.txt` coinciden con los nombres
   citados en el mensaje de lanzamiento y en el actualizador.
4. **Documentación**: `README.md` (título y badge), `ROADMAP.md` (registro de
   la versión completada), `RELEASE_NOTES.md` (fecha de la sección) y
   `RELEASE_MESSAGE.md` (etiquetas de formato y listado de artefactos).
5. **Empaquetado**: revisar el flujo oficial (`build-release.ps1` →
   `packaging\windows\build-installer.ps1` → Inno Setup) y sus invariantes;
   no recompilar si no hay un artefacto en construcción.
6. **Checksums**: generar `SHA256SUMS.txt` únicamente para los 4 artefactos
   previstos para publicación, una vez terminado el empaquetado.

## Restricciones aplicadas

- Sin nuevas funcionalidades ni cambios de comportamiento.
- Sin publicación: nada de commits, tags, `push` ni `gh release create`.
- Sin ejecutar scripts con efectos de publicación secundaria
  (solo modo local `-LocalOnly`).
- Sin eliminar artefactos históricos ni archivos ajenos a la entrega.
