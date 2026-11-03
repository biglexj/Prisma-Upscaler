use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    /// Separate wgpu index; NCNN GPU numbering is independent.
    #[serde(default)]
    pub spatial_gpu: Option<usize>,
    pub host: String,
    pub port: u16,
    pub api_token: String,
    pub upscayl_bin: String,
    pub models_dir: String,
    pub gpu_id: i32,
    pub max_concurrency: usize,
    pub process_timeout_secs: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            spatial_gpu: std::env::var("PRISMA_SPATIAL_GPU")
                .ok()
                .and_then(|v| v.parse().ok()),
            host: "0.0.0.0".to_string(),
            port: 8085,
            api_token: String::new(),
            upscayl_bin: std::env::var("PRISMA_UPSCALER_BIN")
                .unwrap_or_else(|_| "/opt/prisma-upscaler/bin/upscayl-bin".to_string()),
            models_dir: std::env::var("PRISMA_MODELS_DIR")
                .unwrap_or_else(|_| "/opt/prisma-upscaler/models".to_string()),
            gpu_id: std::env::var("PRISMA_GPU_ID")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
            max_concurrency: 1,
            process_timeout_secs: 180,
        }
    }
}

impl ServerConfig {
    pub fn load() -> Self {
        let config_path =
            std::env::var("PRISMA_CONFIG_FILE").unwrap_or_else(|_| "config.toml".to_string());

        if Path::new(&config_path).exists() {
            match std::fs::read_to_string(&config_path) {
                Ok(content) => match toml::from_str(&content) {
                    Ok(cfg) => {
                        tracing::info!("Configuración cargada desde {}", config_path);
                        return cfg;
                    }
                    Err(err) => {
                        tracing::warn!(
                            "Error al parsear {}: {}. Usando valores por defecto.",
                            config_path,
                            err
                        );
                    }
                },
                Err(err) => {
                    tracing::warn!(
                        "Error al leer {}: {}. Usando valores por defecto.",
                        config_path,
                        err
                    );
                }
            }
        }

        Self::default()
    }
}
