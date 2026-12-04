//! Invocación real del motor de escalado.
//!
//! Reutiliza el crate `processing` del proyecto: los modelos de IA
//! (NCNN Vulkan) mediante su ejecutable y los escaladores por shader
//! (NIS, AMD FSR 1) mediante wgpu.

use std::path::{Path, PathBuf};

use prisma_upscaler_processing::ncnn::Upscaler;
use prisma_upscaler_processing::{Engine, process};

use crate::{config::PLANTILLA_NOMBRE_PREDETERMINADA, models::Modelo};

/// Resultado de una inferencia completada.
#[derive(Clone)]
pub struct Resultado {
    pub ruta_salida: PathBuf,
    pub escala: u32,
    pub duracion_seg: f64,
    pub gpu: String,
}

impl Resultado {
    pub fn etiqueta_api(&self) -> Option<&'static str> {
        match self.gpu.as_str() {
            "Servidor remoto" => Some("Servidor remoto"),
            "NCNN Vulkan" => Some("Vulkan"),
            adaptador if adaptador.ends_with(" (Vulkan)") => Some("Vulkan"),
            adaptador if adaptador.ends_with(" (Dx12)") => Some("Direct3D 12"),
            _ => None,
        }
    }
}

/// Prefiere las instalaciones de GPUI y admite las ubicaciones anteriores.
pub fn directorio_motor() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let predeterminado = std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join("PrismaUpscaler/engine"))
        .or_else(|| exe_dir.as_ref().map(|dir| dir.join("engine")))
        .unwrap_or_else(|| PathBuf::from("engine"));

    let candidatos: Vec<PathBuf> = [
        std::env::var_os("PRISMA_ENGINE_DIR").map(PathBuf::from),
        exe_dir.as_ref().map(|d| d.join("engine")),
        Some(predeterminado.clone()),
        exe_dir.as_ref().map(|d| d.join("../../engine")),
        Some(PathBuf::from("engine")),
    ]
    .into_iter()
    .flatten()
    .collect();

    for candidato in candidatos {
        if candidato.join("realesrgan-ncnn-vulkan.exe").exists() {
            return candidato;
        }
    }

    predeterminado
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

pub fn nombre_salida(entrada: &Path, modelo: &str, escala: u32, plantilla: &str) -> String {
    let nombre = entrada
        .file_stem()
        .unwrap_or(std::ffi::OsStr::new("imagen"));
    let nombre = nombre.to_string_lossy();
    let escala = escala.to_string();
    let renderizar = |plantilla: &str| {
        let mut resultado = String::new();
        for parte in plantilla.split_inclusive('}') {
            let Some((literal, marcador)) = parte.rsplit_once('{') else {
                resultado.push_str(parte);
                continue;
            };
            resultado.push_str(literal);
            match marcador.to_ascii_lowercase().as_str() {
                "nombre}" => resultado.push_str(&nombre),
                "escala}" => resultado.push_str(&escala),
                "modelo}" => resultado.push_str(modelo),
                _ => {
                    resultado.push('{');
                    resultado.push_str(marcador);
                }
            }
        }
        let seguro = resultado.replace(|c: char| c.is_control() || "<>:\"/\\|?*".contains(c), "_");
        seguro
            .trim_matches(|c: char| c == '.' || c.is_whitespace())
            .to_string()
    };
    let mut nombre = renderizar(plantilla);
    if nombre.is_empty() {
        nombre = renderizar(PLANTILLA_NOMBRE_PREDETERMINADA);
    }
    let base = nombre
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || ["COM", "LPT"].iter().any(|prefijo| {
            base.strip_prefix(prefijo).is_some_and(|n| {
                ["1", "2", "3", "4", "5", "6", "7", "8", "9", "¹", "²", "³"].contains(&n)
            })
        })
    {
        nombre.insert(0, '_');
    }
    format!("{nombre}.png")
}

pub fn ruta_salida(
    entrada: &Path,
    carpeta: Option<&Path>,
    modelo: &Modelo,
    escala: u32,
    plantilla: &str,
) -> PathBuf {
    carpeta
        .map(PathBuf::from)
        .unwrap_or_else(|| carpeta_salida(entrada))
        .join(nombre_salida(entrada, modelo.id.as_ref(), escala, plantilla))
}

