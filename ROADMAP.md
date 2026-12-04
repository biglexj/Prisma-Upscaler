# Prisma Upscaler — Roadmap

Plan de trabajo, objetivos de producto y hoja de ruta estratégica de Prisma Upscaler.

---

## 🔴 Pendientes activos

- [ ] **Publicación de v2.0.0 (GPUI)**. Verificar instaladores y canal de actualizaciones. El código de escritorio se organiza en `src/` y usa la workspace Rust.

- [ ] **Módulo Local para Prisma Media Station (Integración Ecosistema)**
  - Integración nativa de Prisma Upscaler en **Prisma** (reproductor y visor multimedia del ecosistema).
  - Arquitectura desacoplada: **Prisma Upscaler** actúa como panel de administración y configuración (servidor de IA, token de autenticación, modelo preferido, factores de escala por defecto), guardando el estado en la ruta compartida `%LOCALAPPDATA%\biglexj\prisma-upscaler\config.json`.
  - En **Prisma**, se implementa un módulo / comando local ligero (vía Rust Tauri RPC o cliente REST) que invoca directamente el microservicio o el CLI `upscale.exe` en segundo plano.
  - **Uso transparente sin abrir la GUI**: Desde el visor de imágenes o reproductor de vídeo de Prisma, el usuario puede pulsar un botón contextual de *"Mejorar con IA / Super-Resolución"* para escalar la imagen o fotograma actual sin tener que abrir la ventana de Prisma Upscaler obligatoriamente.
- [x] **Vinculación Oficial con Aurora Synapse & Ecosistema Aurora**
  - Registro de Prisma Upscaler como aplicación nativa oficial dentro del launchpad y registro de **Aurora Synapse** (`id: "prisma-upscaler"`, categoría *"IA & Creatividad"*, puerto `8085`, esquemas `prisma-upscaler://`).
  - Clasificador inteligente de intención en Aurora Synapse adaptado para detectar formatos de imagen (`.png`, `.jpg`, `.jpeg`, `.webp`) y despachar automáticamente a Prisma Upscaler.
  - Endpoint HTTP `/synapse` implementado en el microservicio de inferencia para handshake y pings del protocolo.
  - Registro de red LAN (puerto `8085`) y named pipe loopback local (`49286` / `\\.\pipe\prisma-upscaler-synapse-ipc`) estandarizado en la Documentación Core.
- [x] **Unificación de Directorio de Salida (`release/`)**
  - Consolidación absoluta en una única carpeta `release/` para todos los artefactos empaquetados, binarios compilados locales (.exe) y paquetes portables (.zip), eliminando la carpeta `bin/` y previniendo la subida accidental de binarios al control de versiones de Git.
- [ ] **Soporte de Inferencia Local Directa (In-Process)**
  - Opción de ejecutar modelos NCNN Vulkan en Windows directamente dentro del binario local cuando se detecte una GPU compatible (NVIDIA / AMD / Intel Arc) sin necesidad obligatoria del daemon Axum separado.

---

## 🟡 Intermedio (Prioridad Media/Baja)

- [ ] Soporte para modelos de interpolación de fotogramas (RIFE) para vídeos.
- [ ] Monitor en vivo de temperatura y consumo de VRAM en la cabecera de la aplicación.
- [ ] Cola de procesamiento con prioridades y reanudación de lotes interrumpidos.

---

## ⚪ Descartado / En Pausa

- ⏸️ Empaquetado MSI tradicional en Windows (descartado formalmente según las directrices de Core Docs en favor del instalador ejecutable unificado `.exe` y compatibilidad WinGet).

---

## 🟢 Completado
 
- [x] **v1.0.2** — 2026-11-03
  - Motores espaciales oficiales NVIDIA Image Scaling (NIS 1.0.3) y AMD FidelityFX FSR 1 (EASU + RCAS) con escalas 1x a 4x y nitidez ajustable, sin depender de modelos NCNN.
  - Modo local autónomo del CLI (`--local`, `--engine`, `--sharpness`, `--devices`, `--gpu`, `--licenses`).
  - Biblioteca compartida `processing/` que unifica GUI, CLI y servidor Axum, con límites anti-OOM de 16384×16384 px y 32 megapíxeles.
  - Endpoint `/api/v1/engines` en el servidor y catálogo de motores en tiempo real en la GUI.
  - Integración opcional con Visual Enhancer externo en Windows (DLSS Neural Rendering y RTX Video Super Resolution), sin redistribuir componentes de terceros.
  - Instalador oficial de Windows migrado de NSIS a Inno Setup (plantilla Biglex Modern 2.0), con los 4 artefactos oficiales y `SHA256SUMS.txt` en `release/`.
  - Atribuciones y licencias de terceros centralizadas en `THIRD_PARTY_NOTICES.md`.
- [x] **v1.0.1** — 2026-09-17
  - Activación universal de factores de escala 2x y 3x con inferencia nativa y remuestreo Lanczos3.
  - Ordenamiento canónico y nomenclatura explícita de los 5 modelos principales (`RealESRGAN Anime 4x (Arte Digital)`, `RealESRGAN Photo 4x (Fotografía Real)`, `UltraSharp 4x`, `Remacri 4x`, `UltraMix Balanced 4x`).
  - Catálogo de modelos opcionales de la comunidad con enlaces directos a OpenModelDB y Hugging Face, y descarga bajo demanda en 1-clic.
  - Asistente de instalación que descarga exclusivamente los 5 modelos oficiales base evitando saturación de disco.
  - Aislamiento estricto del distintivo DEV exclusivo para desarrollo y depuración.
- [x] **v1.0.0** — 2026-09-14
  - Lanzamiento estable v1.0.0 de Prisma Upscaler.
  - Corrección de división por teselas en 2x y 3x mediante escalado nativo 4x y remuestreo Lanczos3 de alta fidelidad.
  - Soporte completo para pegar capturas de portapapeles (`Ctrl+V`) con materialización segura en disco y guardado automático en `Imágenes/Prisma Upscaler`.
  - Nueva función de copia rápida al portapapeles (`Ctrl+C` y botón en barra de herramientas del comparador).
  - Centralización y sincronización automática de instaladores y binarios a `release/`.
  - Integración y compatibilidad con el ecosistema Aurora Synapse.
- [x] **v0.1.0** — 2026-09-13
  - Lanzamiento inicial del ecosistema Prisma Upscaler.
  - Microservicio en Rust Axum con protección térmica y anti-OOM.
  - Cliente de escritorio en Tauri v2 + React 19 con comparador antes/después y soporte por lotes.
  - Cliente CLI en Rust para Windows (`upscale`).
  - Auto-actualizador desde GitHub Releases con alertas no intrusivas.
  - Empaquetado con instalador NSIS y scripts estándar de release.
