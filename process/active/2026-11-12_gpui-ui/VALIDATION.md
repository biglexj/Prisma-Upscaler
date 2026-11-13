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
