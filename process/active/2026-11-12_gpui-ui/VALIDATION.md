# Validación — Evaluación de interfaz GPUI (GPUI Kit)

## 1. Criterios de aceptación

| # | Criterio | Estado |
|---|---|---|
| 1 | El crate `desktop-gpui/` compila en Windows | **Cumplido** — `stable-x86_64-pc-windows-gnullvm`, 4 min 17 s |
| 2 | La ventana se abre y renderiza contenido | **Cumplido** — proceso activo (≈70 MB) |
| 3 | La versión de GPUI es visible en la ventana | **Cumplido** — título `Prisma Upscaler · gpui 0.3.12` y cabecera `gpui 0.3.12` |
| 4 | El clic sobre el botón produce respuesta observable en la consola | **Cumplido** — `Clicked!` en la salida estándar |
| 5 | La GPU y el driver DirectX 12 soportan el renderer | **Cumplido** — AMD Radeon 780M; `d3d12.dll`, `dxgi.dll`, `d3dcompiler_47.dll` presentes |
| 6 | La ruta de build queda expuesta mediante tareas de Mise | **Cumplido** — `mise dev:gpui` y `mise build:gpui` |

## 2. Evidencia

### 2.1 Entorno

- Toolchain activo por defecto: `stable-x86_64-pc-windows-gnullvm` (no apto para GPUI).
- Toolchain MSVC disponible: `stable-x86_64-pc-windows-msvc` (rustc 1.97.1, host `x86_64-pc-windows-msvc`).
- Visual Studio Community 2026 18.11.3 instalada; **sin** carga de C++ (no existe `VC/Tools/MSVC`, `cl.exe` ni `vcvars64.bat`).
- Windows SDK 10.0.26100.0 presente; `cmake` ausente del PATH.
- Requisitos declarados por GPUI Kit para Windows: Windows 10+, Visual Studio con «Desktop development with C++» (MSVC y Windows SDK), CMake en PATH, Rust 1.92 o superior con toolchain MSVC.

### 2.2 Resolución de dependencias

Resolución completa con `cargo +stable-x86_64-pc-windows-msvc tree`:

```
prisma-upscaler-gpui
└── gpui-kit v0.9.1
    ├── gpui-base v0.9.1
    ├── gpui-component v0.9.1
    ├── gpui-kit-assets v0.9.1
    ├── gpui-pre v0.3.12
    ├── gpui-pre-macros v0.3.12 (proc-macro)
    └── gpui-pre-platform v0.3.12
```

- El backend de Windows está presente en el grafo: `gpui-pre-windows v0.3.12`.
- Dependencias de sistema detectadas: `windows-sys v0.61.2` y `dirs-sys v0.5.0`.
- No aparecen crates `*-sys` con código C propio (ni `zstd-sys`, ni `blake3`): el único requisito nativo es el **enlazador MSVC**.

### 2.3 Fallo de enlace observado

Primer intento de compilación con `cargo +stable-x86_64-pc-windows-msvc build`:

```
error: linking with `link.exe` failed: exit code: 1
  = note: link: extra operand '...\build_script_build.build_script_build.cgu.0.rcgu.o'
          Try 'link --help' for more information.
note: `link.exe` returned an unexpected error
note: in the Visual Studio installer, ensure the "C++ build tools" workload is selected
```

Causa: `link.exe` resuelve a `C:\Program Files\Git\usr\bin\link.exe` (utilidad GNU, no el enlazador de MSVC). Sin la carga de C++ de Visual Studio no se enlaza ni siquiera un `build script`, por lo que ninguna dependencia llega a compilarse.

### 2.4 Análisis del enlazado en la máquina

| Recurso | Estado |
|---|---|
| `link.exe` (MSVC) | Ausente; el PATH antepone el de Git |
| `msvcrt.lib` | Ausente en los cuatro SDK instalados (10.0.14393 / 15063 / 16299 / 17134 / 26100) |
| `ucrt.lib`, `ucrtbase.dll` | Presentes (SDK 10.0.26100) |
| `vcruntime140.dll` (System32) | Presente; exporta `mainCRTStartup`, `__CxxFrameHandler3`, `__security_init_cookie` |
| `msvcrt.dll` (System32) | Presente; exporta `memcpy`, `memmove`, `malloc` |
| `rust-lld.exe` (toolchain MSVC) | Presente; flavor `lld-link` |
| `llvm-mingw` (`C:\Users\biglexj\llvm-mingw`) | Presente: driver `x86_64-w64-mingw32-gcc`, lld y objetos CRT |
| Libs autocontenidas del toolchain GNU | Presentes: `libgcc.a`, `libgcc_eh.a`, `libmingw32.a`, `libmingwex.a`, `libpthread.a`, `crt2.o` |

