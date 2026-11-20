use std::path::{Path, PathBuf};
mod model_files;

#[tauri::command]
fn get_default_server_url() -> String {
    std::env::var("PRISMA_UPSCALER_URL").unwrap_or_else(|_| "http://localhost:8085".to_string())
}

#[tauri::command]
fn list_images_in_dir(dir_path: String) -> Result<Vec<String>, String> {
    let path = Path::new(&dir_path);
    if !path.is_dir() {
        return Err("La ruta especificada no es un directorio válido".into());
    }

    let valid_exts = ["png", "jpg", "jpeg", "webp", "heic", "heif", "avif"];
    let mut results = Vec::new();

    let entries = std::fs::read_dir(path).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let entry_path = entry.path();
        if entry_path.is_file() {
            if let Some(ext) = entry_path.extension().and_then(|e| e.to_str()) {
                if valid_exts.contains(&ext.to_lowercase().as_str()) {
                    let file_name = entry_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    if !file_name.contains("_upscaled_")
                        && !file_name.to_lowercase().contains("-prisma-upscaler-x")
                    {
                        results.push(entry_path.display().to_string());
                    }
                }
            }
        }
    }

    results.sort();
    Ok(results)
}

#[tauri::command]
async fn read_image_data_url(file_path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let (bytes, mime) = prisma_upscaler_processing::image_io::preview(Path::new(&file_path))
            .map_err(|e| format!("{e:#}"))?;
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        Ok(format!("data:{mime};base64,{encoded}"))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn read_image_bytes(file_path: String) -> Result<Vec<u8>, String> {
    let path = Path::new(&file_path);
    if !path.exists() {
        return Err("El archivo no existe".into());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_upscaled_file(output_path: String, image_bytes: Vec<u8>) -> Result<(), String> {
    let path = PathBuf::from(&output_path);
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| {
            format!("No se pudo crear la salida; utiliza otro nombre si ya existe: {e}")
        })?;
    file.write_all(&image_bytes).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn show_in_folder(file_path: String) -> Result<(), String> {
    let win_path = file_path.replace('/', "\\");
    let target = Path::new(&win_path);
    if !target.exists() {
        return Err("La ruta no existe".into());
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if target.is_file() {
            let _ = Command::new("explorer")
                .arg("/select,")
                .arg(&win_path)
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            let _ = Command::new("explorer")
                .arg(&win_path)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(target.parent().unwrap_or(target))
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        Command::new("rundll32")
            .arg("url.dll,FileProtocolHandler")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        use std::process::Command;
        Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_launch_args() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        let candidate = &args[1];
        if candidate.starts_with("prisma-upscaler://")
            || candidate.starts_with("aurora-synapse://upscaler/")
        {
            if let Some(pos) = candidate.find("path=") {
                let path_part = &candidate[pos + 5..];
                let clean_path = path_part.split('&').next().unwrap_or(path_part);
                let decoded = clean_path
                    .replace("%20", " ")
                    .replace("%2F", "/")
                    .replace("%5C", "\\")
                    .replace("%3A", ":")
                    .replace("%3a", ":");
                return Some(decoded);
            }
        } else if std::path::Path::new(candidate).exists() {
            return Some(candidate.clone());
        }
    }
    None
}

#[tauri::command]
fn save_clipboard_image(data_url: String) -> Result<String, String> {
    let base64_str = if let Some(pos) = data_url.find(",") {
        &data_url[pos + 1..]
    } else {
        &data_url
    };

    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_str)
        .map_err(|e| format!("Error decodificando base64 del portapapeles: {}", e))?;

    let temp_dir = std::env::temp_dir().join("prisma_upscaler");
    if !temp_dir.exists() {
        let _ = std::fs::create_dir_all(&temp_dir);
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    let file_path = temp_dir.join(format!("Imagen_del_Portapapeles_{}.png", timestamp));
    std::fs::write(&file_path, &bytes)
        .map_err(|e| format!("Error guardando archivo temporal: {}", e))?;

    Ok(file_path.display().to_string())
}

#[derive(serde::Serialize)]
pub struct LocalEngineInfo {
    pub spatial_devices: Vec<String>,
    pub visual_enhancer_configured: bool,
    pub installed: bool,
    pub engine_dir: String,
    pub binary_path: String,
    pub models_dir: String,
    pub models: Vec<String>,
    pub onnx_models: Vec<String>,
}

pub fn get_engine_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("PRISMA_ENGINE_DIR") {
        let p = PathBuf::from(custom);
        if p.exists() {
            return p;
        }
    }

    let cwd = std::env::current_dir().unwrap_or_default();

    // 1. engine/ junto al directorio de trabajo actual
    let cwd_engine = cwd.join("engine");
    if cwd_engine.join("realesrgan-ncnn-vulkan.exe").exists() {
        return cwd_engine;
    }

    // 2. Modo desarrollo desde carpeta desktop: desktop/src-tauri/engine
    let dev_tauri_engine = cwd.join("src-tauri").join("engine");
    if dev_tauri_engine.join("realesrgan-ncnn-vulkan.exe").exists() {
        return dev_tauri_engine;
    }

    // 3. Modo desarrollo desde raíz del repositorio: desktop/src-tauri/engine
    let root_dev_engine = cwd.join("desktop").join("src-tauri").join("engine");
    if root_dev_engine.join("realesrgan-ncnn-vulkan.exe").exists() {
        return root_dev_engine;
    }

    // 4. Junto al ejecutable compilado (instalación en producción o debug)
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let app_engine = parent.join("engine");
            if app_engine.join("realesrgan-ncnn-vulkan.exe").exists() {
                return app_engine;
            }
            // En desarrollo cargo target/debug/../../engine -> src-tauri/engine
            let target_debug_engine = parent.join("..").join("..").join("engine");
            if target_debug_engine
                .join("realesrgan-ncnn-vulkan.exe")
                .exists()
            {
                if let Ok(canonical) = target_debug_engine.canonicalize() {
                    return canonical;
                }
                return target_debug_engine;
            }
        }
    }

    // 5. Directorio canónico en AppData del usuario (Windows)
    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            let local_engine = PathBuf::from(local_app_data)
                .join("PrismaUpscaler")
                .join("engine");
            if local_engine.join("realesrgan-ncnn-vulkan.exe").exists() {
                return local_engine;
            }
        }
    }

    // Fallback prioritario: si existe src-tauri/engine devolverlo
    if dev_tauri_engine.exists() {
        return dev_tauri_engine;
    }

    if cwd.join("Cargo.toml").exists() || cwd.join("package.json").exists() {
        return cwd_engine;
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(local_app_data)
                .join("PrismaUpscaler")
                .join("engine");
        }
    }

    cwd_engine
}

