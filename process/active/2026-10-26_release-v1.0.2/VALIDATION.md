# Validación — Lanzamiento Oficial Prisma Upscaler v1.0.2

## 1. Inmutabilidad SemVer

`gh release list` devuelve únicamente `v1.0.0` y `v1.0.1`. La versión `1.0.2`
**no está publicada**, por lo que se conserva tal cual y **no** se incrementa el
parche. La publicación de `v1.0.2` sigue reservada a Biglex.

## 2. Consistencia de manifiestos y metadatos

| Elemento | Valor verificado |
|---|---|
| `package.json` (raíz) | `1.0.2` |
| `desktop/package.json` | `1.0.2` |
| `desktop/src-tauri/tauri.conf.json` | `1.0.2` |
| `desktop/src-tauri/Cargo.toml` | `1.0.2` |
| `cli/Cargo.toml` | `1.0.2` |
| `server/Cargo.toml` | `1.0.2` |
| `processing/Cargo.toml` | `1.0.2` |
| `desktop/src/services/types.ts` (`APP_VERSION`) | `1.0.2` |
| `packaging/windows/version.iss` / `version-cli.iss` | `1.0.2` |
| `scripts/installer/cli-installer.nsi` (`VERSION`) | `1.0.2` |
| `Cargo.lock` (4 crates del workspace) | `1.0.2` |

Metadatos de los binarios (leídos del archivo):

| Archivo | ProductName | ProductVersion | FileVersion |
|---|---|---|---|
| `target/release/prisma-upscaler-desktop.exe` | Prisma Upscaler | 1.0.2 | 1.0.2 |
| `target/release/prisma-upscaler-cli.exe` | prisma-upscaler-cli | 1.0.2 | 1.0.2 |
| `release/Prisma_Upscaler_1.0.2-setup.exe` | Prisma Upscaler | 1.0.2 | — |
| `release/Prisma_Upscaler_CLI_1.0.2-setup.exe` | Prisma Upscaler CLI | 1.0.2 | — |

Versión mostrada por el CLI: `prisma-upscaler-cli 1.0.2`.
Versión en `/health` del servidor: `CARGO_PKG_VERSION` → `1.0.2`.

## 3. Validación de código

- `bun run --cwd desktop check` (tsc) → **retorna 0**.
- `cargo check --workspace --all-targets` → **retorna 0**
  (`prisma-upscaler-desktop`, `prisma-upscaler-processing`,
  `prisma-upscaler-server` en `1.0.2`).
- El bundle `desktop/dist/` contiene `APP_VERSION = 1.0.2`, valor que muestran
  Acerca de, Configuración, la cabecera y el diálogo de actualización.

## 4. Artefactos oficiales y sumas de verificación

Artefactos en `release/` (generados el 26-10-2026 15:51, sin recompilación
concurrente: no hay procesos `cargo`, `rustc` ni `ISCC` en marcha):

| Artefacto | SHA-256 | Coincide con `SHA256SUMS.txt` |
|---|---|---|
| `Prisma_Upscaler_1.0.2-setup.exe` | `f4a8f14d467076486a060fd771c9d3c0c9546c78c582a36f9f7094ffe8a840e2` | Sí |
| `Prisma_Upscaler_1.0.2_Portable.zip` | `03db6a6ec5e966300484a4e7723d52ffa530a1e8231cecfeac49a9e67dc92b48` | Sí |
| `Prisma_Upscaler_CLI_1.0.2-setup.exe` | `f9650a988583993303ad8f9889f51444cd94caf826b85802c171c29dc80df26c` | Sí |
| `Prisma_Upscaler_CLI_1.0.2_Portable.zip` | `4ddeb74f52fd61d23d0f0b530037af0a6d0cbbb475c9a1349106d6f49830fef9` | Sí |

Contenido de los paquetes portables:

- Desktop: `prisma-upscaler-desktop.exe` y `prisma-upscaler.exe`.
- CLI: `prisma-upscaler-cli.exe`, `upscale.exe`, `install-cli.bat`,
  `install-cli.ps1`.

## 5. Nombres de instaladores

El sufijo obsoleto `_x64` se eliminó de forma intencionada (la plantilla
compartida aborta la compilación si reaparece): los nombres oficiales son
`Prisma_Upscaler_<versión>-setup.exe` y
`Prisma_Upscaler_CLI_<versión>-setup.exe`. Los nombres citados en
`RELEASE_MESSAGE.md` coinciden con los archivos reales de `release/`.
El actualizador de la GUI no depende del nombre: selecciona el primer asset
`.exe` de la release de GitHub.

Invariantes de empaquetado (`Scripts\tools\inno\Check-Packaging.ps1`, el
mismo comprobador que usa `build-installer.ps1` antes de invocar ISCC):

| Archivo | Resultado |
|---|---|
| `packaging/windows/setup.iss` | OK |
| `packaging/windows/setup-cli.iss` | OK |

## 6. Consistencia del flujo de empaquetado

`scripts/publish-local.ps1` (el `build` / `build:local` de `package.json`)
copiaba el bundle NSIS residual de Tauri
(`target\release\bundle\nsis\Prisma Upscaler_1.0.2_x64-setup.exe`, del
04-10-2026) y lo renombraba al nombre oficial `1.0.2`: publicar con ese
script habría distributed un instalador obsoleto de tres semanas con el
nombre de la versión nueva. Se corrigió para que delegue en el empaquetado
oficial Inno Setup y para que genere `SHA256SUMS.txt` al terminar.

La función de sumas se comprobó contra los artefactos reales: reproduce
`release/SHA256SUMS.txt` **byte a byte** (410 bytes, idéntico).

Preflight de inmutabilidad añadido a `scripts/release/build-release.ps1`
(comprobado con `git rev-parse` y `gh release view`):

| Versión | Tag | Release | Resultado del guard |
|---|---|---|---|
| `v1.0.0` | existe | existe | bloquea la publicación |
| `v1.0.1` | existe | existe | bloquea la publicación |
| `v1.0.2` | no | no | permite publicar |

Sincronización con la carpeta global `12. Releases\Prisma-Upscaler`: las dos
copias coinciden en hash con los artefactos de `release/`.

## 7. Higiene documental

`README.md`, `ROADMAP.md`, `RELEASE_NOTES.md`, `RELEASE_MESSAGE.md`,
`THIRD_PARTY_NOTICES.md`, `packaging/windows/MIGRATION.md` y
`docs/MULTIVENDOR_ENGINES.md`: UTF-8 **sin BOM**, sin `U+FFFD`, sin `??` y sin
rutas absolutas del entorno local.

## 8. NO VERIFICADO

- **NO VERIFICADO**: instalación real de los instaladores (no se ejecutó la
  instalación en esta preparación). La evidencia física existente es de la
  migración NSIS → Inno Setup del 21-10-2026
  (`packaging/windows/MIGRATION.md`).
- **NO VERIFICADO**: arranque de la app instalada y lectura de `v1.0.2` en
  Acerca de / Configuración en pantalla (comprobado solo de forma estática en
  el bundle y en los metadatos del ejecutable).
- **NO VERIFICADO**: funcionamiento del motor NIS/FSR 1 y del modo local de la
  CLI en hardware real (fuera del alcance de esta tarea de consolidación).
- **NO VERIFICADO**: publicación en GitHub Releases y disponibilidad de los
  assets en el tag `v1.0.2` (no se ha publicado nada).
