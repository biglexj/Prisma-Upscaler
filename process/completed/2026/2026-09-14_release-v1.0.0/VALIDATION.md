# Validación — Lanzamiento Oficial Prisma Upscaler v1.0.0

## Criterios de Aceptación
1. **Inmutabilidad SemVer**: La versión remota no tiene conflicto de tags en GitHub (`v1.0.0` está disponible).
2. **Consistencia de Versión**: Todos los manifiestos (`Cargo.toml`, `package.json`, `tauri.conf.json`, `types.ts`, `api.ts`) reportan `1.0.0`.
3. **Compilación Limpia**: TypeScript compila sin errores (`0` errores en `tsc`).
4. **Artefactos en `release/`**: Los binarios `.exe` y el instalador NSIS se ubican en `release/`.
5. **Notas Sanitizadas**: `RELEASE_NOTES.md` y `RELEASE_MESSAGE.md` se encuentran 100% libres de rutas locales y listos para publicación.
