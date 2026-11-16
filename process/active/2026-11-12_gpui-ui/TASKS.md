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
- [x] Migrar el flujo principal a GPUI: cabecera, panel de pasos, selección de
      imagen, elección de motor y escala, ejecución real y comparador
- [x] Reutilizar el crate `processing` para ejecutar el motor real (NIS, FSR 1,
      NCNN) en lugar de reimplementar la inferencia
- [x] Verificar la inferencia real en la máquina: AMD FSR 1 produce una imagen
      escalada correcta sobre la Radeon 780M
- [ ] Emitir recomendación: migrar la GUI a GPUI o mantener Tauri + React
- [ ] (Opcional, no bloqueante) Instalar la carga de C++ de Visual Studio para
      validar el build con el toolchain MSVC que recomienda GPUI Kit

## Continuación 2.0.0

- [x] Incorporar el icono oficial como recurso Windows del ejecutable GPUI
- [x] Centralizar colores semánticos y conservar «Prisma Clásico» como tema
- [x] Añadir ajustes nativos de conexión, apariencia, modelos y «Acerca de»
- [x] Guardar preferencias; separar el token en el almacén de credenciales de Windows
- [x] Aplicar el tema también a los ajustes y revertir la vista previa al cancelar
- [x] Ajustar escalas al ancho, fijar ejecución al pie y limitar el motor a dos filas
- [x] Añadir selector de carpetas real y cola por lotes sobre el motor compartido
- [x] Verificar un lote real de dos imágenes con AMD FSR 1 a 4x
- [x] Verificar build, nueve pruebas de GPUI y la protección compartida de modelos
- [ ] Incorporar la nueva paleta cuando Biglex entregue sus colores base
- [ ] Validar servidor remoto y descargas con destinos reales, y parada de un lote en curso