pub fn clave_ruta(ruta: &Path) -> String {
    let absoluta = ruta.canonicalize().or_else(|_| {
        let padre = ruta.parent().unwrap_or_else(|| Path::new("."));
        padre
            .canonicalize()
            .map(|padre| padre.join(ruta.file_name().unwrap_or_default()))
    });
    absoluta
        .as_deref()
        .unwrap_or(ruta)
        .to_string_lossy()
        .to_lowercase()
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
    let salida = ruta_salida(entrada, carpeta, modelo, escala, &opciones.plantilla_nombre);
    if clave_ruta(entrada) == clave_ruta(&salida) {
        return Err(
            "La plantilla de nombre sobrescribiría la imagen original. Cámbiala en Preferencias."
                .into(),
        );
    }
    if opciones.modo == crate::config::Modo::Remoto {
        return crate::servicios::escalar_remoto(entrada, &salida, modelo, escala, opciones, token)
            .await;
    }
    let inicio = std::time::Instant::now();

    let destino_dir = salida.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(destino_dir)
        .map_err(|e| format!("No se pudo crear la carpeta de salida: {e}"))?;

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
                escala,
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
            let temporal = tempfile::tempdir_in(destino_dir)
                .map_err(|e| format!("No se pudo preparar la carpeta de salida: {e}"))?;
            let png = std::path::absolute(temporal.path().join("resultado.png"))
                .map_err(|e| format!("No se pudo preparar la ruta de salida: {e}"))?;
            upscaler
                .upscale(entrada, &png, escala, modelo.id.as_ref())
                .await
                .map_err(|e| format!("{e}"))?;
            std::fs::rename(png, &salida)
                .map_err(|e| format!("No se pudo guardar el resultado: {e}"))?;

            Ok(Resultado {
                ruta_salida: salida,
                escala,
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
    use std::{
        collections::HashMap,
        sync::{Mutex, OnceLock},
    };

    static CACHE: OnceLock<Mutex<HashMap<String, Option<PathBuf>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(encontrada) = guard.get(archivo) {
            return encontrada.clone();
        }
    }

    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let encontrada = [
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
    .find(|ruta| ruta.exists());

    if let Ok(mut guard) = cache.lock() {
        guard.insert(archivo.to_string(), encontrada.clone());
    }
    encontrada
}

/// Motor de un modelo, para las etiquetas de la interfaz.
pub fn motor_de(modelo: &Modelo) -> Option<Engine> {
    modelo.motor
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muestra_la_api_reportada_por_el_motor() {
        for (gpu, etiqueta) in [
            ("AMD Radeon 780M Graphics (Vulkan)", Some("Vulkan")),
            ("AMD Radeon 780M Graphics (Dx12)", Some("Direct3D 12")),
            ("NCNN Vulkan", Some("Vulkan")),
            ("Servidor remoto", Some("Servidor remoto")),
            ("Motor externo sin API reportada", None),
        ] {
            let resultado = Resultado {
                ruta_salida: PathBuf::new(),
                escala: 4,
                duracion_seg: 0.0,
                gpu: gpu.into(),
            };
            assert_eq!(resultado.etiqueta_api(), etiqueta);
        }
    }

    #[test]
    fn genera_nombres_predeterminados_y_personalizados_validos_en_windows() {
        let entrada = Path::new("foto.verano.jpg");
        assert_eq!(
            nombre_salida(entrada, "nis", 4, PLANTILLA_NOMBRE_PREDETERMINADA),
            "foto.verano-prisma-upscaler-x4.png",
        );
        assert_eq!(
            nombre_salida(entrada, "nis", 2, "../{NOMBRE}-{modelo}-{escala}"),
            "_foto.verano-nis-2.png",
        );
        assert_eq!(
            nombre_salida(Path::new("foto-{escala}.jpg"), "nis", 2, "{nombre}-x{escala}"),
            "foto-{escala}-x2.png",
        );
        assert_eq!(nombre_salida(entrada, "nis", 2, "COM1"), "_COM1.png");
        assert_eq!(
            nombre_salida(entrada, "nis", 2, " ... "),
            "foto.verano-prisma-upscaler-x2.png",
        );
    }
}
