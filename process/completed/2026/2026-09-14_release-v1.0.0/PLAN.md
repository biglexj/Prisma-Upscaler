# Plan — Lanzamiento Oficial Prisma Upscaler v1.0.0

## 1. Contexto & Objetivo
Preparar y empaquetar el primer lanzamiento mayor oficial (**v1.0.0**) de **Prisma Upscaler**.
El release incorpora soluciones críticas de procesamiento neuronal, optimización de flujos de trabajo con portapapeles y centralización de empaquetado en Windows.

## 2. Alcance
1. **Remuestreo Lanczos3 en escalas 2x y 3x**: Ejecución nativa en 4x sobre motor NCNN Vulkan con downscaling de alta fidelidad, solventando el bug de división por mosaicos.
2. **Portapapeles Bidireccional**:
   - Pegado con `Ctrl+V` con almacenamiento automático en `%TEMP%\prisma_upscaler` y salida predeterminada a `Pictures\Prisma Upscaler`.
   - Copiado con `Ctrl+C` y botón dedicado en barra de herramientas con formato `image/png` universal.
3. **Distribución y Empaquetado**:
   - Automatización de `build:app` y `build:desktop` para sincronizar ejecutables e instalador NSIS directamente en `release/`.
   - Limpieza de referencias obsoletas a directorios eliminados.
4. **Sincronización SemVer**:
   - Elevación formal de versiones en `Cargo.toml`, `tauri.conf.json`, `package.json`, `api.ts` y `types.ts` a `1.0.0`.
   - Documentación actualizada en `README.md`, `ROADMAP.md`, `RELEASE_NOTES.md` y `RELEASE_MESSAGE.md`.
