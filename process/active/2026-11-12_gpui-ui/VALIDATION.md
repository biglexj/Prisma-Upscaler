# Validación — Evaluación de interfaz GPUI (GPUI Kit)

## 1. Criterios de aceptación

| # | Criterio | Estado |
|---|---|---|
| 1 | El crate `desktop-gpui/` compila con `stable-x86_64-pc-windows-msvc` | Pendiente |
| 2 | La ventana se abre y renderiza contenido (texto y botón) | Pendiente |
| 3 | El clic sobre el botón produce respuesta observable en la consola | Pendiente |
| 4 | La GPU y el driver DirectX 12 del sistema soportan el renderer de GPUI | Pendiente |
| 5 | La ruta de build queda expuesta mediante tareas de Mise | Pendiente |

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

### 2.4 Tareas de Mise

Se incorporan `mise dev:gpui` y `mise build:gpui` (definidas en `mise.toml` y resueltas en `scripts/mise-task.ts`). Localizan el entorno MSVC con `vswhere.exe` y ejecutan `cargo` a través de `vcvars64.bat`, de modo que el `link.exe` correcto prevalece sobre el de Git. Sin Visual Studio con la carga de C++, ambas tareas se detienen con un diagnóstico explícito en lugar de un error de enlazado.

## 3. Riesgos observados durante la evaluación

- La compilación de GPUI requiere el enlazador MSVC: sin la carga C++ de Visual Studio, el enlazado final falla aunque todo el código Rust compile.
- El crate `gpui-kit` y su cadena `gpui-pre` arrastran un volumen elevado de dependencias; la primera compilación es costosa en tiempo y disco.

## 4. Aprobación

Pendiente de la decisión del usuario sobre la migración de la interfaz.
