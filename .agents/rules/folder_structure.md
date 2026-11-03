---
trigger: always_on
---

# Regla de Estructura de Carpetas — Prisma Upscaler

> [!CAUTION]
> Esta regla es **CRÍTICA y no negociable**. Todo nuevo archivo, carpeta o módulo creado por el agente DEBE seguir esta convención.

## Estructura Raíz del Proyecto

```
prisma-upscaler/                    # Raíz del repositorio
├── .agents/rules/                  # Reglas del agente (base.md, core_profile.md, folder_structure.md)
├── cli/                            # Cliente CLI en Rust (prisma-upscaler-cli)
│   └── src/                        # Código fuente del CLI
├── desktop/                        # Cliente Desktop GUI (Tauri v2 + React 19)
│   ├── src/                        # Frontend React + TypeScript + Vite
│   │   ├── app/                    # Aplicación principal y estilos
│   │   ├── components/             # Componentes modulares UI
│   │   └── services/               # Clientes API, tipos y auto-actualizador
│   └── src-tauri/                  # Backend nativo Tauri (Rust)
│       └── tauri.conf.json         # Configuración oficial de Tauri v2 y empaquetado
├── docs/                           # Documentación técnica, capturas y guías
│   └── screenshots/                # Capturas para README y manuales
├── process/                        # Procesos de planificación y validación
│   ├── active/                     # Sprints activos
│   ├── completed/                  # Procesos aprobados por año
│   └── templates/                  # Plantillas locales
├── processing/                     # Motores compartidos por GUI, CLI y servidor
│   ├── src/                        # NCNN, NIS/FSR y adaptadores externos
│   ├── shaders/                    # Envoltorios GLSL
│   └── vendor/                     # Shaders oficiales y procedencia
├── release/                        # Artefactos empaquetados oficiales, portables y binarios (.exe, .zip, SHA256SUMS)
├── scripts/                        # Scripts de mantenimiento y despliegue
│   ├── install.sh                  # Instalador automatizado para Linux (GPU NVIDIA)
│   ├── publish-local.ps1           # Compilación y publicación local de binarios
│   └── release/                    # Scripts oficiales de release (build-release.ps1, ReleaseTools.ps1)
├── server/                         # Servidor microservicio Axum (Linux GPU NCNN)
│   └── src/                        # Código fuente del daemon de inferencia
├── NOTICE.md                       # Atribución de autoría y ecosistema
├── LICENSE                         # Licencia MIT
├── ROADMAP.md                      # Hoja de ruta estratégica
├── RELEASE_NOTES.md                # Historial técnico sanitizado
├── RELEASE_MESSAGE.md              # Mensaje oficial para la web y GitHub Releases
└── README.md                       # Documentación pública principal
```
