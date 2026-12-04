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
- El crate de prueba vive en `desktop-gpui/`, **fuera de la workspace Cargo principal** (`[workspace]` propio en su `Cargo.toml`) para mantener la prueba aislada de `mise check` y `mise build`, que compilan la workspace completa.
- Toolchain: se verificó que el toolchain por defecto `stable-x86_64-pc-windows-gnullvm` compila y enlaza GPUI sin necesidad de Visual Studio, pese a que GPUI Kit declara MSVC como requisito en Windows. Las tareas de Mise prefieren MSVC cuando está disponible y recurren al toolchain por defecto en caso contrario.
- Ventana mínima con `Button` de GPUI Kit, siguiendo el ejemplo de la documentación oficial, con la versión de GPUI visible en el título de la ventana y en la cabecera.

## 4. Requisitos de entorno detectados

| Requisito | Estado (2026-11-12) | Observación |
|---|---|---|
| Rust ≥ 1.92 | Disponible | 1.99.1 por defecto; 1.97.1 en el toolchain MSVC |
| Windows SDK | Disponible | 10.0.26100.0 |
| Visual Studio con carga «Desktop development with C++» | Ausente | VS Community 2026 (18.11.3) instalada sin `cl.exe`/`link.exe`/`vcvars64.bat` |
| CMake en PATH | Ausente | Requisito declarado por GPUI Kit; no resultó necesario con `gnullvm` ni con `gnu` |
| Target `x86_64-pc-windows-gnullvm` (por defecto) | **Utilizable** | Verificado: enlaza con `rust-lld` y la CRT autocontenida del toolchain |

## 5. Riesgos

1. **Enlazado en la máquina de destino**: el toolchain por defecto funciona aquí, pero GPUI Kit recomienda MSVC; si el binario se distribuye a equipos sin `rust-lld`, la reproducibilidad del build exige documentar el toolchain.
2. **Renderer**: GPUI usa DirectX 12 en Windows; requiere GPU y driver compatibles en la máquina de destino.
3. **Coste de migración**: reescritura de ≈5.000 líneas de React a GPUI; las librerías de arrastre, comparador antes/después y modales son el grueso del trabajo.
4. **Ecosistema**: GPUI Component cubre formularios, diálogos y tablas, pero no hay equivalente directo del comparador de imágenes ni del flujo de actualización automática (Tauri updater) que usa la app actual.
5. **Distribución**: el empaquetado oficial es Inno Setup (`packaging/windows/build-installer.ps1`); una app GPUI cambia el artefacto a un `.exe` nativo, lo que altera el contrato de release y exige revisión del instalador.

## 6. Alcance de esta iteración

- Crear la rama `feature/gpui-ui` y el crate de prueba `desktop-gpui/`.
- Compilar y ejecutar la ventana de humo con GPUI Kit.
- Documentar resultados y riesgos en `VALIDATION.md`.
- **Fuera de alcance**: migración completa de la GUI, cambios en `processing/`, `cli/`, `server/` y en el empaquetado de release.

## 7. Continuación autorizada — GUI 2.0.0 (2026-11-15)

Biglex orienta la continuación hacia GPUI y fija 2.0.0 como versión de esta GUI en desarrollo. La siguiente base de color está pendiente de entrega; la paleta existente se conserva como «Prisma Clásico».

- Centralizar todos los colores de las vistas, categorías y ajustes en tokens semánticos, con registro de temas y preferencias persistentes.
- Añadir ajustes nativos de conexión local/remota, apariencia, modelos y datos del producto. Las operaciones deben ser reales y mostrar sus errores.
- Conservar el icono de branding en el ejecutable y los efectos suaves del producto.
- Escalas a todo el ancho, acción de ejecución al pie y selector del motor limitado a dos filas: nombre y descripción.
- Añadir el modo por lotes sobre los mismos motores de `processing`, con selector real de carpetas, estados por imagen y parada después de la imagen en curso.
- Reutilizar la protección de eliminación de modelos de la GUI anterior mediante un módulo compartido en `processing`; mantener su contrato.

La GUI Tauri y las tareas de empaquetado existentes sirvieron de referencia durante la evaluación.

## Consolidación de la aplicación de escritorio

El prototipo pasa a `src/` en la rama principal. La distribución de 2.0.0 compila la workspace Rust y empaqueta GPUI con Inno Setup. La rama `v-tauri` queda como referencia histórica con su propio `mise dev`.

