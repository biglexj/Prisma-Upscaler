# Prisma Upscaler

Prisma Upscaler amplía imágenes con GPU local o mediante un servidor remoto. Incluye una aplicación de escritorio nativa para Windows, una CLI en Rust y un servidor de inferencia Axum para Linux.

[Descargas y novedades](https://biglexj.com/desarrollo/prisma-upscaler) · [Historial](RELEASE_NOTES.md) · [Hoja de ruta](ROADMAP.md) · [Licencia MIT](LICENSE)

## Aplicación de escritorio

La versión 2.0.0 migra la interfaz de Tauri a GPUI. Incluye vista previa, comparador antes/después con zoom y desplazamiento, arrastrar y soltar, copia de imágenes al portapapeles, procesamiento por lotes y nombres de salida configurables.

En **Ajustes → Motor** puedes instalar el motor NCNN Vulkan y gestionar los modelos de IA, o conectar la app a un servidor Prisma Upscaler. Los motores espaciales **NVIDIA Image Scaling** y **AMD FSR 1** trabajan sin modelos adicionales en GPU compatibles con Vulkan o Direct3D 12.

En Windows x64 puedes usar el instalador Inno Setup para escritorio y CLI. La GUI 2.0 conserva el nombre del ejecutable instalado y los accesos directos. El código de la interfaz anterior está en la rama `v-tauri`.

## Desarrollo y distribución

Requisitos para desarrollar en Windows: Rust con un toolchain x64, Mise y Bun. Para generar instaladores se necesita Inno Setup 6. El proyecto detecta MSVC cuando está disponible y admite el toolchain `gnullvm`.

Usa `mise dev` en la rama que quieras ejecutar. En `main` arranca GPUI. En `v-tauri` arranca Tauri con su propia configuración. Si necesitas abrir ambas versiones, ejecuta el comando desde el worktree de cada rama.

| Comando | Resultado |
| --- | --- |
| `mise dev` | Abre la aplicación de escritorio desde `src/`. |
| `mise check` | Comprueba la workspace Rust. |
| `mise test` | Ejecuta las pruebas de la workspace. |
| `mise build` | Compila escritorio, CLI y servidor. |
| `mise release` | Prepara los instaladores y `SHA256SUMS.txt` en `release/`. |
| `mise publish --plan` | Muestra el flujo de publicación. |
| `mise publish --check` | Comprueba los requisitos de publicación en modo lectura. |

La versión de los ejecutables y los paquetes se toma de `Cargo.toml`. Las dependencias resueltas se guardan en `Cargo.lock`. Véase la [guía de empaquetado de Windows](packaging/windows/MIGRATION.md) para el instalador y el manifiesto de actualizaciones.

```text
src/
  main.rs           Entrada de la aplicación GPUI
  ui/               Ventana, ajustes, comparador y tema
  features/         Escalado local y remoto, lotes y actualizaciones
  platform/         Diálogos, preferencias y credenciales de Windows
processing/         Motores y utilidades compartidas
cli/                Cliente de terminal
server/             Servicio de inferencia
assets/             Recursos oficiales
packaging/windows/  Instaladores Inno Setup
```

## CLI y servidor

El instalador de CLI registra `upscale` en el PATH de Windows. Se puede usar para ejecutar un motor espacial local o consultar un servidor:

```powershell
upscale foto.png --local --engine fsr1 --scale 2 --output foto-ampliada.png
upscale --info --server http://localhost:8085
```

El servidor Axum escucha por defecto en el puerto `8085`. La [guía de despliegue](docs/DEPLOYMENT_GUIDE.md) cubre la configuración, el servicio systemd y la conexión remota. La documentación de [motores y compatibilidad](docs/MULTIVENDOR_ENGINES.md) detalla el soporte de GPU y los adaptadores opcionales.

## Apoyo y atribuciones

[Donaciones oficiales](https://biglexj.com/donaciones) · [Buy Me a Coffee](https://buymeacoffee.com/biglexj) · [Componentes de terceros](THIRD_PARTY_NOTICES.md)
