# Tareas — Lanzamiento Oficial Prisma Upscaler v1.0.2

## Hecho en esta preparación

- [x] **Auditoría de versiones publicadas**: `gh release list` confirma que en
      remoto solo existen `v1.0.0` y `v1.0.1`. `v1.0.2` **no** está publicada,
      por lo que se **conserva `1.0.2`** (no se incrementa el parche).
- [x] **Alineación de manifiestos** en `1.0.2` (verificados por lectura):
  `package.json`, `desktop/package.json`, `desktop/src-tauri/tauri.conf.json`,
  `desktop/src-tauri/Cargo.toml`, `cli/Cargo.toml`, `server/Cargo.toml`,
  `processing/Cargo.toml`, `desktop/src/services/types.ts`,
  `packaging/windows/version.iss`, `packaging/windows/version-cli.iss`.
- [x] **Versión en CLI y servidor**: `cli/src/main.rs` y `server/src/main.rs`
      derivan la versión de `CARGO_PKG_VERSION`; no hay literales que alinear.
- [x] **Metadatos del ejecutable**: `ProductVersion` = `1.0.2` y `FileVersion`
      = `1.0.2` en `prisma-upscaler-desktop.exe` y `prisma-upscaler-cli.exe`;
      `ProductVersion` = `1.0.2` en los dos instaladores Inno Setup.
- [x] **Interfaz (Acerca de / Configuración / actualizador)**: usan
      `APP_VERSION` (`1.0.2`); el bundle `dist/` incluye ese valor.
- [x] **README**: título `v1.0.1` → `v1.0.2`, badge de versión actualizado y
      rutas de ejecución corregidas de `bin/` a `release/`.
- [x] **ROADMAP**: registro de `v1.0.2` en `## 🟢 Completado` con fecha
      `2026-10-26` y síntesis de novedades.
- [x] **RELEASE_NOTES**: sección `[1.0.2]` con fecha de publicación `2026-10-26`.
- [x] **RELEASE_MESSAGE**: etiquetas `NSIS` → `Inno Setup`, separación
      correcta de las 4 versiones frente a `SHA256SUMS.txt` y enlaces de
      descarga para los 4 artefactos.
- [x] **NSIS histórico del CLI**: `!define VERSION` de `1.0.0` → `1.0.2`
      (`scripts/installer/cli-installer.nsi`, archivo de referencia; el flujo
      oficial usa Inno Setup).
- [x] **`.gitignore`**: `release/` → `/release/` y `bin/` → `/bin/`, para que
      `scripts/release/` (flujo oficial de publicación) deje de estar ignorado
      por git y pueda versionarse.
- [x] **Inconsistencia de empaquetado en `scripts/publish-local.ps1`**: el
      script seguía copiando el bundle NSIS de Tauri
      (`target\release\bundle\nsis\Prisma Upscaler_1.0.2_x64-setup.exe`, del
      04-10-2026) y lo renombraba al nombre oficial `1.0.2`,publicando un
      instalador obsoleto. Ahora delega en el empaquetado oficial Inno Setup
      (`packaging\windows\build-installer.ps1`), igual que
      `scripts/build-desktop.ps1` y `scripts/release/build-release.ps1`, y
      genera `SHA256SUMS.txt` tras el empaquetado.
- [x] **Preflight de inmutabilidad en `scripts/release/build-release.ps1`**:
      antes de commit y tag se comprueba que ni el tag `v$Version` ni la
      GitHub Release existan ya (local o remoto). Verificado: bloquea
      `v1.0.0` y `v1.0.1`, permite `v1.0.2`.
- [x] **Empaquetado**: verificados los 4 artefactos de `release/` ya generados
      (26-10-2026 15:51), sin recompilación concurrente (no hay procesos
      `cargo`/`rustc`/`ISCC` en marcha) y sin binarios obsoletos frente a sus
      fuentes.
- [x] **Checksums**: `SHA256SUMS.txt` verificado byte a byte contra los 4
      artefactos (los 4 hashes coinciden).
- [x] **Invariantes de empaquetado**:
      `Scripts\tools\inno\Check-Packaging.ps1` conforme para `setup.iss` y
      `setup-cli.iss` (se ejecuta con `pwsh`, que es el host que elige
      `build-installer.ps1`; con `powershell` 5.1 el cmdlet `Get-FileHash`
      no existe y el comprobador aborta).

## Pendiente de Biglex (manual)

- [ ] `git add` de `processing/`, `packaging/`, `THIRD_PARTY_NOTICES.md`,
      `docs/MULTIVENDOR_ENGINES.md`, `process/active/2026-10-04_*`,
      `scripts/release/` y del resto de cambios locales.
- [ ] Decidir si `Cargo.lock` debe pasar a versionarse (hoy está en
      `.gitignore` y no viaja con el repositorio).
- [ ] Prueba manual de instalación limpia de los dos instaladores y del
      ejecutable portable.
- [ ] Publicación: commit, tag `v1.0.2`, `push` y `gh release create` (no
      ejecutados aquí).
