# Motores multiplataforma

Integrar shaders oficiales NVIDIA NIS y AMD FidelityFX FSR 1 (EASU + RCAS)
en una biblioteca Rust compartida por escritorio, servidor Axum y CLI.
Mantener NCNN como opción predeterminada. Añadir ejecución local a la CLI
y transporte remoto de motor/nitidez. Visual Enhancer se invoca externamente
solo en Windows cuando el usuario aporta su instalación, sin redistribuirlo.

Validar algoritmos con imágenes constantes, bordes, dimensiones y transparencia,
errores de parámetros y recorrido HTTP + CLI. El servidor real requiere una
prueba posterior en su hardware; este trabajo no publica ni despliega.
