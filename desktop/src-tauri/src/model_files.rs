use std::{fs, path::Path};

const BASE_IDS: &[&str] = &[
    "nis",
    "fsr1",
    "realesrgan-x4plus-anime",
    "realesrgan-x4plus",
    "ultrasharp",
    "remacri",
    "ultramix_balanced",
];

/// Solo elimina archivos del modelo elegido dentro del directorio de modelos.
pub fn remove_model_files(models_dir: &Path, model_id: &str) -> Result<(), String> {
    if model_id.trim().is_empty()
        || model_id == "."
        || model_id == ".."
        || model_id
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
    {
        return Err("Identificador de modelo no válido".into());
    }
    if BASE_IDS.iter().any(|id| id.eq_ignore_ascii_case(model_id)) {
        return Err("Los modelos base no se pueden eliminar desde este catálogo".into());
    }
    let root = models_dir.canonicalize().map_err(|e| e.to_string())?;
    let mut files = Vec::new();
    for entry in fs::read_dir(&root).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let matches_id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .is_some_and(|stem| stem.eq_ignore_ascii_case(model_id));
        let matches_extension = path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|ext| {
                ["bin", "param", "onnx", "safetensors"].contains(&ext.to_ascii_lowercase().as_str())
            });
        if !matches_id || !matches_extension {
            continue;
        }
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        let resolved = path.canonicalize().map_err(|e| e.to_string())?;
        if !metadata.is_file()
            || metadata.file_type().is_symlink()
            || resolved.parent() != Some(root.as_path())
        {
            return Err("El archivo del modelo no es un archivo local válido".into());
        }
        files.push(path);
    }
    if files.is_empty() {
        return Err("El modelo ya no está instalado".into());
    }
    for path in files {
        fs::remove_file(&path)
            .map_err(|e| format!("No se pudo eliminar {}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn removes_only_selected_model_and_protects_base_and_paths() {
        let root = std::env::temp_dir().join(format!(
            "prisma-model-removal-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&root).unwrap();
        for name in [
            "custom.bin",
            "custom.param",
            "custom.onnx",
            "custom.bin.backup",
            "custom-other.bin",
            "realesrgan-x4plus.bin",
        ] {
            fs::write(root.join(name), b"test").unwrap();
        }
        for id in [
            "../custom",
            "..\\custom",
            "C:custom",
            "",
            "..",
            "REALESRGAN-X4PLUS",
        ] {
            assert!(remove_model_files(&root, id).is_err());
        }
        remove_model_files(&root, "CUSTOM").unwrap();
        for name in ["custom.bin", "custom.param", "custom.onnx"] {
            assert!(!root.join(name).exists());
        }
        for name in [
            "custom.bin.backup",
            "custom-other.bin",
            "realesrgan-x4plus.bin",
        ] {
            assert!(root.join(name).exists());
        }
        assert!(remove_model_files(&root, "custom").is_err());
        // La carpeta temporal de esta prueba se conserva para inspección.
    }
}
