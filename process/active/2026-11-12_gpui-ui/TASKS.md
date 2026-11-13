# Tareas — Evaluación de interfaz GPUI (GPUI Kit)

- [x] Crear la rama `feature/gpui-ui` desde `preview`
- [x] Identificar la tecnología: GPUI Kit (`gpui-kit` 0.9.1) sobre GPUI
- [x] Auditar el entorno Windows: toolchains, Visual Studio, Windows SDK, CMake
- [x] Documentar los requisitos oficiales de GPUI Kit en Windows
- [x] Crear el crate de prueba `desktop-gpui/` con ventana y botón de GPUI Kit
- [x] Determinar el toolchain viable: `gnullvm` por defecto (sin Visual Studio)
- [x] Compilar `desktop-gpui` y generar el binario ejecutable
- [x] Ejecutar la ventana y verificar renderizado, foco y clic del botón
- [x] Mostrar la versión de GPUI en el título de la ventana y en la cabecera
- [x] Registrar resultados en `VALIDATION.md`
- [x] Exponer el build y la ejecución como tareas de Mise (`dev:gpui`, `build:gpui`)
- [ ] Emitir recomendación: migrar la GUI a GPUI o mantener Tauri + React
- [ ] (Opcional, no bloqueante) Instalar la carga de C++ de Visual Studio para
      validar el build con el toolchain MSVC que recomienda GPUI Kit
