# Estructura de Prisma Upscaler

Este mapa complementa la [organización de proyectos de Core](../../../Docs/global/architecture/project-structure.md).

| Ruta | Responsabilidad |
| --- | --- |
| `src/main.rs` | Entrada de escritorio y carga de recursos GPUI. |
| `src/ui/` | Estado y ventana (`app/`), ajustes y «Acerca de» (`ajustes/`), visor y tema. |
| `src/features/escalado/` | Catálogo y ejecución local o remota. |
| `src/features/` | Procesamiento por lotes y actualizador. |
| `src/platform/` | Diálogos, preferencias y credenciales de Windows. |
| `processing/` | Motores comunes, shaders y fuentes originales. |
| `cli/`, `server/` | Cliente de terminal y servicio Axum. |
| `assets/` | Marca y recursos oficiales. |
| `packaging/windows/` | Inno Setup para escritorio y CLI. |
| `scripts/` | Tareas Mise, compilación, release y despliegue. |
| `docs/`, `process/` | Documentación y procesos. |
| `engine/`, `target/`, `temp/`, `release/` | Motor local, compilación, temporales y distribución. Se excluyen de Git. |
