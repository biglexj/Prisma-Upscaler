#!/usr/bin/env bash
# ==============================================================================
# Prisma Upscaler - Instalador Automático para Servidor Linux (NVIDIA / Vulkan)
# Autor: biglexj
# ==============================================================================

set -e

CYAN='\033[0;36m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

echo -e "${CYAN}=====================================================${NC}"
echo -e "${CYAN}   🚀 PRISMA UPSCALER - INSTALADOR DE SERVIDOR       ${NC}"
echo -e "${CYAN}=====================================================${NC}"

# 1. Comprobar permisos de root
if [ "$EUID" -ne 0 ]; then
  echo -e "${RED}[ERROR] Este script requiere privilegios de superusuario (root).${NC}"
  echo -e "Por favor, ejecútalo con: ${YELLOW}sudo ./scripts/install.sh${NC}"
  exit 1
fi

# 2. Comprobar soporte de NVIDIA
echo -e "\n${YELLOW}[1/6] Comprobando GPU NVIDIA...${NC}"
if command -v nvidia-smi &> /dev/null; then
  NVIDIA_NAME=$(nvidia-smi --query-gpu=name --format=csv,noheader | head -n 1)
  echo -e "${GREEN}✓ GPU Detectada:${NC} $NVIDIA_NAME"
else
  echo -e "${YELLOW}[AVISO] nvidia-smi no encontrado. Asegúrate de tener los drivers NVIDIA instalados.${NC}"
fi

# 3. Instalar dependencias del sistema
echo -e "\n${YELLOW}[2/6] Instalando dependencias de Vulkan y librerías...${NC}"
if command -v apt-get &> /dev/null; then
  apt-get update -qq
  apt-get install -y -qq libvulkan1 vulkan-tools wget curl unzip tar build-essential
elif command -v pacman &> /dev/null; then
  pacman -Sy --noconfirm vulkan-icd-loader vulkan-tools wget curl unzip tar base-devel
elif command -v dnf &> /dev/null; then
  dnf install -y vulkan-loader vulkan-tools wget curl unzip tar gcc
fi

# 4. Crear directorios en /opt/prisma-upscaler
echo -e "\n${YELLOW}[3/6] Configurando directorios en /opt/prisma-upscaler...${NC}"
INSTALL_DIR="/opt/prisma-upscaler"
mkdir -p "$INSTALL_DIR/bin"
mkdir -p "$INSTALL_DIR/models"
mkdir -p "/etc/prisma-upscaler"

# 5. Descargar motor NCNN Vulkan y modelos oficiales
echo -e "\n${YELLOW}[4/6] Descargando motor de escalado NCNN Vulkan...${NC}"
ENGINE_URL="https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-ubuntu.zip"
TMP_ZIP="/tmp/realesrgan-engine.zip"

