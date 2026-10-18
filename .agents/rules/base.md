---
trigger: always_on
---

# Instrucciones del proyecto

## Documentación Core — entrada compartida

Consultar primero [Documentación Core](../../../Docs/README.md) y seleccionar solo los módulos pertinentes. Los estándares compartidos se mantienen allí; este archivo conserva el alcance y los contratos específicos del proyecto.

- [Calidad y entrega proporcionales](../../../Docs/global/quality/quality-baseline.md): build para ajustes visuales pequeños; pruebas pertinentes para elementos, lógica o páginas nuevos y cambios grandes; revisión acotada para documentación.
- [Procesos según alcance](../../../Docs/global/documentation/process-workflow.md): no añadir fases, archivos ni nuevas aprobaciones por rutina a ajustes pequeños ya autorizados.
- [Diseño común](../../../Docs/global/design/design_system.md): contenido preciso, espacio útil, mínimo scroll innecesario, fondo global y presets compartidos, conservando la identidad del producto.
- [Diagnósticos reutilizables](../../../Docs/troubleshooting/README.md) y [promoción a Core](../../../Docs/global/documentation/core-promotion-workflow.md): documentar en Core los fallos confirmados o aprendizajes generalizables y enlazarlos desde el proyecto; mantener locales los detalles exclusivos.

En estos criterios comunes, aplicar las bases vigentes enlazadas en lugar de copias históricas de este archivo. Respetar la dirección actual de Biglex y los contratos específicos del producto; ante una contradicción, comprobar la implementación vigente y resolverla explícitamente. Las skills generales importadas son apoyo técnico, no una autoridad para redefinir estas reglas.

Entrada única de instrucciones: `.agents/rules/base.md`.

Consultar [Docs](../../../Docs/README.md) como fuente compartida. Seleccionar únicamente estándares, perfiles y skills pertinentes al encargo. Conservar las reglas específicas de este proyecto; su código y configuración vigentes determinan el comportamiento real.

# Agent Instructions - Prisma Upscaler

## Modelos de IA [CRÍTICO]
- La configuración ejecutable del proyecto es la fuente de verdad.
- Consulta `D:\Proyectos\biglexj\Docs\features\ai-models` para selección, orquestación y validación.
- Los modelos soportados por defecto corresponden a la arquitectura NCNN Vulkan sobre GPU NVIDIA (realesrgan-x4plus, realesrgan-x4plus-anime, realesr-animevideov3, etc.).
- Concurrencia restringida a 1 mediante semáforo en el servidor Axum para evitar saturación de VRAM (OOM) y sobrecalentamiento térmico.

## Project License & Author
- **License**: MIT
- **Author**: biglexj (2026)

## Red de Agentes & Proyectos de Referencia [CRÍTICO]
- **Central del Ecosistema (`Agents`)**: `d:\Proyectos\biglexj\Docs/agents` ([00 - CORE.md](file:///d:/Proyectos/biglexj/Docs/agents/core/behavior.md), [03 - ECOSISTEMA.md](file:///d:/Proyectos/biglexj/Docs/agents/profiles/ecosystem.md)).
- **Documentación Core (`Docs`)**: `D:\Proyectos\biglexj\Docs` (Fuente oficial de estándares y plantillas; revisar siempre al iniciar sesión).
- **Prisma (`Prisma`)**: Proyecto hermano multimedia y referencia principal de Tauri v2 en Windows.
- **Aurora (`Aurora---Blog`)**: Referencia fullstack web, seguridad, diseño y portal central.
- **Luna Fetch (`Luna---Fetch`)**: Referencia de Auto-Updater.

## Estructura & Lenguaje de Diseño [CRÍTICO]
- **Estructura base**: Consulta `.agents/rules/folder_structure.md` y `Docs\templates\project\folder_structure.md`.
- **Perfil Core**: Mantén `.agents/rules/core_profile.md` alineado con el tipo (`desktop`, `cli`, `server`), plataforma (`windows`, `linux`), stack (`rust`, `react`, `tauri`, `axum`) y funciones reales.
- **Carpetas de trabajo**: 
  - `release/`: Artefactos empaquetados oficiales, instaladores y binarios compilados (`.exe`, `.zip`, `SHA256SUMS.txt`).
  - `temp/`: Tareas puntuales no persistentes (ignorado en `.gitignore`).
  - `test/`: Scripts de prueba temporales en la raíz.
  - `scratch/`: Scripts utilitarios en la raíz (prohibido dentro de código fuente).
- **Material 3 Expressive**: Toda UI debe usar colores tonales, micro-animaciones, contenedores elevados y físicas fluidas.

## Protocolo de Desarrollo & Flujo de Ramas [CRÍTICO]
- **Política de Ramas (Preview & Merge)**: Todo desarrollo activo, refactorización y nuevas features DEBEN ejecutarse en la rama `preview` (o derivada), NUNCA en `main`. Solo tras validación e indicación explícita de lanzar versión se hace merge a `main` y se reinicia la rama `preview`.
- **Procesos Planificados**: Todo trabajo planificado DEBE residir en `process/active/YYYY-MM-DD_objetivo/` con `PLAN.md`, `TASKS.md`, `VALIDATION.md` y `APPROVAL.md`.

## Protocolo de Actualizaciones & Publicación [CRÍTICO]
- **Inmutabilidad Absoluta**: NUNCA sobrescribir, re-etiquetar (`git tag -f`) ni reemplazar un tag o release existente en GitHub.
- **Verificación Remota de Versión**: Al recibir *"Lanzar actualización"*, auditar tags en remoto (`gh release list` o `git ls-remote --tags`). Si la versión local ya existe, es OBLIGATORIO avanzar a la siguiente versión.
- **Versionado SemVer**: Cumplir SemVer canónico (`MAJOR.MINOR.PATCH`).
- **Auto-actualizador Integrado**: Comprobación silenciosa al inicio, modal interactivo al 80% (`UpdateModalDialog`) en caso de nueva versión y toast flotante superior de 4 segundos si ya está en la última versión.
- **Release Message para la Web**: `RELEASE_MESSAGE.md` es la fuente del mensaje público en UTF-8 canónico.
- **Sanitización de Notas**: `RELEASE_NOTES.md` debe estar completamente libre de rutas locales (`d:\...`), variables internas o logs crudos.
- **Ejecución Centralizada**: Publicar únicamente mediante `scripts/release/build-release.ps1` con comprobaciones preflight automáticas.

## Canales Oficiales & Sección "Acerca de" [CRÍTICO]
Toda app debe incluir diálogo o vista informativa "Acerca de" con autoría (`biglexj`), licencia y enlaces oficiales:
- **Donaciones Oficiales (Yape / Plin / Web)**: `https://www.biglexj.com/donaciones`
- **Buy Me a Coffee**: `https://buymeacoffee.com/biglexj`
- **GitHub**: `https://github.com/biglexj`
- **Sitio Oficial**: `https://www.biglexj.com/`
