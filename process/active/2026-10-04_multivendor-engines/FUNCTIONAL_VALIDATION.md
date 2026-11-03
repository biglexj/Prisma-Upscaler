# Validación funcional de motores compartidos

Fecha: 2026-10-04. Windows detecta AMD Radeon 780M Graphics. Rama: `preview`.
Estas pruebas locales no establecen compatibilidad ni rendimiento del servidor
físico remoto.

## Pruebas ejecutadas

- `cargo test -p prisma-upscaler-processing -- --include-ignored --nocapture`:
  validación de parámetros, compilación de shaders oficiales y prueba GPU real
  de NIS/FSR1 a escalas 1–4. Imagen 17×13, color constante RGBA
  (80,120,160,97); dimensiones correctas, canales con tolerancia de 2 unidades
  y rechazo de sobrescritura. Tres pruebas correctas (antes de añadir el caso
  adicional de negro/blanco).
- `cargo test -p prisma-upscaler-processing gpu_black_and_white_small_images -- --ignored --nocapture`:
  prueba GPU adicional correcta. Negro transparente 1×1 y blanco opaco 1×17,
  motores NIS/FSR1 a 1× y 4×, nitidez máxima. Comprueba bordes mínimos y evita
  regresiones por negro o dimensiones de un píxel.
- CLI local: NIS 2× y FSR1 2× sobre PNG 97×65; resultados 194×130.
- CLI remota contra servidor temporal propio `127.0.0.1:18085`: FSR1 3× y
  NIS 4×, resultados 291×195 y 388×260. No había binario/modelos NCNN.
- En los resultados final-local-fsr1/final-remote-nis se verificó alfa 0 en
  esquina y 255 en centro con System.Drawing, además de dimensiones.
- API: escala 0 → HTTP 400; motor `fsr4` → HTTP 400; `dlss-nr` a escala 1
  sobre AMD → HTTP 422. Catálogo: NIS/FSR1 disponibles, NCNN/NR/RTX Video
  no disponibles. Salud `ready`, trabajos activos 0, concurrencia 1.
- CLI: salida existente → código 1 sin sobrescribir; `--licenses` muestra
  los avisos de terceros embebidos.
- CLI por lotes con un PNG válido y otro corrupto: conserva el resultado
  válido, informa 1 correcta/1 fallida y devuelve código 1.
- `cargo build -p prisma-upscaler-server -p prisma-upscaler-cli -p prisma-upscaler-desktop`:
  correcto. Los paquetes server/cli pueden compilarse sin Tauri ni Node.
- `npm run build`: TypeScript y Vite correctos. Advertencia de importación
  estática/dinámica de la API window de Tauri, sin fallo de construcción.
- Navegador de desarrollo: GUI conectada al servidor propio de prueba,
  selector NIS/AMD FSR1 con escalas 1–4 y selección de FSR1 comprobada.
  Captura local `temp/spatial-validation/ui-motores.jpg`, ignorada por Git.

Los artefactos de prueba quedan en `temp/spatial-validation/`, sin modificar
las imágenes del usuario. El servidor de prueba se detuvo al terminar.

## Límites de la evidencia

La compilación conjunta pasó antes de los últimos ajustes de avisos de licencia.
La recompilación final falló por falta de espacio en D: (errores de linker y
`No space left on device`). Una comprobación con un target temporal separado
también falló por espacio; la revisión automática bloqueó su limpieza.
No presentar los ejecutables finales como distribuciones verificadas. El build
web final con los avisos de licencia sí pasó. Las pruebas funcionales previas
de GPU/CLI/API siguen siendo evidencia del procesamiento, no de un release.

No se ha desplegado, compilado ni probado en Linux/RTX 3050. No hay GPU NVIDIA
local ni Visual Enhancer instalado: sus adaptadores se han validado por
contrato documentado, compilación y rechazo cuando no están disponibles.
No se ha comprobado calidad perceptual en fotografía, rendimiento de imágenes
grandes ni compatibilidad HDR (la ruta espacial produce RGBA8 SDR).
La prueba de GUI fue de selección/catálogo en navegador; el procesamiento
nativo desde la interfaz instalada queda pendiente.
