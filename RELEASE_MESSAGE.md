# Prisma Upscaler v1.0.0 — Super-Resolución Neuronal de Precisión

Prisma Upscaler llega a su versión oficial 1.0.0 unificando super-resolución por IA con aceleración GPU local (NVIDIA, AMD Radeon e Intel Vulkan) y nodo remoto dedicado (Linux Axum), con un selector de modelos limpio y sin duplicados, nomenclatura explícita de modelos RealESRGAN y selección nativa de binarios según la escala elegida.

---

### Novedades destacadas

- **🏷️ Modelos Claramente Identificados**: `RealESRGAN Anime 4x (Arte Digital)` y `RealESRGAN Photo 4x (Fotografía Real)` encabezan el selector sin ambigüedad con los modelos de video compacto.
- **🃏 Selector Sin Tarjetas Duplicadas**: `RealESR AnimeVideo v3` aparece como una sola tarjeta con escalas 2x/3x/4x — el selector de escala invoca automáticamente el binario nativo optimizado.
- **⚡ Motor Local NCNN Vulkan (Zero-Setup)**: Inferencia directa en Windows sin Python ni servidores externos. Soporte universal para GPUs **NVIDIA**, **AMD Radeon** e **Intel**.
- **🛡️ Tiling Adaptativo Anti-OOM**: Teselado dinámico para estabilidad total en GPUs integradas (Radeon 780M / 680M / Intel Iris).
- **🎯 Escalado de Precisión 2x y 3x**: Remuestreo Lanczos3 sin costuras ni particiones por teselas.
- **📋 Portapapeles Bidireccional**: Pega con `Ctrl+V` y copia el resultado con `Ctrl+C`.
- **🔄 Auto-Actualizador Integrado**: Comprobación silenciosa al inicio y alertas interactivas.

---

### Soporte y Enlaces Oficiales

- **Sitio oficial:** https://www.biglexj.com/
- **GitHub:** https://github.com/biglexj/prisma-upscaler
- **Donaciones:** https://www.biglexj.com/donaciones
- **Buy Me a Coffee:** https://buymeacoffee.com/biglexj
