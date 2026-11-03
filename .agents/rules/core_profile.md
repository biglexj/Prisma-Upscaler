---
trigger: always_on
---

# Perfil de Documentación Core — Prisma Upscaler

- Última revisión: 2026-10-04
- Tipo principal: `desktop` (`Docs/types/desktop`), `cli` (`Docs/types/cli`), `server` (`Docs/types/backend`)
- Plataformas: `windows` (`Docs/platforms/windows`), `linux` (`Docs/platforms/linux`)
- Stack: `react`, `typescript`, `tauri`, `rust`, `axum` (`Docs/stacks/react`, `Docs/stacks/rust`)
- Funciones activas: `ai-models`, `auto-updater`, `installer`, `design-system`

## Regla de selección

Antes de aplicar la Documentación Core, consultar únicamente:

1. Las reglas globales pertinentes (`Docs/global`).
2. El tipo principal en `Docs/types/desktop` y `Docs/types/backend`.
3. Las plataformas distribuidas en `Docs/platforms/windows` y `Docs/platforms/linux`.
4. El stack utilizado en `Docs/stacks/rust` y `Docs/stacks/react`.
5. Las funciones realmente adoptadas en `Docs/features` (`ai-models`, `auto-updater`, `installer`).

## Documentos Core seleccionados

- `Docs/global/agents`
- `Docs/global/architecture`
- `Docs/global/documentation`
- `Docs/global/design`
- `Docs/global/quality`
- `Docs/global/releases`
- `Docs/types/desktop`
- `Docs/platforms/windows`
- `Docs/platforms/linux`
- `Docs/stacks/react`
- `Docs/stacks/rust`
- `Docs/features/ai-models`
- `Docs/features/auto-updater`
- `Docs/features/installer`

## Excepciones locales

- **Distribución de Binarios y Paquetes**: Todos los artefactos compilados, binarios locales (.exe) y paquetes oficiales de distribución se centralizan exclusivamente en la carpeta `release/`.
- **Arquitectura compartida**: La GUI Windows, la CLI mínima Windows/Linux y el servidor Axum utilizan `processing/`. NIS y AMD FSR 1 funcionan sin modelos NCNN mediante Vulkan/DirectX 12 compatible. NCNN conserva su ruta local/remota. Visual Enhancer es un programa externo opcional para Windows con NVIDIA, sujeto a validación de hardware.
