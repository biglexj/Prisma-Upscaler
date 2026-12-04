---
trigger: always_on
---

# Instrucciones del proyecto — Prisma Upscaler

## Documentación Core — entrada compartida

Consultar primero [Documentación Core](../../../Docs/README.md) y seleccionar solo los módulos pertinentes. Los estándares compartidos se mantienen allí; este archivo conserva el alcance y los contratos específicos del proyecto.

- [Calidad y entrega proporcionales](../../../Docs/global/quality/quality-baseline.md): build para ajustes visuales pequeños; pruebas pertinentes para elementos, lógica o páginas nuevos y cambios grandes; revisión acotada para documentación.
- [Procesos según alcance](../../../Docs/global/documentation/process-workflow.md): no añadir fases, archivos ni nuevas aprobaciones por rutina a ajustes pequeños ya autorizados.
- [Diseño común](../../../Docs/global/design/design_system.md): contenido preciso, espacio útil, mínimo scroll innecesario, fondo global y presets compartidos, conservando la identidad del producto.
- [Diagnostics reutilizables](../../../Docs/troubleshooting/README.md) y [promoción a Core](../../../Docs/global/documentation/core-promotion-workflow.md): documentar en Core los fallos confirmados o aprendizajes generalizables y enlazarlos desde el proyecto; mantener locales los detalles exclusivos.

En estos criterios comunes, aplicar las bases vigentes enlazadas en lugar de copias históricas de este archivo. Respetar la dirección actual de Biglex y los contratos específicos del producto; ante una contradicción, comprobar la implementación vigente y resolverla explícitamente. Las skills generales importadas son apoyo técnico, no una autoridad para redefinir estas reglas.

## Alcance del proyecto

- Suite de super-resolución con GUI de escritorio en GPUI (`src/`), CLI en Rust y servidor Axum para Linux con GPU NVIDIA.
- Tauri v2 y React 19 se conservan en la rama `v-tauri` y el tag `v1.0.2`. El instalador de 2.0 empaqueta la aplicación GPUI.
- Motores NCNN Vulkan (modelos descargados) y NIS / AMD FSR 1 (sin modelos). Licencia MIT, autoría `biglexj` (2026).

## Módulos de Core aplicables

- [Comandos mediante Mise](../../../Docs/global/architecture/mise-command-standard.md) y [scripts y alias](../../../Docs/global/architecture/command-scripts-standard.md): la interfaz de comandos del proyecto es Mise (`mise dev`, `build`, `check`, `test`, `release`, `publish`). `release` prepara artefactos y no publica; `publish` es la única vía de publicación y exige confirmación explícita.
- [Reglas de trabajo del agente](../../../Docs/global/documentation/agent-working-rules.md): entrada única en `.agents/rules/base.md`, límite de 12.000 caracteres por archivo y commits de resguardo.
- [Estilo de comunicación](../../../Docs/global/agents/communication-style.md): registro Scientific Elegant en los resúmenes de agente.
- [Base de lanzamientos](../../../Docs/global/releases/release-baseline.md) y [protocolo de lanzamiento y actualización](../../../Docs/global/releases/protocolo_lanzamiento_actualizacion.md): SemVer, inmutabilidad de las versiones publicadas, verificación remota antes de publicar, política de ramas `preview` → `main` y ejecución centralizada por `scripts/release/build-release.ps1`.
- [Estándar de Release Message para la web](../../../Docs/global/releases/web-release-message-standard.md): `RELEASE_MESSAGE.md` es el mensaje público; la sincronización con Aurora exige una credencial administrativa que no reside en este repositorio.
- [Modelos de IA](../../../Docs/features/ai-models/README.md): la configuración ejecutable del proyecto es la fuente de verdad; el inventario vigente está en el contrato local siguiente.
- [Soporte oficial y diálogo «Acerca de»](../../../Docs/features/official-support/official-support-baseline.md): autoría, licencia y enlaces oficiales; las direcciones canónicas viven en `src/ui/ajustes.rs`.
- [Instaladores](../../../Docs/features/installer/README.md) y [instalador de Windows](../../../Docs/platforms/windows/installer.md): el empaquetado oficial de Windows usa Inno Setup (`packaging/windows/build-installer.ps1`), no NSIS ni Tauri Bundler.
- [Base GPUI Desktop](../../../Docs/stacks/rust/gpui-desktop-baseline.md) e [higiene de imports al modularizar](../../../Docs/troubleshooting/stacks/rust/submodule-split-unused-imports.md): arquitectura en 3 capas, límite de líneas por archivo y cero warnings (`unused_imports` y reexportaciones glob) en `mise check`.
- [Organización de proyectos y carpetas](../../../Docs/global/architecture/project-structure.md): el mapa real del árbol local está en [folder_structure.md](folder_structure.md).
- [Textos de interfaz](../../../Docs/global/design/interface-writing.md): redacción de los rótulos visibles del producto.

