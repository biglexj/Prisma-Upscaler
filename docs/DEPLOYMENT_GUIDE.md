# Guía de Despliegue, Instalación y Conexión — Prisma Upscaler

> **Arquitectura Híbrida Multiplataforma**: Prisma Upscaler está diseñado para ser flexible y desacoplado. La interfaz gráfica nativa (Tauri v2 + React 19) y el cliente de terminal (CLI en Rust) actúan como clientes ultraligeros que pueden conectarse indistintamente a un **motor local en tu propia PC** o a un **servidor remoto / VPS con GPU en la nube o en tu red local**.

---

## 📑 Tabla de Contenidos
1. [Resumen de Arquitectura](#resumen-de-arquitectura)
2. [Modalidad 1: Ejecución 100% Local (Tu propia PC)](#modalidad-1-ejecución-100-local-tu-propia-pc)
   - [Instalación en Windows](#instalación-en-windows)
   - [Instalación en Linux](#instalación-en-linux)
   - [Conexión de la App en Modo Local](#conexión-de-la-app-en-modo-local)
3. [Modalidad 2: Servidor Remoto / VPS en la Nube](#modalidad-2-servidor-remoto--vps-en-la-nube)
   - [¿Cuándo utilizar un servidor remoto?](#cuándo-utilizar-un-servidor-remoto)
   - [Proveedores de VPS / Cloud GPU Recomendados](#proveedores-de-vps--cloud-gpu-recomendados)
   - [Instalación Automatizada en Servidor Linux](#instalación-automatizada-en-servidor-linux)
   - [Configuración de Seguridad y Token](#configuración-de-seguridad-y-token)
   - [Servicio Desatendido con Systemd (24/7)](#servicio-desatendido-con-systemd-247)
   - [Estrategias de Conexión Segura (LAN, Tailscale, HTTPS)](#estrategias-de-conexión-segura)
4. [Cómo Conectar tus Clientes](#cómo-conectar-tus-clientes)
   - [Desde Prisma Upscaler Desktop GUI](#desde-prisma-upscaler-desktop-gui)
   - [Desde Prisma Upscaler CLI](#desde-prisma-upscaler-cli)
5. [Diagnóstico y Preguntas Frecuentes](#diagnóstico-y-preguntas-frecuentes)

---

## Resumen de Arquitectura

```
┌─────────────────────────────────────────────────────────────┐
│                 CLIENTE (Windows / Linux)                   │
│  • Prisma Upscaler Desktop GUI (Tauri v2 + React 19)        │
│  • Prisma Upscaler CLI (Rust Nativo)                        │
└──────────────────────────────┬──────────────────────────────┘
                               │
            HTTP / REST API    │  (Multipart Upload / Streaming)
            Puerto 8085        │  (Opcional: Header X-Prisma-Token)
                               ▼
┌─────────────────────────────────────────────────────────────┐
│              MOTOR DE INFERENCIA (Local o Remoto)           │
│  • prisma-upscaler-server (Daemon Axum en Rust)             │
│  • Semáforo de concurrencia = 1 (Anti-OOM y control térmico)│
│  • Real-ESRGAN / NCNN Vulkan sobre GPU (NVIDIA, AMD, Intel) │
│  • Modelos: RealESRGAN-x4plus, Anime, UltraSharp, Remacri   │
└─────────────────────────────────────────────────────────────┘
```

---

## Modalidad 1: Ejecución 100% Local (Tu propia PC)

Ideal si tu ordenador de trabajo cuenta con una GPU dedicada (NVIDIA RTX/GTX, AMD Radeon o Intel Arc) compatible con Vulkan y deseas procesar todo sin salir de tu equipo.

### Instalación en Windows

1. **Requisitos:**
   - Controladores de GPU actualizados con soporte Vulkan.
   - [Rust / Cargo](https://rustup.rs/) (solo necesario si compilas el servidor desde código fuente).

2. **Configuración Automatizada (Recomendado):**
   Ejecuta el script de configuración en PowerShell desde la raíz del repositorio:
   ```powershell
   .\scripts\setup-local-engine.ps1
   ```
   Este script:
   - Descarga automáticamente el motor oficial `realesrgan-ncnn-vulkan` precompilado para Windows.
   - Extrae los modelos neuronales optimizados en la carpeta `engine/`.
   - Genera el archivo `config.local.toml`.

3. **Iniciar el Servidor Local:**
   ```powershell
   $env:PRISMA_CONFIG_FILE = "config.local.toml"
   cargo run -p prisma-upscaler-server --release
   ```
   *El servidor quedará escuchando en `http://127.0.0.1:8085`.*

### Instalación en Linux

Si tu sistema operativo principal es Linux (Ubuntu, Debian, Arch, Fedora):

```bash
# 1. Instalar librerías de Vulkan
sudo apt update && sudo apt install -y libvulkan1 vulkan-tools build-essential

# 2. Ejecutar instalador
sudo ./scripts/install.sh
```

### Conexión de la App en Modo Local

1. Abre **Prisma Upscaler Desktop** (`prisma-upscaler.exe`).
2. Abre **Ajustes** (icono de engranaje ⚙️).
3. Haz clic en el botón de preset **`Local (localhost)`**, asegurándote de que la URL sea:
   ```text
   http://localhost:8085
   ```
4. Pulsa **Probar** y luego **Guardar**. Verás el indicador verde de **"Listo"**.

---

## Modalidad 2: Servidor Remoto / VPS en la Nube

### ¿Cuándo utilizar un servidor remoto?
- **Portátiles y equipos ligeros:** Escala imágenes ultra pesadas sin recalentar tu laptop, sin activar ventiladores y sin agotar tu batería.
- **Sin GPU potente en local:** Si tu máquina principal tiene gráficos integrados o poca VRAM, puedes delegar el procesamiento a un servidor con una GPU potente.
- **Servidor doméstico dedicado:** Si tienes una torre o laptop secundaria con Linux y GPU NVIDIA en casa (la configuración canónica del autor).

### Proveedores de VPS / Cloud GPU Recomendados

Si no dispones de una máquina física secundaria, puedes alquilar una instancia con GPU por horas o mensual:

| Proveedor | Tipo | Coste Aprox. | Casos de Uso |
|---|---|---|---|
| **RunPod** | Cloud GPU (Community / Secure) | ~$0.20 - $0.40 / hora | Ideal para instancias bajo demanda con RTX 3070 / 4090 |
| **Vast.ai** | GPU Marketplace | ~$0.15 - $0.30 / hora | Opciones muy económicas de GPU NVIDIA |
| **Hetzner** | VPS / Subasta de Servidores | ~$40 - $70 / mes | Excelente para servidores dedicados 24/7 en Europa |
| **Lambda Labs** | Cloud GPU dedicada | ~$0.50 / hora | Servidores de alto rendimiento con A10 / RTX 6000 |

### Instalación Automatizada en Servidor Linux

En tu servidor Linux (Ubuntu 22.04 / 24.04 recomendado) con drivers NVIDIA instalados:

```bash
# 1. Clonar el repositorio en el servidor
git clone https://github.com/biglexj/prisma-upscaler.git
cd prisma-upscaler

# 2. Ejecutar el instalador como superusuario
sudo ./scripts/install.sh
```

El script se encargará automáticamente de:
- Verificar la presencia de tu GPU mediante `nvidia-smi`.
- Instalar `libvulkan1`, `vulkan-tools` y herramientas de compilación.
- Descargar el motor `realesrgan-ncnn-vulkan` oficial y los modelos neuronales en `/opt/prisma-upscaler/`.
- Compilar `prisma-upscaler-server` en modo release e instalarlo en `/usr/local/bin/`.
- Configurar el servicio systemd y arrancar el servidor en el puerto `8085`.

### Configuración de Seguridad y Token

Para evitar accesos no autorizados a tu servidor en la nube o en la red:

1. Edita el archivo de configuración en el servidor:
   ```bash
   sudo nano /etc/prisma-upscaler/config.toml
   ```
2. Define un token secreto de tu elección en `api_token`:
   ```toml
   host = "0.0.0.0"
   port = 8085
   api_token = "tu_clave_secreta_super_segura_2026"
   upscayl_bin = "/opt/prisma-upscaler/bin/upscayl-bin"
   models_dir = "/opt/prisma-upscaler/models"
   gpu_id = 0
   max_concurrency = 1
   process_timeout_secs = 180
   ```
3. Reinicia el servicio para aplicar los cambios:
   ```bash
   sudo systemctl restart prisma-upscaler
   ```

### Servicio Desatendido con Systemd (24/7)

El servicio se gestiona mediante comandos estándar de systemd:

```bash
# Ver estado y logs en tiempo real
sudo systemctl status prisma-upscaler
sudo journalctl -u prisma-upscaler -f

# Reiniciar o detener el servicio
sudo systemctl restart prisma-upscaler
sudo systemctl stop prisma-upscaler
```

### Estrategias de Conexión Segura

#### Opción A: Red Local (LAN Doméstica)
Si el servidor está en la misma red Wi-Fi o cableada de tu casa:
- Dirección: `http://192.168.x.xxx:8085` (sustituye por la IP local de tu máquina Linux obtenida con `ip a`).

#### Opción B: VPN Mesh con Tailscale (¡La más recomendada!)
Permite conectar tu PC con el servidor remoto o VPS desde cualquier parte del mundo **sin abrir puertos en el router** y con cifrado WireGuard de extremo a extremo:
1. Instala [Tailscale](https://tailscale.com/) en tu servidor y en tu PC Windows.
2. Ambos dispositivos obtendrán una IP privada segura de Tailscale (ej. `100.x.y.z`).
3. En la app o CLI, usa directamente: `http://100.x.y.z:8085` con tu Token de seguridad.

#### Opción C: Nginx Reverse Proxy con HTTPS (Dominio Propio)
Si posees un dominio (ej. `upscaler.tu-dominio.com`):
1. Configura un proxy inverso con Nginx apuntando a `http://127.0.0.1:8085`.
2. Obtén un certificado SSL gratuito con `certbot --nginx`.
3. Conéctate vía `https://upscaler.tu-dominio.com` con tu Token de seguridad.

---

## Cómo Conectar tus Clientes

### Desde Prisma Upscaler Desktop GUI

1. Pulsa sobre el icono de **Ajustes** (⚙️) en la barra superior.
2. Elige el modo según tu entorno:
   - **Local:** Clic en `Local (localhost)` -> `http://localhost:8085`.
   - **Remoto / VPS:** Clic en `Remoto / VPS` e introduce la URL (ej. `http://192.168.1.100:8085`, `http://100.x.y.z:8085` o `https://upscaler.tu-dominio.com`).
3. Si configuraste un `api_token`, ingrésalo en el campo **Token de Autenticación**.
4. Pulsa **Probar**: Si el servidor responde, se mostrará el icono verde de verificación con la GPU activa.
5. Pulsa **Guardar Configuración**.

### Desde Prisma Upscaler CLI

Puedes especificar el servidor por comando o dejarlo configurado en tu terminal:

```powershell
# 1. Ejecución puntual con parámetros
upscale.exe foto.png -u http://192.168.1.100:8085 -t "tu_token" -s 4 -m realesrgan-x4plus-anime

# 2. Configurar variables de entorno permanentes en PowerShell
[Environment]::SetEnvironmentVariable("PRISMA_UPSCALER_URL", "http://192.168.1.100:8085", "User")
[Environment]::SetEnvironmentVariable("PRISMA_UPSCALER_TOKEN", "tu_token", "User")

# 3. Tras definir las variables, escala directamente sin escribir la URL:
upscale.exe foto.png
upscale.exe C:\MisImagenes\ --output C:\Escaladas\
```

---

## Diagnóstico y Preguntas Frecuentes

### 1. ¿Por qué el servidor se queda en estado "offline" o "degraded"?
- **Offline:** Comprueba que el proceso `prisma-upscaler-server` esté en ejecución y que ningún cortafuegos (`ufw` o Firewall de Windows) esté bloqueando el puerto 8085.
- **Degraded:** Indica que el binario del motor (`upscayl_bin`) o la carpeta de modelos (`models_dir`) no existen en las rutas especificadas en `config.toml`.

### 2. ¿Cómo compruebo si mi GPU está siendo utilizada?
En el servidor Linux, abre una terminal y ejecuta:
```bash
watch -n 1 nvidia-smi
```
Al lanzar una tarea de escalado, verás que la utilización de GPU y la memoria VRAM aumentan durante los segundos de inferencia.

### 3. ¿Puedo procesar varias imágenes a la vez?
Prisma Upscaler implementa un semáforo de concurrencia estricto de valor `1` por GPU en el servidor. Esto previene saturación de VRAM (*Out of Memory* / OOM) y evita thermal throttling. Las tareas adicionales enviadas (por lotes o por varios clientes) entran en cola ordenada y se procesan una tras otra a máxima velocidad.

## Motores espaciales y versión mínima

Para la implementación compartida NIS/AMD FSR 1 y el servidor sin GUI consulta
[MULTIVENDOR_ENGINES.md](MULTIVENDOR_ENGINES.md). No requiere los modelos NCNN
descritos en esta guía. Ahora `ready` también puede indicar disponibilidad
espacial; `engine_ready`/`models_ready` siguen describiendo NCNN.
