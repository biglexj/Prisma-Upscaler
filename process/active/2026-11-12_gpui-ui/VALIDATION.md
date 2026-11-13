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

### 2.2 Compilación

Pendiente de completar la instalación de MSVC y CMake.

## 3. Riesgos observados durante la evaluación

- La compilación de GPUI requiere el enlazador MSVC: sin la carga C++ de Visual Studio, el enlazado final falla aunque todo el código Rust compile.
- El crate `gpui-kit` y su cadena `gpui-pre` arrastran un volumen elevado de dependencias; la primera compilación es costosa en tiempo y disco.

## 4. Aprobación

Pendiente de la decisión del usuario sobre la migración de la interfaz.
