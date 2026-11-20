# 🚀 Prisma Upscaler — v2.0.0

<div align="center">

**Suite de super-resolución e inferencia neuronal de imágenes con aceleración por GPU local (NVIDIA, AMD Radeon e Intel Vulkan) o nodo remoto dedicado (Linux Axum) y clientes nativos para Windows.**

[![Version](https://img.shields.io/badge/version-2.0.0-00C9B9.svg?style=flat-square)](https://github.com/biglexj/Prisma-Upscaler/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](LICENSE)
[![Platform: Windows & Linux](https://img.shields.io/badge/Platform-Windows%2011%20%7C%20Linux%20NVIDIA%20%7C%20AMD%20Radeon-0078d4.svg?style=flat-square)](https://github.com/biglexj/Prisma-Upscaler)
[![Tech Stack](https://img.shields.io/badge/Stack-Rust%20%7C%20GPUI%20%7C%20Axum%20%7C%20NCNN%20Vulkan-orange.svg?style=flat-square)](https://github.com/biglexj/Prisma-Upscaler)

[Novedades](RELEASE_NOTES.md) • [Descargar](https://github.com/biglexj/prisma-upscaler/releases) • [Hoja de Ruta](ROADMAP.md) • [Apoyar el Proyecto](https://www.biglexj.com/donaciones)

</div>

---

## Motores NIS y AMD FSR 1

La GUI Windows, la CLI mínima y el servidor comparten motores NIS y AMD FSR 1
(EASU + RCAS) integrados, con escalas 1–4 y salida PNG. Funcionan sin descargar
modelos NCNN en GPUs con Vulkan/DirectX 12 compatible. También hay adaptadores
opcionales para Visual Enhancer externo en Windows con NVIDIA, sujetos a su
compatibilidad de hardware.

Consulta [motores, CLI local y preparación del servidor](docs/MULTIVENDOR_ENGINES.md)
para compilación, dependencias, comandos, límites y evidencia de pruebas.

## 📸 Capturas de Pantalla

<div align="center">

### Comparador Interactivo Antes / Después (Split-Slider 4K Ultra HD)
<img src="docs/screenshots/03-comparador-antes-despues.png" alt="Comparador interactivo Antes / Después" width="850" />

<br/><br/>

| Pantalla Inicial (DropZone) | Imagen Cargada para Procesar |
| :---: | :---: |
| <img src="docs/screenshots/01-pantalla-principal.png" alt="Pantalla Inicial" width="420" /> | <img src="docs/screenshots/02-imagen-cargada.png" alt="Imagen Cargada" width="420" /> |

<br/>

### Panel de Configuración: Motor NCNN Vulkan Local & Servidor Dedicado
<img src="docs/screenshots/04-configuracion-motor-ia.png" alt="Configuración del Motor de IA" width="720" />

</div>

---

## 🌟 Descripción

**Prisma Upscaler** es una suite moderna y modular de super-resolución de imágenes con redes neuronales convolucionales. Ofrece **dos modalidades de inferencia**:

1. **⚡ Motor Local Vulkan Nativo (1-Clic):** Procesa directamente en tu PC mediante aceleración por hardware Vulkan. Compatible de forma universal con GPUs **NVIDIA**, **AMD Radeon** (incluyendo iGPUs como Radeon 780M / 680M con tiling adaptativo de memoria segura) e **Intel Graphics**, sin dependencias complejas de Python.
2. **🌐 Servidor Dedicado / Nodo Remoto (Linux Axum):** Permite desacoplar el trabajo pesado de inferencia delegándolo de forma transparente a una laptop o nodo secundario equipado con GPU NVIDIA bajo Linux, protegiendo tu estación de trabajo de estrés térmico y saturación de VRAM.

Incluye una aplicación de escritorio para Windows, una CLI en Rust para automatizaciones y un servicio asíncrono en Axum. El desarrollo de la aplicación de escritorio continúa en GPUI. La versión estable v1.0.2 usa Tauri v2 y React 19.

---

## 🏗️ Arquitectura del Sistema

```
┌────────────────────────────────────────────────────────┐
│                  CLIENTES (Windows)                    │
│                                                        │
│   • Prisma Upscaler GUI: Panel de control y preview    │
│   • CLI Terminal: upscale foto.png -s 4 -m anime       │
│   • Módulo Local Prisma: Llamadas directas en 1-clic   │
│     (Configuración compartida, sin abrir GUI)          │
└───────────────┬────────────────────────┬───────────────┘
                │                        │
       [Inferencia Local]        [Inferencia Remota]
      Llamada nativa NCNN       HTTP POST /api/v1/upscale
                │                        │
                ▼                        ▼
┌──────────────────────────┐ ┌──────────────────────────┐
│  MOTOR LOCAL VULKAN      │ │  NODO REMOTO DEDICADO    │
│  (Esta PC Windows)       │ │  (Linux Axum + GPU)      │
│  • NVIDIA / AMD / Intel  │ │  • Semáforo Concurrencia=1│
│  • Tiling Adaptativo 64  │ │  • Daemon systemd        │
│  • Zero-Setup en 1-Clic  │ │  • Hub Aurora Synapse    │
└──────────────────────────┘ └──────────────────────────┘
```

---

## ✨ Características Principales

### ⚡ 1. Motor Local Vulkan Nativo (Zero-Setup en 1-Clic)
- **Aceleración Universal por Hardware:** Compatible de forma nativa en Windows con GPUs **NVIDIA**, **AMD Radeon** (incluyendo iGPUs como Radeon 780M / 680M / Vega) e **Intel Graphics**.
- **Tiling Adaptativo Anti-OOM:** Algoritmo dinámico de teselado que ejecuta la inferencia en bloques seguros (`-t 64` con degradación automática a `-t 32`), previniendo fallos de asignación de memoria Vulkan (`vkAllocateMemory failed`) en GPUs integradas o con memoria compartida.
- **Instalación y Gestión Integrada:** Descarga, verificación y actualización del motor local y modelos neuronales en un solo clic desde el panel de Ajustes, sin requerir Python, PyTorch ni CUDA manual.

### 🖥️ 2. Interfaz de Escritorio Nativa (Windows)
- **Comparador Deslizante Antes/Después:** Visualizador interactivo de pantalla dividida con zoom panorámico de hasta 800% y desplazamiento suave.
- **Procesamiento por Lotes:** Selección de carpetas completas con cola inteligente de trabajo, reporte de tiempos por imagen y apertura directa de la carpeta de resultados.
- **Arrastrar y Soltar Nativo:** Intercepción Win32 OLE de archivos (`.png`, `.jpg`, `.jpeg`, `.webp`) y carpetas.
- **Pegado Rápido con `Ctrl+V`:** Pega capturas de pantalla directamente desde el portapapeles de Windows para procesarlas de inmediato.
- **Auto-actualizador Integrado:** Detección automática y no intrusiva de versiones desde GitHub Releases con descarga del instalador unificado.

### 💻 3. Cliente de Línea de Comandos (`upscale`)
- Binario en Rust ultraligero y autónomo para PowerShell o scripts por lotes.
- Detección automática del servidor mediante la variable de entorno `PRISMA_UPSCALER_URL`.
- Soporte para selección de factores de escala (2x, 3x, 4x) y modelos de IA.
- Instalador automatizado en 1 clic (`install-cli.bat`) que lo registra en el `PATH` de Windows.

### ⚡ 4. Microservicio de Inferencia (Axum + NCNN Vulkan)
- **Seguridad Térmica:** Semáforo que limita estrictamente la inferencia a 1 trabajo a la vez, impidiendo bloqueos por falta de memoria VRAM (OOM) o recalentamiento.
- **Eficiencia Extrema:** Servicio Axum en Rust con consumo inferior a 15 MB de RAM en estado inactivo.
- **Despliegue con un Comando:** Script `install.sh` que descarga binarios, modelos y deja el servicio corriendo como daemon permanente de `systemd`.

### 🌐 5. Ecosistema Biglex (Prisma & Aurora Synapse)
- **Módulo Local para Prisma Media Station**: Prisma Upscaler administra la configuración centralizada del motor (URL, tokens, modelos preferidos). Desde **Prisma**, los usuarios pueden ejecutar super-resolución de fotos o capturas de vídeo en segundo plano sin necesidad de abrir la aplicación gráfica de Prisma Upscaler.
- **Aurora Synapse Hub**: Integración como microservicio neuronal registrado dentro de la plataforma y red de agentes de Aurora para escalado distribuido y telemetría unificada.

---

## 🚀 Guía de Instalación y Uso

### 1. Servidor de Inferencia (Laptop / Nodo Linux con NVIDIA)

Ejecuta en la máquina Linux con GPU NVIDIA:

```bash
# 1. Clonar el repositorio
git clone https://github.com/biglexj/prisma-upscaler.git
cd prisma-upscaler

# 2. Ejecutar instalador automatizado
chmod +x scripts/install.sh
sudo ./scripts/install.sh
```

El script configurará:
- **Puerto predeterminado:** `8085`
- **Servicio systemd:** `prisma-upscaler.service`
- **Configuración:** `/etc/prisma-upscaler/config.toml`

#### Comandos útiles de mantenimiento:
```bash
# Comprobar estado del servicio
sudo systemctl status prisma-upscaler

# Ver logs de inferencia en tiempo real
journalctl -u prisma-upscaler -f

# Reiniciar servicio
sudo systemctl restart prisma-upscaler
```

---

### Operación con Mise (Estándar Ecosistema)

Prisma Upscaler implementa la interfaz universal de tareas mediante Mise:

| Tarea | Propósito |
|---|---|
| `mise dev` o `mise dev gpui` | Iniciar la interfaz GPUI en desarrollo (`desktop-gpui`). |
| `mise dev tauri` | Iniciar la interfaz anterior de Tauri (`desktop`). |
| `mise build` | Compilar frontend web y binarios Cargo sin generar instaladores. |
| `mise release` | Generar instaladores oficiales (GUI y CLI) en `release/` sin publicar. |
| `mise publish` | Publicar en GitHub Releases y sincronizar ficha en Aurora (`--plan` y `--check` sin escritura). |

Opciones de inspección y comprobación:
- `--plan`: Muestra el comando y las operaciones planificadas sin ejecutar procesos ni modificar el sistema (`mise dev --plan`, `mise release --plan`, `mise publish --plan`).
- `--check`: (para `publish`) Verifica el estado del repositorio, rama preview, tags, notas y la presencia e integridad de los instaladores en `release/` sin publicar nada (`mise publish --check`).
- Canal explícito `github`: `mise publish github` (omite la sincronización con la web de Aurora).

### 2. Cliente de Escritorio (Windows)

1. Descarga el instalador oficial o ejecutable desde [GitHub Releases](https://github.com/biglexj/prisma-upscaler/releases).
2. O compila localmente de forma 100% autónoma con PowerShell:
   ```powershell
   .\scripts\publish-local.ps1
   ```
3. Ejecuta el portable: descomprime `release\Prisma_Upscaler_<versión>_Portable.zip` y lanza `prisma-upscaler.exe` (o `prisma-upscaler-desktop.exe`). La carpeta `release/` contiene solo los 4 artefactos oficiales y `SHA256SUMS.txt`.
4. Configura la dirección del servidor en **Ajustes** (icono ⚙️):
   - **Modo Local:** Elige el preset `Local (localhost)` (`http://localhost:8085`).
   - **Modo Remoto / VPS:** Introduce la IP o dominio de tu servidor (`http://tu-servidor-ip:8085` o `https://upscaler.tu-dominio.com`).
   - Para instrucciones completas de instalación local o despliegue en VPS (RunPod, Vast.ai, Hetzner, etc.), consulta la [Guía de Despliegue e Instalación](docs/DEPLOYMENT_GUIDE.md).

---

### 3. Cliente CLI (`prisma-upscaler-cli` / `upscale`)

Puedes invocar el CLI desde cualquier terminal una vez descomprimido el portable `release\Prisma_Upscaler_CLI_<versión>_Portable.zip` (que incluye `upscale.exe`) o instalado el instalador del CLI, que lo registra en el `PATH`:

```powershell
# Comprobar estado del servidor y GPU
upscale --info --server http://localhost:8085

# Escalar una fotografía a 4x (servidor local o remoto)
upscale foto.png --server http://localhost:8085

# Escalar con servidor remoto protegido por token
upscale foto.png -u http://192.168.1.100:8085 -t "tu_token" -s 4 -m realesrgan-x4plus-anime

# Escalar arte digital / anime a 4x con nombre de salida
upscale dibujo.png -s 4 -m digital-art -o dibujo_4k.png
```

> **Consejo:** Define variables de entorno para no tener que especificar `--server` ni `--token` en cada comando:
> ```powershell
> [Environment]::SetEnvironmentVariable("PRISMA_UPSCALER_URL", "http://localhost:8085", "User")
> [Environment]::SetEnvironmentVariable("PRISMA_UPSCALER_TOKEN", "tu_token_opcional", "User")
> ```

---

## 📘 Guía Completa de Despliegue y Conexión

Para una explicación paso a paso sobre cómo instalar las dependencias locales en Windows/Linux o alquilar y configurar un VPS con GPU en la nube (RunPod, Vast.ai, Hetzner, AWS), consulta:

👉 **[docs/DEPLOYMENT_GUIDE.md — Guía de Despliegue, Instalación y Conexión](docs/DEPLOYMENT_GUIDE.md)**

---

## 📡 Especificación de la API REST

El microservicio expone los siguientes endpoints HTTP:

| Método | Endpoint | Descripción |
|---|---|---|
| `GET` | `/health` | Estado del servicio, versión, ID de GPU y trabajos activos |
| `GET` | `/api/v1/models` | Lista de modelos NCNN disponibles y escalas soportadas |
| `POST` | `/api/v1/upscale` | Procesa imagen vía `multipart/form-data` (`image`, `scale`, `model`) |

---

## 📄 Licencia y Atribución

Este proyecto está bajo la Licencia **MIT** — consulta [LICENSE](LICENSE) y [NOTICE.md](NOTICE.md) para más detalles.

Desarrollado con dedicación por **[biglexj](https://github.com/biglexj)** (2026).
