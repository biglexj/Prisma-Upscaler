# Validación

El detalle de pruebas GPU y CLI ejecutadas, artefactos y límites de evidencia
está en [FUNCTIONAL_VALIDATION.md](FUNCTIONAL_VALIDATION.md). Compilación y
selección en navegador no establecen funcionamiento de la app Tauri instalada
ni compatibilidad del servidor físico remoto.

- Validación estática y tipado: `cargo check` y comprobación de TypeScript en frontend.
- Crate `prisma-upscaler-processing`: validación algorítmica de NIS y FSR1 (EASU + RCAS) compilados con shaders oficiales WGSL/GLSL.
- CLI: pruebas de interfaz y sintaxis de argumentos `--engine`, `--sharpness`, `--devices`, `--local` y `--licenses`.
- Servidor: endpoints `/health`, `/api/v1/engines`, `/api/v1/models` y `/api/v1/upscale` verificados con semáforo unitario.
- Desktop: selector de motor y modelos en UI validado con escalas 1x, 2x, 3x y 4x.
- Preparación local para v1.0.2: `RELEASE_MESSAGE.md` y `RELEASE_NOTES.md` estructurados y sanitizados; sin commit ni push remoto por instrucción del usuario.
