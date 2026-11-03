use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

#[derive(Debug, thiserror::Error)]
pub enum UpscaleError {
    #[error("El binario del motor no existe en la ruta: {0}")]
    BinaryNotFound(String),
    #[error("El directorio de modelos no existe: {0}")]
    ModelsNotFound(String),
    #[error("Tiempo de ejecución excedido ({0:?})")]
    Timeout(Duration),
    #[error("Fallo al ejecutar el proceso: {0}")]
    ExecutionFailed(String),
    #[error("El proceso terminó con código {code:?}: {stderr}")]
    ProcessFailed { code: Option<i32>, stderr: String },
    #[error("El archivo escalado de salida no se generó")]
    OutputMissing,
    #[error("Error de I/O: {0}")]
    Io(#[from] std::io::Error),
}

pub struct Upscaler {
    binary_path: PathBuf,
    models_dir: PathBuf,
    gpu_id: i32,
    timeout_duration: Duration,
}

impl Upscaler {
    pub fn new(
        binary_path: impl Into<PathBuf>,
        models_dir: impl Into<PathBuf>,
        gpu_id: i32,
        timeout_secs: u64,
    ) -> Self {
        Self {
            binary_path: binary_path.into(),
            models_dir: models_dir.into(),
            gpu_id,
            timeout_duration: Duration::from_secs(timeout_secs),
        }
    }

    /// Normaliza el nombre del modelo.
    /// Por ejemplo "digital-art" -> "realesrgan-x4plus-anime"
    pub fn normalize_model_name(raw_model: &str) -> String {
        let lowered = raw_model.trim().to_lowercase();
        match lowered.as_str() {
            "digital-art" | "arte-digital" | "anime" => "realesrgan-x4plus-anime".to_string(),
            "photo" | "foto" | "general" => "realesrgan-x4plus".to_string(),
            "remacri" => "remacri".to_string(),
            "ultrasharp" | "ultra-sharp" => "ultrasharp".to_string(),
            "ultramix" | "ultramix_balanced" => "ultramix_balanced".to_string(),
            m if m.contains("animesharp") => "animesharp".to_string(),
            other if !other.is_empty() => raw_model.trim().to_string(),
            _ => "realesrgan-x4plus".to_string(),
        }
    }

    pub async fn upscale(
        &self,
        input_path: &Path,
        output_path: &Path,
        scale: u32,
        model_name: &str,
    ) -> Result<(), UpscaleError> {
        if !self.binary_path.exists() {
            return Err(UpscaleError::BinaryNotFound(
                self.binary_path.display().to_string(),
            ));
        }
        if !self.models_dir.exists() {
            return Err(UpscaleError::ModelsNotFound(
                self.models_dir.display().to_string(),
            ));
        }

        let model = Self::normalize_model_name(model_name);
        let task_input = input_path.to_owned();
        let prepared = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
            let work = tempfile::tempdir()?;
            let normalized = work.path().join("input.png");
            crate::image_io::normalize_png(&task_input, &normalized)?;
            Ok((work, normalized))
        })
        .await
        .map_err(|e| UpscaleError::ExecutionFailed(e.to_string()))?
        .map_err(|e| UpscaleError::ExecutionFailed(e.to_string()))?;
        let (_input_work, normalized_input) = prepared;
        let input_path = normalized_input.as_path();

        // Los modelos basados en arquitectura x4 (realesrgan-x4plus, anime, remacri, ultrasharp, ultramix)
        // sufren un bug crítico de desajuste de mosaicos (tiling) dentro de realesrgan-ncnn-vulkan
        // cuando se invoca directamente con -s 2 o -s 3.
        // La solución oficial (utilizada por Upscayl) es ejecutar siempre la inferencia a su escala nativa 4x
        // y随后 realizar un reescalado de alta fidelidad con filtro Lanczos3 al tamaño solicitado (2x o 3x).
        let is_downscale_needed = scale != 4 && (scale == 2 || scale == 3);
        let actual_engine_scale = if is_downscale_needed { 4 } else { scale };
        let engine_output_path = if is_downscale_needed {
            output_path.with_extension("raw_4x_temp.png")
        } else {
            output_path.to_path_buf()
        };

        let bin_parent = self.binary_path.parent().unwrap_or(Path::new("."));
        let models_arg = if self.models_dir.starts_with(bin_parent) {
            self.models_dir
                .strip_prefix(bin_parent)
                .unwrap_or(Path::new("models"))
        } else {
            &self.models_dir
        };

