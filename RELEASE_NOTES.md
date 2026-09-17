# Release Notes — Prisma Upscaler

Registro histórico de cambios y versiones del proyecto Prisma Upscaler.

## [1.0.1] - 2026-09-17

### Resumen
Prisma Upscaler v1.0.1 incorpora optimizaciones de escalado flexible habilitando factores 2x y 3x para todos los modelos neuronales con remuestreo Lanczos3 de alta fidelidad. Introduce la reorganización canónica de los 5 modelos principales del sistema (nombrados por arquitectura y caso de uso), un nuevo catálogo integrado de modelos comunitarios con enlaces oficiales a OpenModelDB y Hugging Face con descarga en 1-clic, instalación inicial limpia optimizada para ahorro de almacenamiento y aislamiento estricto del distintivo DEV para desarrollo.

### Novedades y Mejoras
- **Escalas 2x y 3x Universales para Todos los Modelos**:
  - Habilitación de factores de escala 2x, 3x y 4x en los modelos RRDBNet (`RealESRGAN Anime`, `RealESRGAN Photo`, `UltraSharp`, `Remacri`, `UltraMix Balanced`) mediante inferencia nativa a 4x combinada con remuestreo Lanczos3 de precisión milimétrica.
  - La barra lateral y el diálogo de selección de modelos exponen dinámicamente las escalas soportadas sin bloqueos de interfaz.
- **Consolidación de los 5 Modelos Oficiales Base**:
  - Ordenamiento canónico y nomenclatura clara que especifica el algoritmo y el escenario ideal:
    1. `RealESRGAN Anime 4x (Arte Digital)`
    2. `RealESRGAN Photo 4x (Fotografía Real)`
    3. `UltraSharp 4x` (Nitidez Extrema)
    4. `Remacri 4x` (Restauración Fiel)
    5. `UltraMix Balanced 4x` (Foto Equilibrada)
- **Catálogo de Modelos Opcionales de la Comunidad**:
  - Sección dedicada en Configuración con acceso directo a repositorios globales (OpenModelDB y Hugging Face).
  - Descarga bajo demanda en 1-clic de modelos especializados como `NMKD Siax Anime 4x`, `AnimeSharp V4` y `RealESR AnimeVideo v3`, evitando saturar el almacenamiento inicial.
- **Asistente de Instalación Limpia**:
  - La instalación automática del motor local descarga exclusivamente los 5 modelos oficiales base, manteniendo el directorio de inferencia ligero y ordenado.
- **Aislamiento Estricto de Entorno DEV**:
  - En modo desarrollo (`tauri:dev`), se exhibe el identificador DEV en la barra de título nativa y en la cabecera.
  - En compilaciones de producción y versiones estables, el distintivo se descarta por completo a nivel de compilador, garantizando un título limpio y profesional (`Prisma Upscaler · Super-Resolución por IA`).

---

## [1.0.0] - 2026-09-15

### Resumen
Primer lanzamiento oficial de Prisma Upscaler v1.0.0. Introduce arquitectura dual de inferencia (Motor Local Vulkan Nativo con aceleración en 1-clic para GPUs NVIDIA, AMD Radeon e Intel + Servidor Linux Axum dedicado), tiling adaptativo anti-OOM, selector de modelos unificado sin tarjetas duplicadas, nomenclatura explícita de modelos RealESRGAN, selección nativa de binarios por escala en modelos compactos de video, portapapeles bidireccional y modales no bloqueantes.

### Novedades y Mejoras
- **Selector de Modelos de IA Unificado**:
  - Nomenclatura explícita en los modelos insignia: `RealESRGAN Anime 4x (Arte Digital)` y `RealESRGAN Photo 4x (Fotografía Real)`.
  - Las variantes nativas de `realesr-animevideov3` (x2, x3, x4) se consolidan en una sola tarjeta con escalas 2x/3x/4x — el selector de escala de la barra lateral controla el binario nativo invocado.
  - Filtro en `syncModelsWithLocalEngine` para evitar que variantes de archivos `.bin` detectados localmente aparezcan como tarjetas duplicadas independientes.
  - Badge correcto `Video / Ultrarrápido` (cian) para modelos con arquitectura SRVGGNet.

