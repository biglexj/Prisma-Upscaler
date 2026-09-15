# Prisma Upscaler v1.0.1 — Selector de Modelos Unificado

Parche de calidad que consolida el selector de modelos de IA eliminando tarjetas duplicadas, añade nomenclatura explícita a los modelos insignia RealESRGAN y corrige la selección nativa de binarios según la escala elegida.

---

### Novedades destacadas

- **🏷️ Nombres Explícitos en Modelos Insignia**: `RealESRGAN Anime 4x (Arte Digital)` y `RealESRGAN Photo 4x (Fotografía Real)` ya no generan confusión con los modelos compactos de video.
- **🃏 Tarjeta Unificada de AnimeVideo v3**: Las tres variantes nativas (2x, 3x, 4x) ahora aparecen como una sola tarjeta — el selector de escala en la barra lateral elige automáticamente el binario nativo optimizado.
- **⚡ Binario Nativo por Escala**: Para modelos de video compacto, el motor invoca directamente el ejecutable nativo de la escala solicitada en lugar de escalar a 4x y reducir.
- **🧹 Auto-Detección Sin Duplicados**: Los archivos `.bin` de variantes cubiertas por entradas multi-escala ya no aparecen como tarjetas extra en el selector.

---

### Soporte y Enlaces Oficiales

- **Sitio oficial:** https://www.biglexj.com/
- **GitHub:** https://github.com/biglexj/prisma-upscaler
- **Donaciones:** https://www.biglexj.com/donaciones
- **Buy Me a Coffee:** https://buymeacoffee.com/biglexj
