use std::path::{Path, PathBuf};

#[tauri::command]
fn get_default_server_url() -> String {
    std::env::var("PRISMA_UPSCALER_URL")
        .unwrap_or_else(|_| "http://192.168.1.251:8085".to_string())
}

#[tauri::command]
fn list_images_in_dir(dir_path: String) -> Result<Vec<String>, String> {
    let path = Path::new(&dir_path);
    if !path.is_dir() {
        return Err("La ruta especificada no es un directorio válido".into());
    }

    let valid_exts = ["png", "jpg", "jpeg", "webp"];
    let mut results = Vec::new();

    let entries = std::fs::read_dir(path).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let entry_path = entry.path();
        if entry_path.is_file() {
            if let Some(ext) = entry_path.extension().and_then(|e| e.to_str()) {
                if valid_exts.contains(&ext.to_lowercase().as_str()) {
                    let file_name = entry_path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if !file_name.contains("_upscaled_") {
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
fn read_image_data_url(file_path: String) -> Result<String, String> {
    let path = Path::new(&file_path);
    if !path.exists() {
        return Err("El archivo no existe".into());
    }

    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("png").to_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };

    use base64::Engine as _;
    let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
    Ok(format!("data:{};base64,{}", mime, encoded))
}

#[tauri::command]
fn save_upscaled_file(output_path: String, image_bytes: Vec<u8>) -> Result<(), String> {
    let path = PathBuf::from(&output_path);
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
    }

    std::fs::write(&path, &image_bytes).map_err(|e| e.to_string())?;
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_default_server_url,
            list_images_in_dir,
            read_image_data_url,
            save_upscaled_file,
            show_in_folder
        ])
        .run(tauri::generate_context!())
        .expect("error running tauri application");
}