#[tauri::command]
fn check_local_engine() -> LocalEngineInfo {
    let engine_dir = get_engine_dir();
    let binary_path = engine_dir.join("realesrgan-ncnn-vulkan.exe");
    let models_dir = engine_dir.join("models");

    let installed = binary_path.exists() && models_dir.exists();
    let mut models = Vec::new();
    let mut onnx_models = Vec::new();

    if models_dir.exists() {
        if let Ok(entries) = std::fs::read_dir(&models_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                        let lower = ext.to_lowercase();
                        if lower == "bin" {
                            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                                models.push(stem.to_string());
                            }
                        } else if lower == "onnx" {
                            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                                onnx_models.push(stem.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    models.sort();
    onnx_models.sort();

    LocalEngineInfo {
        spatial_devices: prisma_upscaler_processing::spatial::adapters(),
        visual_enhancer_configured: prisma_upscaler_processing::visual_enhancer_available(),
        installed,
        engine_dir: engine_dir.display().to_string(),
        binary_path: binary_path.display().to_string(),
        models_dir: models_dir.display().to_string(),
        models,
        onnx_models,
    }
}

#[tauri::command]
async fn install_local_engine() -> Result<LocalEngineInfo, String> {
    const URL: &str = "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip";

    let engine_dir = get_engine_dir();
    if !engine_dir.exists() {
        std::fs::create_dir_all(&engine_dir)
            .map_err(|e| format!("Error creando carpeta para motor local: {}", e))?;
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("Error creando cliente HTTP: {}", e))?;

    let response = client
        .get(URL)
        .send()
        .await
        .map_err(|e| format!("Error descargando motor de Real-ESRGAN: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "Fallo descarga HTTP del motor: status {}",
            response.status()
        ));
    }

    let bytes = response
        .bytes()
        .await
        .map_err(|e| format!("Error leyendo bytes del motor: {}", e))?;

    let temp_zip = std::env::temp_dir().join("realesrgan-ncnn-vulkan-temp.zip");
    std::fs::write(&temp_zip, &bytes)
        .map_err(|e| format!("Error guardando archivo ZIP temporal: {}", e))?;

    // Intentar descompresión con tar.exe o PowerShell
    let tar_res = std::process::Command::new("tar.exe")
        .arg("-xf")
        .arg(&temp_zip)
        .arg("-C")
        .arg(&engine_dir)
        .status();

    let extracted = match tar_res {
        Ok(status) if status.success() => true,
        _ => {
            let ps_res = std::process::Command::new("powershell")
                .arg("-NoProfile")
                .arg("-Command")
                .arg(format!(
                    "Expand-Archive -Path '{}' -DestinationPath '{}' -Force",
                    temp_zip.display(),
                    engine_dir.display()
                ))
                .status();
            match ps_res {
                Ok(s) => s.success(),
                Err(_) => false,
            }
        }
    };

    let _ = std::fs::remove_file(&temp_zip);

    if !extracted {
        return Err("Error descomprimiendo el archivo zip del motor local".into());
    }

    let binary_path = engine_dir.join("realesrgan-ncnn-vulkan.exe");
    if !binary_path.exists() {
        return Err(format!(
            "La extracción se completó pero no se encontró realesrgan-ncnn-vulkan.exe en {}",
            engine_dir.display()
        ));
    }

    // Asegurar la presencia exclusiva de los 5 modelos iniciales oficiales
    let models_dir = engine_dir.join("models");
    let core_addons = [
        ("ultrasharp", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.param", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.bin"),
        ("remacri", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.param", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.bin"),
        ("ultramix_balanced", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.param", "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.bin"),
    ];
    for (name, param_url, bin_url) in core_addons {
        let p = models_dir.join(format!("{}.param", name));
        let b = models_dir.join(format!("{}.bin", name));
        if !p.exists() || !b.exists() {
            if let Ok(param_resp) = client.get(param_url).send().await {
                if param_resp.status().is_success() {
                    if let Ok(p_bytes) = param_resp.bytes().await {
                        let _ = std::fs::write(&p, &p_bytes);
                    }
                }
            }
            if let Ok(bin_resp) = client.get(bin_url).send().await {
                if bin_resp.status().is_success() {
                    if let Ok(b_bytes) = bin_resp.bytes().await {
                        let _ = std::fs::write(&b, &b_bytes);
                    }
                }
            }
        }
    }

    Ok(check_local_engine())
}

#[tauri::command]
async fn download_optional_model(model_id: String) -> Result<LocalEngineInfo, String> {
    let engine_dir = get_engine_dir();
    let models_dir = engine_dir.join("models");
    if !models_dir.exists() {
        std::fs::create_dir_all(&models_dir)
            .map_err(|e| format!("Error creando carpeta de modelos: {}", e))?;
    }

    let (param_url, bin_url, base_name) = match model_id.trim().to_lowercase().as_str() {
        "ultrasharp" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.bin",
            "ultrasharp",
        ),
        "remacri" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.bin",
            "remacri",
        ),
        "ultramix_balanced" | "ultramix" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.bin",
            "ultramix_balanced",
        ),
        "siax_anime" | "siax" => (
            "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.param",
            "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.bin",
            "siax_anime",
        ),
        "animesharp" => (
            "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.param",
            "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.bin",
            "animesharp",
        ),
        other => return Err(format!("Modelo opcional desconocido: {}", other)),
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .map_err(|e| format!("Error creando cliente HTTP: {}", e))?;

    let param_path = models_dir.join(format!("{}.param", base_name));
    let bin_path = models_dir.join(format!("{}.bin", base_name));

    // Descargar .param
    let param_resp = client
        .get(param_url)
        .send()
        .await
        .map_err(|e| format!("Error descargando archivo .param de {}: {}", base_name, e))?;
    if !param_resp.status().is_success() {
        return Err(format!(
            "Fallo HTTP al descargar .param: status {}",
            param_resp.status()
        ));
    }
    let param_bytes = param_resp
        .bytes()
        .await
        .map_err(|e| format!("Error leyendo bytes .param: {}", e))?;
    std::fs::write(&param_path, &param_bytes)
        .map_err(|e| format!("Error guardando archivo .param: {}", e))?;

    // Descargar .bin
    let bin_resp = client
        .get(bin_url)
        .send()
        .await
        .map_err(|e| format!("Error descargando archivo .bin de {}: {}", base_name, e))?;
    if !bin_resp.status().is_success() {
        let _ = std::fs::remove_file(&param_path);
        return Err(format!(
            "Fallo HTTP al descargar .bin: status {}",
            bin_resp.status()
        ));
    }
    let bin_bytes = bin_resp
        .bytes()
        .await
        .map_err(|e| format!("Error leyendo bytes .bin: {}", e))?;
    std::fs::write(&bin_path, &bin_bytes)
        .map_err(|e| format!("Error guardando archivo .bin: {}", e))?;

    Ok(check_local_engine())
}

#[derive(serde::Serialize)]
pub struct LocalUpscaleResult {
    pub output_path: String,
    pub duration_secs: f64,
}

/// Convierte el nombre elegido por el usuario en un nombre de archivo seguro.
/// Elimina caracteres no válidos en Windows y separadores de ruta; si queda
/// vacío, recurre al nombre predeterminado.
fn safe_output_stem(requested: Option<&str>, fallback: String) -> String {
    let cleaned: String = requested
        .unwrap_or("")
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let cleaned = cleaned.trim().trim_matches('.').trim().to_string();
    if cleaned.is_empty() {
        fallback
    } else {
        cleaned
    }
}

#[tauri::command]
async fn upscale_local_native(
    input_path: String,
    scale: u32,
    model: String,
    custom_output_dir: Option<String>,
    output_stem: Option<String>,
) -> Result<LocalUpscaleResult, String> {
    if matches!(model.as_str(), "nis" | "fsr1" | "dlss-nr" | "rtx-video") {
        let engine = model
            .parse::<prisma_upscaler_processing::Engine>()
            .map_err(|e| e.to_string())?;
        let input = PathBuf::from(&input_path);
        let output_dir = custom_output_dir
            .as_ref()
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                if input_path.to_lowercase().contains("temp") {
                    PathBuf::from(get_default_output_dir())
                } else {
                    input.parent().unwrap_or(Path::new(".")).to_owned()
                }
            });
        std::fs::create_dir_all(&output_dir).map_err(|e| e.to_string())?;
        let stem = input
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("imagen");
        let output_name = safe_output_stem(
            output_stem.as_deref(),
            format!("{stem}-prisma-upscaler-x{scale}"),
        );
        let output = output_dir.join(format!("{output_name}.png"));
        let start = std::time::Instant::now();
        let output_path = output.display().to_string();
        tokio::task::spawn_blocking(move || {
            prisma_upscaler_processing::process(&input, &output, engine, scale, 0.5, None)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
        return Ok(LocalUpscaleResult {
            output_path,
            duration_secs: start.elapsed().as_secs_f64(),
        });
    }
    let start_time = std::time::Instant::now();
    let engine_dir = get_engine_dir();
    let bin_path = engine_dir.join("realesrgan-ncnn-vulkan.exe");
    let models_dir = engine_dir.join("models");

    if !bin_path.exists() {
        return Err("El motor de IA local no está instalado en esta PC. Por favor instálalo desde Configuración.".into());
    }
    if !models_dir.exists() {
        return Err("La carpeta de modelos del motor no existe.".into());
    }

    let in_path = PathBuf::from(&input_path);
    if !in_path.exists() {
        return Err("El archivo de entrada no existe".into());
    }

    let file_stem = in_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("imagen");
    let ext = in_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");
    let out_file_name = format!(
        "{}.{}",
        safe_output_stem(
            output_stem.as_deref(),
            format!("{}-prisma-upscaler-x{}", file_stem, scale)
        ),
        ext
    );

    let out_dir = if let Some(ref custom) = custom_output_dir {
        PathBuf::from(custom)
    } else {
        let parent = in_path.parent().unwrap_or(Path::new("."));
        let p_str = in_path.to_string_lossy().to_lowercase();
        if p_str.contains("temp") || p_str.contains("prisma_upscaler") {
            PathBuf::from(get_default_output_dir())
        } else {
            parent.to_path_buf()
        }
    };

    if !out_dir.exists() {
        std::fs::create_dir_all(&out_dir)
            .map_err(|e| format!("Error creando carpeta de salida: {}", e))?;
    }

    let final_output_path = out_dir.join(&out_file_name);

    let normalized_model: String = match model.trim().to_lowercase().as_str() {
        "digital-art" | "arte-digital" | "anime" => "realesrgan-x4plus-anime".to_string(),
        "photo" | "foto" | "general" => "realesrgan-x4plus".to_string(),
        "remacri" => "remacri".to_string(),
        "ultrasharp" | "ultra-sharp" => "ultrasharp".to_string(),
        "ultramix" | "ultramix_balanced" => "ultramix_balanced".to_string(),
        "siax" | "siax_anime" => "siax_anime".to_string(),
        m if m.contains("animesharp") => "animesharp".to_string(),
        m if m.contains("animevideo") => match scale {
            2 => "realesr-animevideov3-x2".to_string(),
            3 => "realesr-animevideov3-x3".to_string(),
            _ => "realesr-animevideov3-x4".to_string(),
        },
        other if !other.is_empty() => model.clone(),
        _ => "realesrgan-x4plus-anime".to_string(),
    };

    let is_native_scale = normalized_model.ends_with(&format!("-x{}", scale));
    let is_downscale_needed = !is_native_scale && scale != 4 && (scale == 2 || scale == 3);
    let actual_engine_scale = if is_native_scale {
        scale
    } else if is_downscale_needed {
        4
    } else {
        scale
    };

    let source_to_decode = in_path.clone();
    let (_input_work, in_path) = tokio::task::spawn_blocking(move || -> Result<_, String> {
        let work = tempfile::tempdir().map_err(|e| e.to_string())?;
        let input = work.path().join("input.png");
        prisma_upscaler_processing::image_io::normalize_png(&source_to_decode, &input)
            .map_err(|e| format!("{e:#}"))?;
        Ok((work, input))
    })
    .await
    .map_err(|e| e.to_string())??;
    let engine_output_path = if is_downscale_needed {
        final_output_path.with_extension("raw_4x_temp.png")
    } else {
        final_output_path.clone()
    };

    // Ejecutar con mosaicos (tiling) adaptativos para prevenir "vkAllocateMemory failed -2"
    // en GPUs integradas (AMD Radeon 780M / 680M / Intel Iris) o con VRAM compartida.
    // Tile 64 es el tamaño óptimo balanceado entre estabilidad de VRAM y velocidad.
    let tile_candidates = ["64", "32"];
    let mut last_error_msg = String::new();
    let mut engine_succeeded = false;

    // En Windows, realesrgan-ncnn-vulkan concatena automáticamente el directorio del ejecutable
    // a la ruta especificada en -m si no es relativa simple ("models").
    // Por ende, ejecutamos el proceso desde engine_dir y pasamos "-m models" para evitar
    // duplicación de rutas absolutas (_wfopen C:\engine\C:\engine\models failed).
    let models_arg_owned: String = if models_dir.starts_with(&engine_dir) {
        "models".to_string()
    } else {
        models_dir.to_str().unwrap_or("models").to_string()
    };
    let models_arg = models_arg_owned.as_str();

    for tile in tile_candidates {
        let mut cmd = tokio::process::Command::new(&bin_path);
        cmd.current_dir(&engine_dir)
            .arg("-i")
            .arg(&in_path)
            .arg("-o")
            .arg(&engine_output_path)
            .arg("-s")
            .arg(actual_engine_scale.to_string())
            .arg("-m")
            .arg(models_arg)
            .arg("-n")
            .arg(&normalized_model)
            .arg("-g")
            .arg("0")
            .arg("-t")
            .arg(tile);

        #[cfg(target_os = "windows")]
        {
            cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
        }

        let output = cmd
            .output()
            .await
            .map_err(|e| format!("Error al invocar motor NCNN: {}", e))?;

        if output.status.success() && engine_output_path.exists() {
            engine_succeeded = true;
            break;
        }

        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let _ = tokio::fs::remove_file(&engine_output_path).await;
        let err_msg = if !stderr.trim().is_empty() {
            stderr
        } else {
            stdout
        };

        if err_msg.contains("vkAllocateMemory failed") || err_msg.contains("out of device memory") {
            last_error_msg = format!("Memoria insuficiente con tile {}: {}", tile, err_msg.trim());
            continue;
        } else {
            return Err(format!(
                "Fallo del motor de inferencia NCNN: {}",
                err_msg.trim()
            ));
        }
    }

    if !engine_succeeded {
        // En GPUs integradas con VRAM compartida reducida (e.g. AMD Radeon 780M / Intel Iris),
        // si un modelo denso (como AnimeSharp o NMKD Siax) produce vkAllocateMemory failed,
        // intentamos automáticamente con el modelo ligero de alta compatibilidad (realesrgan-x4plus-anime / realesr-animevideov3).
        if last_error_msg.contains("vkAllocateMemory failed")
            || last_error_msg.contains("out of device memory")
        {
            let fallback_model = if normalized_model.contains("anime")
                || normalized_model.contains("art")
                || normalized_model.contains("sharp")
            {
                "realesrgan-x4plus-anime"
            } else {
                "realesr-animevideov3-x4"
            };

            if fallback_model != normalized_model.as_str() {
                let mut fallback_cmd = tokio::process::Command::new(&bin_path);
                fallback_cmd
                    .current_dir(&engine_dir)
                    .arg("-i")
                    .arg(&in_path)
                    .arg("-o")
                    .arg(&engine_output_path)
                    .arg("-s")
                    .arg(actual_engine_scale.to_string())
                    .arg("-m")
                    .arg(models_arg)
                    .arg("-n")
                    .arg(fallback_model)
                    .arg("-g")
                    .arg("0")
                    .arg("-t")
                    .arg("64");

                #[cfg(target_os = "windows")]
                {
                    fallback_cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
                }

                if let Ok(fallback_out) = fallback_cmd.output().await {
                    if fallback_out.status.success() && engine_output_path.exists() {
                        engine_succeeded = true;
                    }
                }
            }
        }
    }

    if !engine_succeeded {
        return Err(format!(
            "Fallo del motor de inferencia NCNN tras reintentos adaptativos: {}",
            last_error_msg
        ));
    }

    if is_downscale_needed {
        let temp_path = engine_output_path.clone();
        let target_out = final_output_path.clone();

        tokio::task::spawn_blocking(move || -> Result<(), String> {
            let img_4x = image::open(&temp_path)
                .map_err(|e| format!("Error leyendo imagen intermedia 4x: {}", e))?;
            let target_w = ((img_4x.width() as f64 / 4.0) * scale as f64).round() as u32;
            let target_h = ((img_4x.height() as f64 / 4.0) * scale as f64).round() as u32;
            let resized = image::imageops::resize(
                &img_4x,
                target_w,
                target_h,
                image::imageops::FilterType::Lanczos3,
            );
            resized
                .save(&target_out)
                .map_err(|e| format!("Error guardando salida reescalada: {}", e))?;
            let _ = std::fs::remove_file(&temp_path);
            Ok(())
        })
        .await
        .map_err(|e| format!("Error en hilo de reescalado: {}", e))??;
    }

    let duration_secs = start_time.elapsed().as_secs_f64();

    Ok(LocalUpscaleResult {
        output_path: final_output_path.display().to_string(),
        duration_secs,
    })
}

#[tauri::command]
fn get_default_output_dir() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            let pictures = PathBuf::from(userprofile)
                .join("Pictures")
                .join("Prisma Upscaler");
            if !pictures.exists() {
                let _ = std::fs::create_dir_all(&pictures);
            }
            return pictures.display().to_string();
        }
    }
    std::env::temp_dir().display().to_string()
}