Consecuencias:

- `rust-lld` no lee la variable `LIB` (a diferencia de `link.exe`): exige `/libpath:` explícitos.
- `lld-link` rechaza las DLL del sistema como entrada (`bad file type`): requiere `.lib` de importación, que solo produce el toolset de C++ de Visual Studio.
- `msvcrt.lib` no es recuperable del SDK, por lo que el toolchain MSVC queda inutilizable sin instalar la carga de Visual Studio.
- El target **windows-gnu** sí enlaza sin componentes externos: basta apuntar al directorio autocontenido del propio toolchain.

### 2.5 Toolchains evaluados

| Toolchain | Resultado |
|---|---|
| `stable-x86_64-pc-windows-msvc` | **No utilizable** en esta máquina: sin `link.exe` de MSVC y sin `msvcrt.lib` en ningún SDK instalado. Exige la carga de C++ de Visual Studio |
| `stable-x86_64-pc-windows-gnullvm` (por defecto) | **Correcto**: compila y enlaza el crate completo en 4 min 17 s, binario de 93 MB, ventana funcional. `rust-lld` con la CRT autocontenida evita la dependencia del toolset de Visual Studio |
| `stable-x86_64-pc-windows-gnu` | **Correcto** como vía alternativa: enlaza con `llvm-mingw` y las librerías autocontenidas del toolchain (`-C link-self-contained=yes` y `-L <toolchain>/lib/self-contained`) |

Conclusión: la carga de C++ de Visual Studio **no es necesaria** para compilar y ejecutar GPUI en esta máquina. Sigue siendo la vía que recomienda GPUI Kit para Windows y la que convendría usar si el binario se distribuye fuera del equipo de desarrollo.

### 2.6 Tareas de Mise

Se incorporan `mise dev:gpui` y `mise build:gpui` (definidas en `mise.toml` y resueltas en `scripts/mise-task.ts`).

Comportamiento:

1. Si existe Visual Studio con la carga de C++, se captura el entorno que define `vcvars64.bat` y se invoca `cargo` con el toolchain MSVC.
2. En caso contrario, se invoca `cargo` con el toolchain por defecto (`gnullvm`), que es el verificado en esta máquina.

`cargo` se invoca con argumentos separados, nunca encadenado en un comando de shell: encadenarlo en `cmd.exe` alteraba las comillas de la ruta del manifiesto y hacía que el compilador la leyera con las comillas como parte del nombre.

### 2.7 Salida de la ejecución

```
[dev:gpui] $ scripts/mise-task.ts
dev:gpui Prisma Upscaler
Manifest: D:\Proyectos\biglexj\Prisma-Upscaler\desktop-gpui\Cargo.toml
Entorno MSVC no disponible; se usa el toolchain stable-x86_64-pc-windows-gnullvm.

==> Iniciando la prueba de interfaz GPUI (GPUI Kit)...
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.70s
     Running `desktop-gpui\target\debug\prisma-upscaler-gpui.exe`
Prisma Upscaler - prueba GPUI
  gpui 0.3.12
```

### 2.8 Observaciones

- La versión mostrada no es un valor fijo: `build.rs` la extrae del `Cargo.lock` resuelto, de modo que refleja la versión realmente compilada.
- GPUI no expone una constante de versión, por lo que el lockfile es la única fuente de verdad disponible.
- La ventana requirió inicialización de DirectX 12 sobre la GPU integrada del equipo (AMD Radeon 780M) sin incidencias.

## 3. Riesgos observados durante la evaluación

- La compilación de GPUI requiere el enlazador MSVC: sin la carga C++ de Visual Studio, el enlazado final falla aunque todo el código Rust compile.
- El crate `gpui-kit` y su cadena `gpui-pre` arrastran un volumen elevado de dependencias; la primera compilación es costosa en tiempo y disco.

## 4. Aprobación

Pendiente de la decisión del usuario sobre la migración de la interfaz.

## 4. Migración del flujo principal a GPUI

### 4.1 Partes migradas

