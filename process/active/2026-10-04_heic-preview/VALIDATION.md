# Validación

La firma del archivo 33dc051e408adc59c0df6d37d11306a2.png contiene `ftypheic`.
ImageMagick identify confirma HEIC, 886×1758, 8 bits sRGB.
El escaneo de cabeceras de los 143 archivos de TikTok detectó 112 con marca
principal heic, 18 con mif1 (HEIF), 10 WebP/RIFF, 1 JPEG y 2 PNG.
El nombre/extensión no representa su formato real.

Pruebas iniciales: detección de HEIF, JPEG disfrazado de PNG y rechazo de
contenido corrupto correctos. Compilación TypeScript/Vite correcta.
La primera prueba comparó codificaciones PNG distintas y se corrigió para
comparar los píxeles decodificados.

Validación final:

- `cargo test -p prisma-upscaler-processing image_io -- --nocapture`:
  dos pruebas correctas, una de integración ignorada por requerir un archivo
  HEIC real y el decodificador externo.
- Prueba de integración ejecutada aparte con `PRISMA_TEST_HEIC` apuntando al
  archivo de la captura: correcta. MIME PNG, 886×1758, píxeles idénticos entre
  vista previa y PNG normalizado, original intacto.
- Copia compatible en `temp/spatial-validation/tiktok-compatible.png`:
  1729370 bytes; inspección visual correcta con view_image.
- `cargo check -p prisma-upscaler-desktop -p prisma-upscaler-cli -p prisma-upscaler-server`:
  correcto.
- `cargo build -p prisma-upscaler-cli`: correcto.
- CLI local FSR1 2× sobre el original HEIC disfrazado de PNG: correcta,
  Radeon 780M Vulkan, salida PNG RGBA8 de 1772×3516, 7.77 segundos en esta prueba.
- `npm run build` y `git diff --check`: correctos.

La app instalada sigue mostrando v1.0.1 y no se reemplazó. La comprobación
interactiva no llegó a abrir la copia: Computer Use rechazó el clic por una
ventana WebView superpuesta de la instancia de desarrollo. Se cerró únicamente
la instancia instalada iniciada para esta comprobación; se conservó la de
desarrollo ya existente. No hay prueba del flujo completo en la GUI instalada.
No se desplegó el cambio en el servidor remoto.
