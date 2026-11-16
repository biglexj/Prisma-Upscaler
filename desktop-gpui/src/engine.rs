//! Invocación real del motor de escalado.
//!
//! Reutiliza el crate `processing` del proyecto, de modo que la interfaz GPUI
//! ejecuta exactamente el mismo motor que la GUI de Tauri: los modelos de IA
//! (NCNN Vulkan) mediante su ejecutable y los escaladores por shader
//! (NIS, AMD FSR 1) mediante wgpu.

use std::path::{Path, PathBuf};

use prisma_upscaler_processing::ncnn::Upscaler;
use prisma_upscaler_processing::{Engine, process};

use crate::models::Modelo;

/// Resultado de una inferencia completada.
#[derive(Clone)]
pub struct Resultado {
    pub ruta_salida: PathBuf,
    pub duracion_seg: f64,
    pub gpu: String,
}

/// Localiza el directorio del motor local, replicando el orden de búsqueda de
/// `desktop/src-tauri/src/lib.rs` (`get_engine_dir`).
pub fn directorio_motor() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let candidatos: Vec<PathBuf> = [
        std::env::var_os("PRISMA_ENGINE_DIR").map(PathBuf::from),
        exe_dir.as_ref().map(|d| d.join("engine")),
        exe_dir.as_ref().map(|d| d.join("../../engine")),
        Some(PathBuf::from("engine")),
        Some(PathBuf::from("src-tauri/engine")),
        Some(PathBuf::from("desktop/src-tauri/engine")),
        std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join("PrismaUpscaler/engine")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for candidato in candidatos {
        if candidato.join("realesrgan-ncnn-vulkan.exe").exists() {
            return candidato;
        }
    }

    // Sin motor instalado: se devuelve la ruta del repositorio para que la
    // interfaz pueda informar de que falta la instalación.
    PathBuf::from("desktop/src-tauri/engine")
}

/// `true` si el motor local está instalado (binario y modelos presentes).
pub fn motor_instalado() -> bool {
    let dir = directorio_motor();
    dir.join("realesrgan-ncnn-vulkan.exe").exists() && dir.join("models").is_dir()
}

/// Lista los modelos de IA disponibles en disco (stems de los `.bin`).
pub fn modelos_instalados() -> Vec<String> {
    let dir = directorio_motor().join("models");
    let mut modelos: Vec<String> = std::fs::read_dir(dir)
        .map(|entradas| {
            entradas
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e.to_string_lossy() == "bin"))
                .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
                .collect()
        })
        .unwrap_or_default();
    modelos.sort();
    modelos
}

/// Carpeta de salida por defecto: junto a la imagen de origen.
pub fn carpeta_salida(entrada: &Path) -> PathBuf {
    entrada
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::env::temp_dir())
}

/// Nombre del archivo de salida, con el mismo criterio que la GUI de Tauri.
pub fn nombre_salida(entrada: &Path, modelo: &Modelo, escala: u32) -> String {
    let stem = entrada
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "imagen".to_string());
    format!("{stem}_upscaled_{}_{escala}x.png", modelo.id)
}

/// Ejecuta el escalado. Es asíncrona porque el motor NCNN es asíncrono y los
/// shaders se ejecutan fuera del hilo de la interfaz.
pub async fn escalar(
    entrada: &Path,
    carpeta: Option<&Path>,
    modelo: &Modelo,
    escala: u32,
    opciones: &crate::config::Preferencias,
    token: &str,
) -> Result<Resultado, String> {
    if opciones.modo == crate::config::Modo::Remoto {
        return crate::servicios::escalar_remoto(entrada, carpeta, modelo, escala, opciones, token)
            .await;
    }
    let inicio = std::time::Instant::now();

    let destino_dir = match carpeta {
        Some(dir) => dir.to_path_buf(),
        None => carpeta_salida(entrada),
    };
    std::fs::create_dir_all(&destino_dir)
        .map_err(|e| format!("No se pudo crear la carpeta de salida: {e}"))?;

    let salida = destino_dir.join(nombre_salida(entrada, modelo, escala));

    match modelo.motor {
        // Escaladores por shader (NIS, FSR 1): sin ejecutable ni modelos.
        Some(motor) => {
            let entrada = entrada.to_path_buf();
            let salida = salida.clone();
            let ruta_salida = salida.clone();
            let gpu = tokio::task::spawn_blocking(move || {
                process(&entrada, &salida, motor, escala, 0.5, None)
            })
            .await
            .map_err(|e| format!("La tarea de escalado se interrumpió: {e}"))?
            .map_err(|e| format!("{e:#}"))?;

            Ok(Resultado {
                ruta_salida,
                duracion_seg: inicio.elapsed().as_secs_f64(),
                gpu,
            })
        }
        // Modelos de IA (NCNN Vulkan).
        None => {
            let dir = opciones
                .directorio_motor
                .clone()
                .unwrap_or_else(directorio_motor);
            let binario = dir.join("realesrgan-ncnn-vulkan.exe");
            if !binario.exists() {
                return Err(
                    "El motor de IA local no está instalado en esta PC. Instálalo desde Configuración."
                        .to_string(),
                );
            }
            let modelos = dir.join("models");
            if !modelos.is_dir() {
                return Err("No se encuentra la carpeta de modelos del motor local.".to_string());
            }

            let upscaler = Upscaler::new(binario, modelos, 0, 600);
            upscaler
                .upscale(entrada, &salida, escala, modelo.id.as_ref())
                .await
                .map_err(|e| format!("{e}"))?;

            Ok(Resultado {
                ruta_salida: salida,
                duracion_seg: inicio.elapsed().as_secs_f64(),
                gpu: "NCNN Vulkan".to_string(),
            })
        }
    }
}

/// Adaptadores GPU disponibles, para el chip de estado de la cabecera.
pub fn adaptadores() -> Vec<String> {
    prisma_upscaler_processing::spatial::adapters()
}

/// Localiza la imagen de comparativa de un modelo (las mismas vistas previas
/// que muestra el selector de la interfaz original en `desktop/public/models`).
pub fn ruta_previa(archivo: &str) -> Option<PathBuf> {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let candidatos: Vec<PathBuf> = [
        Some(PathBuf::from("desktop/public/models")),
        Some(PathBuf::from("public/models")),
        exe_dir
            .as_ref()
            .map(|d| d.join("../../../desktop/public/models")),
        exe_dir
            .as_ref()
            .map(|d| d.join("../../../../desktop/public/models")),
    ]
    .into_iter()
    .flatten()
    .map(|base| base.join(archivo))
    .collect();

    candidatos.into_iter().find(|ruta| ruta.exists())
}

/// Motor de un modelo, para las etiquetas de la interfaz.
pub fn motor_de(modelo: &Modelo) -> Option<Engine> {
    modelo.motor
}
