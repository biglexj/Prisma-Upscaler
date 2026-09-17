# Validación — Lanzamiento Oficial Prisma Upscaler v1.0.1

## Criterios de Calidad y Validación
1. **Inmutabilidad SemVer**: La versión `v1.0.0` está publicada en remoto; `v1.0.1` es la siguiente versión válida bajo versionado de parche.
2. **Consistencia de Manifiestos**: Todos los archivos de configuración (`package.json`, `Cargo.toml`, `tauri.conf.json`, `types.ts`, `api.ts`) declaran unívocamente `1.0.1`.
3. **Validación de Código**:
   - `bun run --cwd desktop check` retorna 0.
   - `cargo check --workspace` retorna 0.
4. **Artefactos Oficiales Generados**:
   - `Prisma_Upscaler_1.0.1_x64-setup.exe`
   - `Prisma_Upscaler_1.0.1_Portable.zip`
   - `Prisma_Upscaler_CLI_1.0.1_x64-setup.exe`
   - `Prisma_Upscaler_CLI_1.0.1_Portable.zip`
   - `SHA256SUMS.txt`