        // Ejecutar con mosaicos (tiling) adaptativos para prevenir fallos de asignación de VRAM
        // en GPUs integradas (Vulkan vkAllocateMemory failed -2) o tarjetas con VRAM reducida.
        let tile_candidates = ["64", "32"];
        let mut last_error = None;
        let mut engine_succeeded = false;

        for tile in tile_candidates {
            let mut cmd = Command::new(&self.binary_path);
            cmd.kill_on_drop(true);
            cmd.current_dir(bin_parent)
                .arg("-i")
                .arg(input_path)
                .arg("-o")
                .arg(&engine_output_path)
                .arg("-s")
                .arg(actual_engine_scale.to_string())
                .arg("-m")
                .arg(models_arg)
                .arg("-n")
                .arg(&model)
                .arg("-g")
                .arg(self.gpu_id.to_string())
                .arg("-t")
                .arg(tile);

            tracing::info!(
                "Invocando inferencia NCNN: {:?} -i {:?} -o {:?} -s {} (escala final: {}x) -n {} -g {} -t {}",
                self.binary_path,
                input_path,
                engine_output_path,
                actual_engine_scale,
                scale,
                model,
                self.gpu_id,
                tile
            );

            let child = cmd.output();

            let output = timeout(self.timeout_duration, child)
                .await
                .map_err(|_| UpscaleError::Timeout(self.timeout_duration))?
                .map_err(|e| UpscaleError::ExecutionFailed(e.to_string()))?;

            if output.status.success() && engine_output_path.exists() {
                engine_succeeded = true;
                break;
            }

            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let _ = tokio::fs::remove_file(&engine_output_path).await;
            let err_msg = if !stderr.trim().is_empty() {
                stderr.clone()
            } else {
                stdout.clone()
            };

            if err_msg.contains("vkAllocateMemory failed")
                || err_msg.contains("out of device memory")
            {
                tracing::warn!(
                    "Fallo de asignación de memoria Vulkan con tile {}. Reintentando...",
                    tile
                );
                last_error = Some(UpscaleError::ProcessFailed {
                    code: output.status.code(),
                    stderr: format!(
                        "Memoria de GPU insuficiente con tile {}: {}",
                        tile,
                        err_msg.trim()
                    ),
                });
                continue;
            } else {
                tracing::error!(
                    "Motor falló: status={:?}, stdout={}, stderr={}",
                    output.status.code(),
                    stdout,
                    stderr
                );
                return Err(UpscaleError::ProcessFailed {
                    code: output.status.code(),
                    stderr: err_msg,
                });
            }
        }

        if !engine_succeeded {
            return Err(last_error.unwrap_or(UpscaleError::OutputMissing));
        }

        // Si se solicitó 2x o 3x, redimensionar la imagen 4x con Lanczos3
        if is_downscale_needed {
            let temp_path = engine_output_path.clone();
            let out_target = output_path.to_path_buf();

            tokio::task::spawn_blocking(move || -> Result<(), UpscaleError> {
                let img_4x = image::open(&temp_path).map_err(|e| {
                    UpscaleError::ExecutionFailed(format!(
                        "Error leyendo imagen 4x intermedia: {}",
                        e
                    ))
                })?;

                let target_w = ((img_4x.width() as f64 / 4.0) * scale as f64).round() as u32;
                let target_h = ((img_4x.height() as f64 / 4.0) * scale as f64).round() as u32;

                tracing::info!(
                    "Redimensionando salida 4x ({}x{}) a {}x ({}x{}) con filtro Lanczos3",
                    img_4x.width(),
                    img_4x.height(),
                    scale,
                    target_w,
                    target_h
                );

                let resized = image::imageops::resize(
                    &img_4x,
                    target_w,
                    target_h,
                    image::imageops::FilterType::Lanczos3,
                );

                resized.save(&out_target).map_err(|e| {
                    UpscaleError::ExecutionFailed(format!(
                        "Error guardando imagen escalada final: {}",
                        e
                    ))
                })?;

                let _ = std::fs::remove_file(&temp_path);
                Ok(())
            })
            .await
            .map_err(|e| {
                UpscaleError::ExecutionFailed(format!(
                    "Fallo en tarea asíncrona de reescalado: {}",
                    e
                ))
            })??;
        }

        if !output_path.exists() {
            return Err(UpscaleError::OutputMissing);
        }

        Ok(())
    }
}
