# Motores compartidos: Windows, CLI y servidor

Implementación local del 4 de octubre de 2026. La GUI de Windows, la CLI mínima
y el servidor HTTP comparten `processing/`. No se necesita instalar la GUI en
el servidor. Esta integración procesa imágenes estáticas PNG, JPEG y WebP.

| Motor | Disponibilidad | Escalas | Dependencias |
| --- | --- | --- | --- |
| `nis` | NVIDIA, AMD e Intel con Vulkan o DirectX 12 compatible | 1–4 | Shaders integrados; sin modelos descargables |
| `fsr1` | NVIDIA, AMD e Intel con Vulkan o DirectX 12 compatible | 1–4 | AMD FidelityFX FSR 1, EASU + RCAS integrados |
| `ncnn` | Ruta neuronal existente, Vulkan | 2–4 | Binario NCNN y modelos |
| `dlss-nr` | Adaptador externo experimental, Windows + NVIDIA | 1 | Visual Enhancer completo y compatibilidad de su runtime |
| `rtx-video` | Adaptador externo, Windows + NVIDIA | 1–4 | Visual Enhancer completo y compatibilidad de su runtime |

NIS y FSR 1 son algoritmos espaciales: amplían y enfocan sin generar detalle
mediante una red neuronal. No equivalen a DLSS Neural Rendering. FSR 2/3 temporal
y generación de cuadros requieren datos de renderizado o video y no forman
parte de este procesamiento de imágenes.

## Construir solo los componentes mínimos

Desde la raíz del repositorio, con Rust y las herramientas de compilación
instaladas:

```sh
cargo build --release -p prisma-upscaler-server -p prisma-upscaler-cli
```

Se generan `target/release/prisma-upscaler-server` y
`target/release/prisma-upscaler-cli` (`.exe` en Windows). Hay que compilarlos
para el sistema del servidor: los ejecutables Windows no funcionan en Linux.
Estos dos paquetes se compilan sin la interfaz de escritorio ni Node.

Al copiar fuentes para compilar, incluye `processing/`, `cli/`, `server/`,
`Cargo.toml` y `THIRD_PARTY_NOTICES.md`; conserva también el resto del workspace
si usas su `Cargo.toml` original. Los shaders y sus avisos están embebidos en
los ejecutables; no se necesitan archivos de shaders al ejecutarlos.

Linux necesita un controlador Vulkan funcional. En Ubuntu/Debian con AMD,
los paquetes usuales son `libvulkan1`, `mesa-vulkan-drivers` y `vulkan-tools`;
con NVIDIA instala el controlador NVIDIA apropiado con Vulkan. Comprueba el
dispositivo con `vulkaninfo --summary` y con la CLI. Un Ryzen 5/9 identifica
el procesador, no garantiza una GPU integrada compatible.

## CLI local, sin servidor HTTP

Ejemplos Linux (en PowerShell utiliza `./target/release/prisma-upscaler-cli.exe`):

```sh
./target/release/prisma-upscaler-cli --devices
./target/release/prisma-upscaler-cli --local --info
./target/release/prisma-upscaler-cli foto.png --local --engine fsr1 --scale 2 --sharpness 0.5 --output foto-fsr.png
./target/release/prisma-upscaler-cli foto.png --local --engine nis --scale 4 --output foto-nis.png
./target/release/prisma-upscaler-cli fotos --local --engine fsr1 --scale 2 --output resultados
```

`--gpu N` selecciona un índice de `--devices` para NIS/FSR1. Un dispositivo
puede aparecer más de una vez en Windows, una por cada backend. La numeración
NCNN es independiente. La nitidez va de 0 a 1; la escala 1 conserva dimensiones
y aplica enfoque. La salida es PNG con alfa. Se rechazan archivos de salida
existentes y el proceso por lotes devuelve un código de error si falla alguna
imagen. `--licenses` muestra los avisos de terceros incluidos.

Para NCNN local especifica `--binary RUTA --models-dir CARPETA` o las variables
`PRISMA_UPSCALER_BIN` y `PRISMA_MODELS_DIR`.

## Servidor y clientes remotos

Ejecuta el servidor en el equipo con la GPU. La configuración existente sigue
vigente. Para elegir la GPU espacial añade `spatial_gpu = N` a `config.toml`.
Cuando no se carga un archivo, también puede usarse `PRISMA_SPATIAL_GPU`.
Sin selección explícita se pide un adaptador de alto rendimiento.

```sh
./target/release/prisma-upscaler-server
./target/release/prisma-upscaler-cli --server http://IP_DEL_SERVIDOR:8085 --info
./target/release/prisma-upscaler-cli foto.png --server http://IP_DEL_SERVIDOR:8085 --engine fsr1 --scale 2 --output foto-fsr.png
```

