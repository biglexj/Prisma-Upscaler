# Plan — Lanzamiento Oficial Prisma Upscaler v1.0.1

## 1. Objetivo
Preparar, validar y publicar el lanzamiento oficial de **Prisma Upscaler v1.0.1**, incorporando soporte universal de factores de escala 2x y 3x con remuestreo Lanczos3, catálogo opcional comunitario con enlaces y descarga bajo demanda, ordenamiento canónico de los 5 modelos principales del sistema, instalación limpia y aislamiento estricto del distintivo DEV.

## 2. Alcance
- Elevación coordinada de versiones a `1.0.1` en manifiestos y tipos.
- Sanitización de `RELEASE_NOTES.md` y actualización de `RELEASE_MESSAGE.md`.
- Generación y verificación de los 4 artefactos oficiales en `release/`.
- Cálculo de sumas SHA-256.
- Registro inmutable en Git y publicación en GitHub Releases.

## 3. Criterios de Aceptación
- Cero errores de TypeScript (`bun run --cwd desktop check`).
- Compilación limpia de Rust (`cargo check --workspace`).
- Build exitoso de instalador NSIS y portables.
- Tag `v1.0.1` registrado en remoto sin sobreescrituras ni `-f`.