#[tauri::command]
fn open_models_folder() -> Result<(), String> {
    let engine_dir = get_engine_dir();
    let models_dir = engine_dir.join("models");
    if !models_dir.exists() {
        let _ = std::fs::create_dir_all(&models_dir);
    }
    show_in_folder(models_dir.display().to_string())
}

#[tauri::command]
fn import_model_file(source_path: String) -> Result<String, String> {
    let src = Path::new(&source_path);
    if !src.exists() || !src.is_file() {
        return Err("El archivo de modelo especificado no existe".into());
    }
    let engine_dir = get_engine_dir();
    let models_dir = engine_dir.join("models");
    if !models_dir.exists() {
        std::fs::create_dir_all(&models_dir).map_err(|e| e.to_string())?;
    }
    let file_name = src.file_name().ok_or("Nombre de archivo inválido")?;
    let dest = models_dir.join(file_name);
    std::fs::copy(src, &dest).map_err(|e| format!("Error al copiar modelo: {}", e))?;
    Ok(file_name.to_string_lossy().to_string())
}

#[tauri::command]
fn remove_local_model(model_id: String) -> Result<LocalEngineInfo, String> {
    model_files::remove_model_files(&get_engine_dir().join("models"), &model_id)?;
    Ok(check_local_engine())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            #[cfg(debug_assertions)]
            {
                use tauri::Manager;
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_title("Prisma Upscaler DEV · Super-Resolución por IA");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_default_server_url,
            get_launch_args,
            get_default_output_dir,
            save_clipboard_image,
            list_images_in_dir,
            read_image_data_url,
            read_image_bytes,
            save_upscaled_file,
            show_in_folder,
            open_models_folder,
            import_model_file,
            remove_local_model,
            open_url,
            check_local_engine,
            install_local_engine,
            download_optional_model,
            upscale_local_native
        ])
        .run(tauri::generate_context!())
        .expect("error running tauri application");
}