- **Motor Local NCNN Vulkan Nativo (Zero-Setup en 1-Clic)**:
  - Inferencia directa en Windows sin requerir configuraciones de red, servidores externos ni dependencias pesadas de Python.
  - Soporte universal de hardware: **NVIDIA GeForce/RTX**, **AMD Radeon** (GPUs dedicadas e iGPUs) e **Intel Graphics**.
  - Asistente de instalación y verificación integrado en el panel de Configuración con descarga directa de modelos neuronales.
- **Tiling Adaptativo de Memoria Segura (Anti-OOM Vulkan)**:
  - Algoritmo de teselado dinámico (`-t 64` con degradación automática a `-t 32`) que resuelve de raíz el fallo de asignación de memoria de vídeo (`vkAllocateMemory failed -2`) en GPUs integradas y memoria compartida.
- **Super-Resolución Neuronal de Precisión en 2x y 3x**:
  - Inferencia nativa a 4x combinada con reescalado de alta fidelidad mediante filtro **Lanczos3**.
  - Eliminación de costuras, desfases y divisiones por teselas (*tiling glitches*) en escalas intermedias.
- **Experiencia de Usuario Fluida y Modales No Bloqueantes**:
  - Sustitución de alertas síncronas del sistema por modales visuales integrados en la aplicación, evitando bloqueos de foco del sistema operativo o interferencias con `Alt+Tab`.
  - Cuadrícula responsiva de 3 columnas para selección de modelos de IA en el panel de ajustes.
- **Flujo de Portapapeles Bidireccional (`Ctrl+V` y `Ctrl+C`)**:
  - **Pegado Inteligente (`Ctrl+V`)**: Persistencia instantánea de capturas desde el portapapeles enrutadas por defecto a `Imágenes/Prisma Upscaler`.
  - **Copia Rápida (`Ctrl+C` y Botón en Barra)**: Conversión de la imagen activa en PNG canónico para uso inmediato en otras aplicaciones.
- **Centralización y Distribución Oficial (`release/`)**:
  - Binarios oficiales (`prisma-upscaler.exe`, `prisma-upscaler-cli.exe`), paquetes ZIP y el instalador oficial NSIS consolidados en `release/` con sumas de verificación SHA-256.

---

## [0.1.0] - 2026-09-13

### Resumen
Versión inicial oficial de Prisma Upscaler. Establece la arquitectura modular desacoplada entre clientes de escritorio/consola y el servidor remoto de inferencia por IA.

### Detalles
- **Cliente Desktop (Tauri v2 + React 19)**:
  - Comparador deslizante interactivo antes/después con vista dividida en tiempo real.
  - Procesador por lotes con monitor de estado por archivo y destino configurable.
  - Soporte nativo para arrastrar y soltar archivos e imágenes desde el explorador.
  - Pegado directo de capturas desde el portapapeles con `Ctrl+V`.
  - Integración de auto-actualizador conectado a GitHub Releases con avisos flotantes de 4 segundos.
- **Cliente CLI (Rust)**:
  - Binario nativo ultraligero (`prisma-upscaler-cli` / `upscale`) con opciones de escala, selección de modelo y consulta de hardware remoto.
- **Servidor Microservicio (Rust Axum + NCNN Vulkan)**:
  - Servidor HTTP asíncrono con Axum para orquestar inferencia sobre GPUs NVIDIA dedicadas.
  - Semáforo de concurrencia unitario para garantizar estabilidad térmica y prevención de fallos por falta de memoria VRAM (Out Of Memory).
  - Script de instalación y configuración desatendida para distribuciones Linux mediante servicio permanente `systemd`.
- **Automatización de Despliegue**:
  - Scripts de empaquetado y release (`build-release.ps1`, `ReleaseTools.ps1`) con generación de checksums SHA-256 e instalador NSIS para Windows.
