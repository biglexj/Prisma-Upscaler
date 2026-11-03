# Prisma Upscaler v1.0.2 — Motores Espaciales NIS / FSR 1 y Compatibilidad Avanzada con NVIDIA

Prisma Upscaler v1.0.2 introduce una arquitectura unificada de procesamiento que incorpora motores espaciales de cómputo GPU de ultra-alta velocidad (NVIDIA Image Scaling y AMD FidelityFX FSR 1), ejecución local independiente en el cliente CLI, soporte experimental para aceleración externa NVIDIA RTX (DLSS Neural Rendering y RTX Video) y mejoras sustanciales en el servidor y la interfaz gráfica.

---

### Novedades destacadas

- **⚡ NVIDIA Image Scaling (NIS 1.0.3) Oficial**:
  - Escalado espacial direccional de 6 toques y máscara de enfoque adaptativo por contraste en una pasada de cómputo GPU.
  - Procesamiento instantáneo sin tiempos de carga de modelos neuronales.
  - Totalmente acelerado en tarjetas gráficas **NVIDIA GeForce / RTX**, así como en GPUs AMD Radeon e Intel Graphics mediante backend Vulkan / DirectX 12.
  - Factor de escala flexible (1x a 4x) y control de nitidez ajustable (0.0 a 1.0).

- **🛡️ AMD FidelityFX™ Super Resolution 1 (FSR 1: EASU + RCAS)**:
  - Integración de los algoritmos de referencia de FidelityFX: interpolación espacial adaptable a bordes (EASU) y filtro de nitidez adaptativo robusto (RCAS).
  - Preserva bordes de alto contraste y microtexturas sin artefactos de halo.

- **🚀 Compatibilidad Integral con NVIDIA & Adaptador Externo RTX**:
  - **Inferencia Neuronal Local y Remota**: Modelos RealESRGAN (RRDBNet y SRVGGNet) acelerados en hardware NVIDIA mediante NCNN Vulkan.
  - **Integración Externa Windows RTX**: Compatibilidad opcional mediante puente CLI para **DLSS Neural Rendering** (`dlss-nr`, reconstrucción a escala 1x) y **RTX Video Super Resolution** (`rtx-video`, escalado 1x a 4x) para usuarios con GPU GeForce RTX y runtime compatible, respetando términos oficiales de distribución.

- **💻 CLI con Modo de Ejecución Local (`--local`)**:
  - El cliente de línea de comandos `prisma-upscaler-cli` ahora puede operar de forma 100% autónoma en tu equipo sin necesidad de levantar el servidor Axum en segundo plano.
  - Nuevos modificadores de control: `--engine <ncnn|nis|fsr1|dlss-nr|rtx-video>`, `--sharpness <0..1>`, `--devices` para auditar GPUs locales, `--gpu <idx>` y `--licenses` para visualizar avisos de licencias MIT integradas.

- **🧩 Biblioteca Compartida `prisma-upscaler-processing`**:
  - Cómputo unificado en Rust (`processing/`) compartido entre GUI, CLI y Servidor Axum.
  - Validación preventiva de seguridad: límites de imagen hasta 16384×16384 y máximo 32 megapíxeles para evitar saturaciones de VRAM.
  - Semáforo de concurrencia unitario en el servidor Axum para estabilidad térmica y mitigación definitiva de errores por falta de memoria de vídeo (Anti-OOM).

- **🎨 Experiencia Visual en Desktop**:
  - Acceso directo a los nuevos algoritmos espaciales desde el selector de motores y modelos.
  - Habilitación de escala 1x para algoritmos de enfoque y reconstrucción.

- Instalador de Windows modernizado con Inno Setup: pantalla única de entrada, progreso y éxito nativos, tema claro/oscuro automático, instalación por usuario sin elevación y actualización sin instalación paralela.

---

### Distribución Oficial (4 Versiones)

1. **Desktop Instalable (Inno Setup)**: `Prisma_Upscaler_1.0.2-setup.exe`
2. **Desktop Portable (.zip)**: `Prisma_Upscaler_1.0.2_Portable.zip`
3. **CLI Instalable (Inno Setup, registra el CLI en el PATH)**: `Prisma_Upscaler_CLI_1.0.2-setup.exe`
4. **CLI Portable (.zip)**: `Prisma_Upscaler_CLI_1.0.2_Portable.zip`

Archivo de sumas de verificación de los 4 artefactos: `SHA256SUMS.txt`.

---

### 📦 Descargas (Windows x64)

1. **Desktop Instalable**: [Prisma_Upscaler_1.0.2-setup.exe](https://github.com/biglexj/Prisma-Upscaler/releases/download/v1.0.2/Prisma_Upscaler_1.0.2-setup.exe)
2. **CLI Instalable**: [Prisma_Upscaler_CLI_1.0.2-setup.exe](https://github.com/biglexj/Prisma-Upscaler/releases/download/v1.0.2/Prisma_Upscaler_CLI_1.0.2-setup.exe)
3. **Desktop Portable**: [Prisma_Upscaler_1.0.2_Portable.zip](https://github.com/biglexj/Prisma-Upscaler/releases/download/v1.0.2/Prisma_Upscaler_1.0.2_Portable.zip)
4. **CLI Portable**: [Prisma_Upscaler_CLI_1.0.2_Portable.zip](https://github.com/biglexj/Prisma-Upscaler/releases/download/v1.0.2/Prisma_Upscaler_CLI_1.0.2_Portable.zip)

---

### Soporte y Enlaces Oficiales

- **Sitio oficial:** https://www.biglexj.com/
- **GitHub:** https://github.com/biglexj/prisma-upscaler
- **Donaciones:** https://www.biglexj.com/donaciones
- **Buy Me a Coffee:** https://buymeacoffee.com/biglexj