Configura el token existente mediante `api_token` y el cliente mediante
`PRISMA_UPSCALER_TOKEN` cuando corresponda. Consulta la [guía de despliegue](DEPLOYMENT_GUIDE.md)
para configuración de red y servicio. Esta implementación no despliega ni
modifica un servidor remoto.

`GET /health` y `GET /api/v1/engines` exponen el catálogo y dispositivos.
`POST /api/v1/upscale` acepta multipart con `file`, `engine`, `scale`,
`sharpness` opcional (0.5) y `model` para NCNN. La respuesta contiene PNG y
`X-Upscale-Engine`. Para compatibilidad con la GUI también se admiten `nis`,
`fsr1`, `dlss-nr` o `rtx-video` como `model` si no se envía `engine`.

El servidor permite un trabajo GPU simultáneo. Puede estar `ready` para los
motores espaciales aunque falten los modelos NCNN: los campos `engine_ready`
y `models_ready` históricos se refieren a NCNN. Un catálogo disponible indica
que se detectó un adaptador; la creación del dispositivo/pipeline puede fallar
si el controlador no soporta las operaciones necesarias.

## GUI de Windows

El selector muestra NIS y AMD FSR 1 cuando la GPU local o el servidor elegido
los anuncia. No requieren descargar los modelos NCNN. Mantiene también los
modelos neuronales si están instalados. Las escalas se ajustan al motor elegido;
la nitidez local usa 0.5. Las salidas espaciales se guardan como PNG y conservan
transparencia.

## Visual Enhancer opcional

Instala por separado la distribución completa del [proyecto original](https://github.com/Merserk/dlss5-visual-enhancer).
Antes de iniciar Prisma, configura en el equipo Windows con NVIDIA:

```powershell
$env:PRISMA_VISUAL_ENHANCER_CLI = 'C:\Herramientas\Visual Enhancer\VE_CLI.exe'
.\target\release\prisma-upscaler-cli.exe foto.png --local --engine rtx-video --scale 2 --output foto-rtx.png
.\target\release\prisma-upscaler-cli.exe foto.png --local --engine dlss-nr --scale 1 --output foto-nr.png
```

El adaptador ejecuta los comandos `upscale --engine rtx` o `render` documentados
por el proyecto. Prisma comprueba la existencia del ejecutable y de una GPU
NVIDIA, pero no certifica que esa GPU soporte la función. Visual Enhancer
valida el hardware; sus errores se devuelven al cliente. Es necesario probar
NR en la RTX 3050 antes de considerarlo utilizable. En un servidor Linux o en
AMD estas dos integraciones están deshabilitadas. No se incluye ni se descarga
Visual Enhancer y no se ha modificado su software.

## Límites y evidencia

### Imágenes HEIC/HEIF/AVIF y extensiones incorrectas

La carga identifica el contenido real, aunque el nombre termine en `.png`.
Para HEIC/HEIF/AVIF utiliza ImageMagick con el delegado HEIC/libheif instalado:
`magick` debe estar en PATH o `PRISMA_MAGICK_BIN` debe apuntar al ejecutable.
En sistemas con ImageMagick 6 se puede configurar esa variable con el binario
`convert`, siempre que incluya soporte HEIC. La dependencia se necesita en el
equipo que decodifica la imagen (Windows para la vista previa; servidor para
procesamiento remoto de originales). PNG/JPEG/WebP no necesitan ImageMagick.

La conversión produce un PNG RGBA8 temporal, conserva el original y permite
mostrar la imagen en WebView y enviarla a NCNN. Se utiliza la primera imagen
del contenedor y orientación automática; no conserva HDR. Si falta el
decodificador o falla la lectura se informa el error, sin dejar una vista
previa anterior como si perteneciera al archivo nuevo.

NIS/FSR1 trabajan en RGBA de 8 bits SDR; esta ruta no conserva HDR ni perfiles
ICC/EXIF. Máximo de salida: 32 Mi píxeles y 16384 por dimensión. NIS usa dos
pasadas para escalas mayores de 2, pues su escalado oficial admite como máximo
2 por pasada. FSR1 usa EASU seguido de RCAS (solo RCAS a escala 1). La lectura
GPU conserva alfa mediante muestreo bilineal.

Las pruebas reales locales usan AMD Radeon 780M. El servidor RTX 3050/Linux,
Visual Enhancer y el flujo completo en la app GPUI instalada siguen pendientes
de validación. Véase [el registro de pruebas](../process/active/2026-10-04_multivendor-engines/VALIDATION.md).

Fuentes: [NVIDIA Image Scaling](https://github.com/NVIDIAGameWorks/NVIDIAImageScaling),
[AMD FidelityFX FSR 1](https://github.com/GPUOpen-Effects/FidelityFX-FSR) y
[comandos de Visual Enhancer](https://github.com/Merserk/dlss5-visual-enhancer#command-line).

