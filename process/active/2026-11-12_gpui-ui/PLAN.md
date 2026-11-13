# Proceso — Evaluación de interfaz GPUI (GPUI Kit)

- Fecha de inicio: 2026-11-12
- Rama de trabajo: `feature/gpui-ui`
- Tipo: evaluación técnica previa a decisión de arquitectura de GUI

## 1. Objetivo

Determinar si la interfaz de Prisma Upscaler para Windows puede construirse sobre **GPUI** (con la capa de componentes **GPUI Kit**), sustituyendo o conviviendo con la GUI actual Tauri v2 + React 19. La primera entrega es una prueba de humo: ventana nativa funcional, compilada y ejecutable en la máquina de trabajo.

## 2. Situación actual

| Capa | Implementación | Tamaño |
|---|---|---|
| GUI Windows | Tauri v2 + React 19 + Vite (`desktop/`) | ≈5.274 líneas de UI |
| Backend GUI | Rust (`desktop/src-tauri/src/lib.rs`) | 926 líneas |
| Lógica compartida | `processing/` (NCNN Vulkan, NIS, AMD FSR 1) | crate Rust reutilizable |
| CLI y servidor | Rust (`cli/`, `server/`) | sin cambios previstos |

El crate `processing/` es la ventaja estructural: GPUI es Rust nativo, de modo que GUI, CLI y servidor pueden converger en un único lenguaje sin capas de puente.

## 3. Decisión técnica de la prueba

- GPUI Kit `0.9.1` (`gpui-kit`), que agrega GPUI, GPUI Base, GPUI Component y assets por defecto.
- El crate de prueba vive en `desktop-gpui/`, **fuera de la workspace Cargo principal** (`[workspace]` propio en su `Cargo.toml`) por dos razones:
  1. GPUI exige el toolchain MSVC en Windows; la workspace principal compila con `stable-x86_64-pc-windows-gnullvm`.
  2. Mantener la prueba aislada evita que `mise check` y `mise build` dependan de la disponibilidad de MSVC.
- Ventana mínima con `Button` de GPUI Kit, siguiendo el ejemplo de la documentación oficial.

## 4. Requisitos de entorno detectados

| Requisito | Estado (2026-11-12) | Observación |
|---|---|---|
| Rust ≥ 1.92 con toolchain MSVC | Disponible | `stable-x86_64-pc-windows-msvc` (1.97.1) |
| Visual Studio con carga «Desktop development with C++» | Ausente | VS Community 2026 (18.11.3) instalada sin `cl.exe`/`link.exe`/`vcvars64.bat` |
| Windows SDK | Disponible | 10.0.26100.0 |
| CMake en PATH | Ausente | Requisito declarado por GPUI Kit en Windows |
| Target `x86_64-pc-windows-gnullvm` (por defecto) | No utilizable | Tier 3; no sirve para GPUI/blade |

## 5. Riesgos

1. **Enlazado MSVC**: sin la carga C++ de Visual Studio, el enlazado final falla aunque el código Rust compile.
2. **Renderer**: GPUI/blade usa DirectX 12 en Windows; requiere GPU y driver compatibles en la máquina de destino.
3. **Coste de migración**: reescritura de ≈5.000 líneas de React a GPUI; las librerías de arrastre, comparador antes/después y modales son el grueso del trabajo.
4. **Ecosistema**: GPUI Component cubre formularios, diálogos y tablas, pero no hay equivalente directo del comparador de imágenes ni del flujo de actualización automática (Tauri updater) que usa la app actual.
5. **Distribución**: el empaquetado oficial es Inno Setup (`packaging/windows/build-installer.ps1`); una app GPUI cambia el artefacto a un `.exe` nativo, lo que altera el contrato de release y exige revisión del instalador.

## 6. Alcance de esta iteración

- Crear la rama `feature/gpui-ui` y el crate de prueba `desktop-gpui/`.
- Compilar y ejecutar la ventana de humo con GPUI Kit.
- Documentar resultados y riesgos en `VALIDATION.md`.
- **Fuera de alcance**: migración completa de la GUI, cambios en `processing/`, `cli/`, `server/` y en el empaquetado de release.
