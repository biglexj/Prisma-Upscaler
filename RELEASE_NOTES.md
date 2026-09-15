# Release Notes — Prisma Upscaler

Registro histórico de cambios y versiones del proyecto Prisma Upscaler.

---

## [1.0.1] - 2026-09-15

### Resumen
Mejoras de claridad en el selector de modelos de IA, consolidación de variantes multi-escala en tarjetas unificadas y corrección de selección nativa de binarios según escala elegida en modelos de video compacto.

### Novedades y Mejoras
- **Nomenclatura Explícita de Modelos Insignia**: Los modelos `realesrgan-x4plus-anime` y `realesrgan-x4plus` ahora se muestran con su nombre completo `RealESRGAN Anime 4x (Arte Digital)` y `RealESRGAN Photo 4x (Fotografía Real)` respectivamente, eliminando la ambigüedad con los modelos compactos de video.
- **Selector de Modelos Unificado (Sin Tarjetas Duplicadas)**: Las variantes nativas `realesr-animevideov3-x2`, `realesr-animevideov3-x3` y `realesr-animevideov3-x4` se consolidan en una sola tarjeta "RealESR AnimeVideo v3" con escalas 2x/3x/4x — el selector de escala de la barra lateral controla qué binario nativo se invoca.
- **Selección de Binario Nativo por Escala**: El motor Rust ahora selecciona automáticamente el binario nativo correspondiente a la escala elegida para modelos de video compacto, eliminando el escalado 4x-y-downscale innecesario para escalas intermedias.
- **Filtro de Variantes Absorbidas en Auto-Detección**: La función `syncModelsWithLocalEngine` ya no registra como tarjetas independientes las variantes de modelos multi-escala detectadas en el directorio de motores locales.
- **Badge "Video / Ultrarrápido"**: Los modelos con arquitectura SRVGGNet ahora muestran correctamente su categoría en cian en lugar de "Propósito General".

---

## [1.0.0] - 2026-09-14

### Resumen
Primer lanzamiento mayor oficial de Prisma Upscaler v1.0.0. Introduce arquitectura dual de inferencia (Motor Local Vulkan Nativo con aceleración en 1-clic para GPUs NVIDIA, AMD Radeon e Intel + Servidor Linux Axum dedicado), tiling adaptativo anti-OOM para estabilidad absoluta en GPUs integradas (Radeon 780M / 680M), remuestreo por interpolación Lanczos3 para escalas intermedias, flujo completo de portapapeles bidireccional (`Ctrl+V` y `Ctrl+C`), modales de error modernos no bloqueantes y centralización en `release/`.

### Novedades y Mejoras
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