| Parte | Origen | Estado |
|---|---|---|
| Cabecera (marca, DEV, versión, estado del motor y GPU) | `components/Header.tsx` | Migrada |
| Panel de pasos (PASO 1 a PASO 4) | `components/Sidebar.tsx` | Migrada |
| Zona de selección inicial | `components/DropZone.tsx` | Migrada |
| Selector de motor y modelo | `components/ModelSelectModal.tsx` | Migrada (7 modelos base) |
| Escalado real del motor | `upscale_local_native` de Tauri | Migrada, reutiliza el crate `processing` |
| Comparador antes/después con divisor arrastrable | `components/ImageComparator.tsx` | Migrada |
| Aviso de error de la inferencia | `App.tsx` (modal de error) | Migrada (aviso en línea) |

### 4.2 Tema

Los tokens del tema oscuro (`--bg-base #0b0f19`, `--primary #6366f1`, `--accent-cyan #06b6d4`, radios 8/12/16/24, tipografía 14 px de base) se portan a los tokens semánticos de `gpui-base` y `gpui-component`.

### 4.3 Fallo del motor NCNN en esta máquina

El motor NCNN Vulkan arranca y detecta la Radeon 780M, pero falla al reservar memoria de dispositivo:

```
[0 AMD Radeon 780M Graphics] fp16-p/s/a=1/1/1
vkAllocateMemory failed -2
```

El fallo es idéntico con `ultrasharp`, `realesrgan-x4plus` y `realesrgan-x4plus-anime`, y con losmos de tesela 32, 64 y 128: no depende del modelo ni del tamaño, sino de la memoria Vulkan disponible en la GPU integrada.

**Vía que sí funciona en esta máquina: AMD FidelityFX FSR 1**, un shader de `processing` sobre wgpu (Vulkan/DX12), verificado con una inferencia real:

```
adaptadores: ["AMD Radeon 780M Graphics (Vulkan)", "AMD Radeon 780M Graphics (Dx12)", ...]
FSR1 OK -> fsr1.png en AMD Radeon 780M Graphics (Vulkan)
```

La interfaz_gpuI ejecuta el motor correcto según el modelo elegido: NCNN para los modelos de IA y el shader correspondiente para NIS y FSR 1. El error de la inferencia se muestra en la interfaz en lugar de fallar en silencio.

## 5. Continuación 2.0.0 — 2026-11-15

- `mise build:gpui`: correcto con el toolchain `stable-x86_64-pc-windows-gnullvm` disponible en esta ejecución. El crate de la GUI declara 2.0.0 y la cabecera consume su versión de Cargo.
- `cargo test --manifest-path desktop-gpui/Cargo.toml`: nueve pruebas correctas. Cubren persistencia y reemplazo de preferencias, URLs inválidas, registro de temas y efectos opcionales, inventario incompleto, importación NCNN, exclusión de resultados y colisiones de nombres en lotes. Los dobles HTTP verifican servicio compatible, errores HTTP, token remoto y rechazo de resultados inválidos antes de guardar.
- `cargo test -p prisma-upscaler-processing model_files::tests --lib`: una prueba correcta. La protección existente de modelos base y rutas se comparte con Tauri.
- Ventana nativa: icono de branding, v2.0.0, acceso a ajustes, interruptor de lotes, escalas al ancho y selector del motor en dos filas observados. La acción de ejecución queda al pie y no muestra dimensiones 0×0 cuando falta imagen.
- Ajustes: revisadas las cuatro pestañas. La vista previa desactiva efectos y cancelar los restaura. Guardar escribe «Prisma Clásico», efectos activados y modo local; el JSON no contiene token. Una dirección incompleta muestra el error de validación.
- Lote real desde el selector nativo de carpetas: AMD FSR 1 procesó dos PNG de prueba, sin errores. Entradas 20×12 y 16×16; resultados comprobados en disco de 80×48 y 64×64. Las imágenes y salidas se conservaron en `temp/gpui-batch-smoke/input/`.

Límites: la comprobación HTTP y el escalado remoto se probaron con servidores de prueba locales, sin afirmar operación contra un servidor externo. No se instalaron ni eliminaron modelos reales durante esta validación. Quedan pendientes las descargas reales, el guardado de un token real en Windows, la parada de un lote en curso y la nueva paleta aún no entregada. No se generó ni publicó una release 2.0.0.