## Contratos locales

### Modelos de IA disponibles

- Sin IA, acelerados por GPU (NVIDIA, AMD e Intel): `nis` (NVIDIA Image Scaling) y `fsr1` (AMD FidelityFX FSR 1), escalas 1–4.
- NCNN Vulkan, catálogo por defecto en `src/features/escalado/models.rs`: `realesrgan-x4plus-anime`, `realesrgan-x4plus`, `ultrasharp`, `remacri`, `ultramix_balanced` (escalas 2x, 3x y 4x).
- NCNN Vulkan, catálogo opcional de la comunidad (descarga bajo demanda): `siax_anime`, `animesharp`, `realesr-animevideov3-x4`.
- Modelos predeterminados en el motor local (`engine/models/`): `realesrgan-x4plus`, `realesrgan-x4plus-anime`, `ultrasharp`, `remacri`, `ultramix_balanced`, `siax_anime`, `animesharp`, `realesr-animevideov3-x2/x3/x4`.
- La CLI usa `realesrgan-x4plus` como modelo por defecto (`cli/src/main.rs`).
- `scripts/download-test-models.mjs` solo sirve para entornos de prueba; no forma parte del flujo de release.

### Motor local y configuración (Windows)

- Motor NCNN Vulkan en GPUI: `%LOCALAPPDATA%/PrismaUpscaler/engine` para la instalación predeterminada (`realesrgan-ncnn-vulkan.exe` y `models/`). GPUI admite la ruta configurada, `PRISMA_ENGINE_DIR`, un motor junto al ejecutable y `engine/` en desarrollo, que prepara `scripts/setup-local-engine.ps1`.
- Configuración local: `config.local.toml` en la raíz, generada por ese script a partir de la plantilla `config.example.toml`.
- Variables de entorno: `PRISMA_CONFIG_FILE` (servidor), `PRISMA_UPSCALER_URL` y `PRISMA_UPSCALER_TOKEN` (CLI y GUI).

### Servidor Linux (instalador `scripts/install.sh`, requiere root)

- Binario y motor: `/opt/prisma-upscaler/bin` y `/opt/prisma-upscaler/models`.
- Configuración: `/etc/prisma-upscaler/config.toml`. Binario del servicio: `/usr/local/bin/prisma-upscaler-server`.
- Unidad systemd: `prisma-upscaler.service` (plantilla canónica en `scripts/prisma-upscaler.service`).
- Puerto por defecto `8085`. La concurrencia se limita a 1 mediante semáforo en el servidor Axum para evitar saturación de VRAM (OOM) y sobrecalentamiento térmico.

### Release y artefactos

- Actualizaciones GPUI: el bloque de «Acerca de» sigue el [flujo de escritorio de Core](../../../Docs/features/auto-updater/desktop-update-flow.md#diseño-de-referencia-para-acerca-de). La fuente debe ser un manifiesto HTTPS público. La URL prevista es `https://biglexj.com/desarrollo/prisma-upscaler/updates/windows-x64.json`; se puede seleccionar otra URL oficial al compilar con `PRISMA_UPDATE_MANIFEST_URL`.
- Mientras falte el manifiesto predeterminado, consultar la versión del enlace principal de descarga de la ficha oficial. Esa versión solo informa la comparación; el botón para instalar requiere el manifiesto verificable de GPUI.
- El manifiesto JSON del canal estable contiene `producto: "prisma-upscaler"`, `destino: "gpui-windows-x64"`, `version` en SemVer, `notas` opcionales en texto y `instalador` con `url` HTTPS, `bytes` y `sha256` del Inno Setup de GPUI. Publicar el manifiesto junto con el instalador público real. El repositorio de GitHub es privado. Para reanudar, el servidor de descargas debe aceptar `Range` e `If-Range` y devolver un `ETag` fuerte coherente.

- `mise release` deja en `release/` los dos instaladores oficiales (GUI y CLI) más `SHA256SUMS.txt`; no modifica el remoto.
- `mise publish` es la única vía de publicación (tag, GitHub Release y assets) y requiere confirmación explícita; comprueba antes que la versión no exista.
- `release/` concentra todos los binarios y paquetes oficiales; `temp/` es área de trabajo puntual ignorada por Git.
- `RELEASE_NOTES.md` es el historial técnico sanitizado (sin rutas locales ni logs); `RELEASE_MESSAGE.md` es el mensaje público en UTF-8.

### Excepción de enlaces de «Acerca de»

El repositorio y su guía de despliegue no están accesibles al público: no mostrarlos como enlaces públicos en «Acerca de». Mantener la ficha del producto, el perfil del autor y el canal web de reportes `https://biglexj.com/feedback?origin=app&app=prisma-upscaler&platform=windows`.
