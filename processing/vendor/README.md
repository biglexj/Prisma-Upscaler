# Procedencia de shaders oficiales

Descargados el 2026-10-04. Los archivos siguientes se conservan sin modificar,
incluidos sus avisos MIT. Las adaptaciones se aplican en los envoltorios GLSL
y en `src/spatial.rs`, no sobre los originales.

| Archivo | Fuente | SHA-256 |
| --- | --- | --- |
| `nis/NIS_Config.h` | [NVIDIA main](https://github.com/NVIDIAGameWorks/NVIDIAImageScaling/blob/main/NIS/NIS_Config.h) | F33C5DD82BB63F3C1CC7CEFD86690053DE0BD3FE0E730463A5E63E90E7778754 |
| `nis/NIS_Scaler.h` | [NVIDIA main](https://github.com/NVIDIAGameWorks/NVIDIAImageScaling/blob/main/NIS/NIS_Scaler.h) | 2D3BD5B45D6A0C4169FE36DFE349E7FF5A099DFF6FB6876F8A3286489F74D3BF |
| `fsr/ffx_a.h` | [AMD master](https://github.com/GPUOpen-Effects/FidelityFX-FSR/blob/master/ffx-fsr/ffx_a.h) | F60E2722FCD13989523B9164D776AB382B3692791767F3BF8BB19967F763F3FB |
| `fsr/ffx_fsr1.h` | [AMD master](https://github.com/GPUOpen-Effects/FidelityFX-FSR/blob/master/ffx-fsr/ffx_fsr1.h) | 93C3922362EA7FC99CBCC698CA30C98DE4F8C246D1FBB0B09E015DDEF38CE3A5 |

Se utilizan FP32 y shaders compute wgpu 24 mediante conversión GLSL → WGSL
con Naga. NIS fija grupos de 256 hilos, convierte parámetros de arrays en
referencias mutables para indexación y utiliza barreras de grupo compatibles
con WGSL. FSR reemplaza `textureGather` por las cuatro lecturas equivalentes
con bordes limitados y asigna salidas RCAS a variables escalares antes de
componer RGB. Los envoltorios conservan alfa con muestreo bilineal.

Las constantes de configuración NIS SDR y FSR EASU/RCAS se calculan en Rust
a partir de las funciones oficiales; las tablas de coeficientes NIS se leen
del archivo embebido `NIS_Config.h`. Consulta `THIRD_PARTY_NOTICES.md` en la raíz.