if [ ! -f "$INSTALL_DIR/bin/upscayl-bin" ]; then
  echo "Descargando binario y modelos base desde GitHub..."
  curl -L "$ENGINE_URL" -o "$TMP_ZIP"
  unzip -q -o "$TMP_ZIP" -d /tmp/engine_extracted
  
  # Instalar binario
  cp /tmp/engine_extracted/realesrgan-ncnn-vulkan "$INSTALL_DIR/bin/upscayl-bin"
  chmod +x "$INSTALL_DIR/bin/upscayl-bin"
  
  # Instalar modelos
  cp -r /tmp/engine_extracted/models/* "$INSTALL_DIR/models/"
  rm -rf "$TMP_ZIP" /tmp/engine_extracted
  echo -e "${GREEN}✓ Motor y modelos base instalados exitosamente en $INSTALL_DIR${NC}"
else
  echo -e "${GREEN}✓ El motor $INSTALL_DIR/bin/upscayl-bin ya está presente.${NC}"
fi

# 6. Compilar o instalar el servidor Rust
echo -e "\n${YELLOW}[5/6] Compilando e instalando prisma-upscaler-server...${NC}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

# Asegurar toolchain stable en rustup (tanto root como usuario sudo)
if command -v rustup &> /dev/null; then
  rustup default stable 2>/dev/null || true
fi

if [ -n "$SUDO_USER" ] && id "$SUDO_USER" &>/dev/null; then
  if sudo -u "$SUDO_USER" command -v rustup &>/dev/null; then
    sudo -u "$SUDO_USER" rustup default stable 2>/dev/null || true
  fi
fi

# Detectar comando de cargo adecuado
BUILD_CMD="cargo build --release -p prisma-upscaler-server"
if [ -n "$SUDO_USER" ] && sudo -u "$SUDO_USER" command -v cargo &>/dev/null; then
  BUILD_CMD="sudo -u $SUDO_USER cargo build --release -p prisma-upscaler-server"
fi

# Si ya existe el binario pre-compilado, usarlo directamente
if [ -f "$PROJECT_ROOT/target/release/prisma-upscaler-server" ]; then
  echo -e "${GREEN}✓ Usando binario pre-compilado en target/release${NC}"
  cp "$PROJECT_ROOT/target/release/prisma-upscaler-server" "/usr/local/bin/prisma-upscaler-server"
  chmod +x "/usr/local/bin/prisma-upscaler-server"
  echo -e "${GREEN}✓ Binario instalado en /usr/local/bin/prisma-upscaler-server${NC}"
elif command -v cargo &> /dev/null || ([ -n "$SUDO_USER" ] && sudo -u "$SUDO_USER" command -v cargo &>/dev/null); then
  echo "Compilando binario de servidor con Cargo (Release)..."
  cd "$PROJECT_ROOT"
  eval "$BUILD_CMD"
  cp "$PROJECT_ROOT/target/release/prisma-upscaler-server" "/usr/local/bin/prisma-upscaler-server"
  chmod +x "/usr/local/bin/prisma-upscaler-server"
  echo -e "${GREEN}✓ Binario instalado en /usr/local/bin/prisma-upscaler-server${NC}"
else
  echo -e "${RED}[ERROR] Cargo / Rust no está instalado en este sistema.${NC}"
  echo "Puedes instalar Rust ejecutando: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

# Configuración
if [ ! -f "/etc/prisma-upscaler/config.toml" ]; then
  echo "Generando archivo de configuración en /etc/prisma-upscaler/config.toml..."
  cat <<EOF > /etc/prisma-upscaler/config.toml
host = "0.0.0.0"
port = 8085
api_token = ""
upscayl_bin = "/opt/prisma-upscaler/bin/upscayl-bin"
models_dir = "/opt/prisma-upscaler/models"
gpu_id = 0
max_concurrency = 1
process_timeout_secs = 180
EOF
fi

# 7. Configurar servicio systemd
echo -e "\n${YELLOW}[6/6] Configurando servicio systemd para inicio automático...${NC}"
cat <<EOF > /etc/systemd/system/prisma-upscaler.service
[Unit]
Description=Prisma Upscaler Server Daemon (NVIDIA Vulkan AI Service)
After=network.target

[Service]
Type=simple
User=root
WorkingDirectory=/opt/prisma-upscaler
Environment=PRISMA_CONFIG_FILE=/etc/prisma-upscaler/config.toml
ExecStart=/usr/local/bin/prisma-upscaler-server
Restart=always
RestartSec=5
LimitNOFILE=65536

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
systemctl enable prisma-upscaler
systemctl restart prisma-upscaler

# Verificar estado
sleep 2
echo -e "\n${GREEN}=====================================================${NC}"
echo -e "${GREEN}  🎉 ¡INSTALACIÓN COMPLETADA AL 10,000 MILLONES %!   ${NC}"
echo -e "${GREEN}=====================================================${NC}"

LOCAL_IP=$(hostname -I | awk '{print $1}')
echo -e "El servicio está activo y escuchando en:"
echo -e "  🌐 Local : ${CYAN}http://localhost:8085${NC}"
echo -e "  🌐 Red   : ${CYAN}http://${LOCAL_IP}:8085${NC}"
echo -e "\nPara probar el estado desde tu PC o terminal ejecuta:"
echo -e "  ${YELLOW}curl http://${LOCAL_IP}:8085/health${NC}"
echo -e "\nLogs en tiempo real:"
echo -e "  ${YELLOW}journalctl -u prisma-upscaler -f${NC}"
