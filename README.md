# 🚀 Prisma Upscaler

> **Microservicio y CLI en Rust para escalado e inferencia de imágenes con IA en GPU remota (NVIDIA Vulkan / NCNN).**

Este proyecto permite desacoplar la carga pesada de inferencia de tu estación de trabajo (ej. Windows con AMD u otro hardware) delegando el procesamiento a un nodo o laptop dedicada con GPU NVIDIA y Linux sin sobrecalentarla ni saturar su memoria.

---

## 🏗️ Arquitectura del Sistema

```
┌────────────────────────────────────────────────────────┐
│                   CLIENTE (Windows)                    │
│                                                        │
│   • CLI: prisma-upscaler-cli foto.png -s 4            │
│   • O integración futura con Prisma (fetch HTTP)       │
└─────────────────────────┬──────────────────────────────┘
                          │
                   HTTP POST /api/v1/upscale
                   (Multipart stream de imagen)
                          │
                          ▼
┌────────────────────────────────────────────────────────┐
│                SERVIDOR (Laptop Linux)                 │
│                                                        │
│   • Rust Axum Daemon (~10 MB RAM en reposo)           │
│   • Semáforo de Concurrencia = 1 (Anti-OOM / Térmico) │
│   • upscayl-bin / realesrgan-ncnn-vulkan (GPU Nvidia)  │
└────────────────────────────────────────────────────────┘
```

---

## ⚡ 1. Instalación en la Laptop (Linux + NVIDIA)

En tu laptop con Linux (Ubuntu, Debian, Arch o Fedora) y tarjeta NVIDIA:

### Paso 1: Clonar el repositorio
```bash
git clone https://github.com/biglexj/prisma-upscaler.git
cd prisma-upscaler
```

### Paso 2: Ejecutar el instalador automatizado
El script descarga el motor NCNN, los modelos, compila el servidor en Rust y lo deja configurado como servicio `systemd` permanente:
```bash
chmod +x scripts/install.sh
sudo ./scripts/install.sh
```

El script dejará el servicio corriendo en segundo plano:
- **Puerto:** `8085`
- **Servicio systemd:** `prisma-upscaler.service`
- **Configuración:** `/etc/prisma-upscaler/config.toml`

### Comandos de mantenimiento útiles en Linux:
```bash
# Ver estado del servicio
sudo systemctl status prisma-upscaler

# Ver logs de inferencia en tiempo real
journalctl -u prisma-upscaler -f

# Reiniciar servicio
sudo systemctl restart prisma-upscaler
```

---

## 💻 2. Uso desde tu PC de Trabajo (Windows)

### Opción A: Con el CLI en Rust (`prisma-upscaler-cli`)

Compila el cliente en tu PC o usa el binario:
```bash
cargo build --release -p prisma-upscaler-cli
```

#### Comprobar conexión y estado de la GPU:
```bash
prisma-upscaler-cli --info --server http://192.168.1.50:8085
```

#### Escalar una imagen:
```bash
# Escalar 4x con modelo de fotografía general
prisma-upscaler-cli mi_foto.png --server http://192.168.1.50:8085

# Escalar arte digital / anime
prisma-upscaler-cli dibujo.png -s 4 -m digital-art --server http://192.168.1.50:8085 -o dibujo_4k.png
```

> **Tip:** Puedes definir la variable de entorno en tu PowerShell para no escribir `--server` cada vez:
> ```powershell
> $env:PRISMA_UPSCALER_URL = "http://192.168.1.50:8085"
> ```

---

## 📡 3. Especificación de la API (Para integración con Prisma)

Cualquier cliente puede consumir el servicio mediante llamadas HTTP estándar:

### `GET /health`
Devuelve el estado de disponibilidad del motor y la GPU:
```json
{
  "status": "ready",
  "service": "prisma-upscaler-server",
  "version": "0.1.0",
  "gpu_id": 0,
  "active_jobs": 0,
  "max_concurrency": 1,
  "engine_ready": true,
  "models_ready": true
}
```

### `GET /api/v1/models`
Lista los modelos disponibles (`realesrgan-x4plus`, `realesrgan-x4plus-anime`, `remacri`, `ultrasharp`, `ultramix_balanced`).

### `POST /api/v1/upscale`
- **Headers:** `X-Prisma-Token` (si se configuró token).
- **Body:** `multipart/form-data`:
  - `image`: Archivo binario (PNG, JPG, WEBP).
  - `scale`: `2`, `3` o `4` (número entero).
  - `model`: Nombre del modelo (ej. `realesrgan-x4plus`, `digital-art`).
- **Respuesta:** Archivo binario `image/png` con la imagen escalada en alta resolución.

---

## 🔒 4. Seguridad y Protección de Hardware

1. **Semáforo Atómico:** El servidor procesa estrictamente una tarea a la vez (`max_concurrency = 1`). Esto evita picos de VRAM y estrangulamiento térmico en la GPU de la laptop.
2. **Red Privada:** Diseñado para operar en red local (LAN) o a través de **Tailscale** / túnel privado. Si se expone en red compartida, se recomienda activar `api_token` en `/etc/prisma-upscaler/config.toml`.

---

## 📜 Licencia & Autoría

- **Autor:** [biglexj](https://github.com/biglexj) (2026)
- **Licencia:** MIT
