# Prisma Upscaler v2.0.0 — Aplicación nativa en GPUI

Prisma Upscaler 2.0.0 estrena una interfaz de escritorio nativa para Windows construida en GPUI, más rápida y ligera al eliminar WebView2. Amplía imágenes con GPU local (NCNN Vulkan, NVIDIA Image Scaling y AMD FSR 1) o mediante un servidor Prisma Upscaler remoto.

## Novedades

- **Visor y comparador mejorados**: compara original y resultado con divisor interactivo, zoom bajo el cursor, desplazamiento y vistas previas progresivas aceleradas en Windows.
- **Interfaz siempre fluida**: arrastra o pega (`Ctrl+V`) imágenes sobre el visor y navega por **Ajustes**, **Acerca de** o el selector de motor sin pausas durante ni después del escalado.
- **Personalización**: elige entre los temas **Aurora** y **Prisma Clásico** en modo **Automático**, **Claro** u **Oscuro**, y define cómo se nombran los archivos reescalados desde **Preferencias**.
- **Productividad**: copia la imagen al portapapeles de Windows (`Ctrl+C`), procesa carpetas completas por lotes y gestiona tu motor o modelos desde **Ajustes**.
- **Acerca de y actualizaciones**: consulta licencias, canales de apoyo y nuevas versiones desde su ventana dedicada.

## Descargas

La distribución estable para Windows x64 incluye instalador oficial Inno Setup tanto para la aplicación de escritorio como para la CLI (`upscale`). El instalador conserva el directorio de instalación y los accesos directos de la versión 1.x.
