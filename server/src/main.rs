mod config;

use axum::{
    extract::{DefaultBodyLimit, Multipart, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use config::ServerConfig;
use prisma_upscaler_processing::{ncnn::Upscaler, Engine};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;

#[derive(Clone)]
struct AppState {
    spatial_devices: Arc<Vec<String>>,
    hostname: Option<Arc<str>>,
    os: Arc<str>,
    config: ServerConfig,
    upscaler: Arc<Upscaler>,
    semaphore: Arc<tokio::sync::Semaphore>,
    active_jobs: Arc<AtomicUsize>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "prisma_upscaler_server=info,tower_http=info".into()),
        )
        .init();

    let mut config = ServerConfig::load();
    // A single worker protects shared/integrated GPU memory for every engine.
    config.max_concurrency = 1;
    let addr = format!("{}:{}", config.host, config.port);

    tracing::info!(
        "Iniciando Prisma Upscaler Server v{}",
        env!("CARGO_PKG_VERSION")
    );
    tracing::info!("Escuchando en: http://{}", addr);
    tracing::info!("Binario motor: {}", config.upscayl_bin);
    tracing::info!("Directorio modelos: {}", config.models_dir);
    tracing::info!("GPU ID asignada: {}", config.gpu_id);
    tracing::info!("Concurrencia máxima: {}", config.max_concurrency);

    let upscaler = Arc::new(Upscaler::new(
        &config.upscayl_bin,
        &config.models_dir,
        config.gpu_id,
        config.process_timeout_secs,
    ));

    let state = AppState {
        spatial_devices: Arc::new(prisma_upscaler_processing::spatial::adapters()),
        hostname: std::fs::read_to_string("/proc/sys/kernel/hostname")
            .ok()
            .or_else(|| std::env::var("COMPUTERNAME").ok())
            .map(|nombre| Arc::from(nombre.trim()))
            .filter(|nombre: &Arc<str>| !nombre.is_empty()),
        os: Arc::from(nombre_sistema()),
        semaphore: Arc::new(tokio::sync::Semaphore::new(config.max_concurrency)),
        active_jobs: Arc::new(AtomicUsize::new(0)),
        upscaler,
        config,
    };

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/synapse", get(health_check).post(synapse_ping_or_dispatch))
        .route("/api/v1/models", get(list_models))
        .route("/api/v1/engines", get(list_engines))
        .route("/api/v1/upscale", post(handle_upscale))
        .layer(DefaultBodyLimit::disable())
        .layer(RequestBodyLimitLayer::new(100 * 1024 * 1024))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

fn nombre_sistema() -> String {
    match std::env::consts::OS {
        "linux" => std::fs::read_to_string("/etc/os-release")
            .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
            .ok()
            .and_then(|texto| {
                texto.lines()
                    .find_map(|linea| linea.strip_prefix("PRETTY_NAME="))
                    .map(|nombre| nombre.trim().trim_matches(['"', '\'']).to_owned())
                    .filter(|nombre| !nombre.is_empty())
            })
            .unwrap_or_else(|| "Linux".into()),
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        otro => otro.into(),
    }
}

async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let binary_exists = std::path::Path::new(&state.config.upscayl_bin).exists();
    let models_exist = std::path::Path::new(&state.config.models_dir).exists();

    Json(json!({
        "status": if (binary_exists && models_exist) || !state.spatial_devices.is_empty() { "ready" } else { "degraded" },
        "service": "prisma-upscaler-server",
        "version": env!("CARGO_PKG_VERSION"),
        "hostname": state.hostname.as_deref(),
        "os": state.os.as_ref(),
        "gpu_id": state.config.gpu_id,
        "active_jobs": state.active_jobs.load(Ordering::Relaxed),
        "max_concurrency": state.config.max_concurrency,
        "engine_ready": binary_exists,
        "models_ready": models_exist,
        "engines": engine_catalog(&state),
        "spatial_devices": state.spatial_devices.as_ref()
    }))
}

async fn synapse_ping_or_dispatch(State(state): State<AppState>) -> impl IntoResponse {
    let binary_exists = std::path::Path::new(&state.config.upscayl_bin).exists();
    let models_exist = std::path::Path::new(&state.config.models_dir).exists();

    Json(json!({
        "status": "ok",
        "synapse_protocol": "1.1.0",
        "app": "prisma-upscaler",
        "version": env!("CARGO_PKG_VERSION"),
        "engine_ready": binary_exists && models_exist,
        "gpu_id": state.config.gpu_id,
        "active_jobs": state.active_jobs.load(Ordering::Relaxed),
    }))
}

fn engine_catalog(state: &AppState) -> serde_json::Value {
    json!([
        {"id":"ncnn","name":"Real-ESRGAN NCNN","available":std::path::Path::new(&state.config.upscayl_bin).is_file() && std::path::Path::new(&state.config.models_dir).is_dir(),"scales":[2,3,4]},
        {"id":"nis","name":"NVIDIA Image Scaling","available":!state.spatial_devices.is_empty(),"scales":[1,2,3,4],"neural":false},
        {"id":"fsr1","name":"AMD FidelityFX FSR 1 (EASU + RCAS)","available":!state.spatial_devices.is_empty(),"scales":[1,2,3,4],"neural":false},
        {"id":"dlss-nr","name":"Visual Enhancer externo (experimental RTX)","available":prisma_upscaler_processing::visual_enhancer_available(),"scales":[1],"experimental":true}
        ,{"id":"rtx-video","name":"RTX Video Super Resolution externo","available":prisma_upscaler_processing::visual_enhancer_available(),"scales":[1,2,3,4],"external":true}
    ])
}
async fn list_engines(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({"engines":engine_catalog(&state),"devices":state.spatial_devices.as_ref()}))
}

async fn list_models(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "engines": engine_catalog(&state),
        "models": [
            {
                "id": "realesrgan-x4plus-anime",
                "aliases": ["digital-art", "anime"],
                "name": "RealESRGAN Anime 4x (Arte Digital)",
                "description": "Modelo insignia para ilustraciones digitales, anime, dibujos 2D y líneas nítidas.",
                "scales": [2, 3, 4]
            },
            {
                "id": "realesrgan-x4plus",
                "name": "RealESRGAN Photo 4x (Fotografía Real)",
                "description": "Modelo insignia para fotos del mundo real con reducción de ruido digital y retención de color.",
                "scales": [2, 3, 4]
            },
            {
                "id": "ultrasharp",
                "name": "UltraSharp 4x",
                "description": "Acentuación agresiva de nitidez y micro-detalles en bordes de alta frecuencia y texturas.",
                "scales": [2, 3, 4]
            },
            {
                "id": "remacri",
                "name": "Remacri 4x",
                "description": "Restaura texturas y grano con ultra-alta fidelidad en imágenes comprimidas o degradadas.",
                "scales": [2, 3, 4]
            },
            {
                "id": "ultramix_balanced",
                "name": "UltraMix Balanced 4x",
                "description": "Equilibrio suave entre eliminación de ruido y retención de detalles finos sin sobre-enfocar.",
                "scales": [2, 3, 4]
            }
        ]
    }))
}

async fn handle_upscale(
    State(state): State<AppState>,
    headers: HeaderMap,
    mut multipart: Multipart,
) -> Result<Response, (StatusCode, String)> {
    // 1. Verificación de token si está configurado
    if !state.config.api_token.is_empty() {
        let auth_header = headers
            .get("X-Prisma-Token")
            .or_else(|| headers.get("Authorization"))
            .and_then(|v| v.to_str().ok());

        let token_matches = match auth_header {
            Some(val) => {
                val == state.config.api_token || val == format!("Bearer {}", state.config.api_token)
            }
            None => false,
        };

        if !token_matches {
            return Err((
                StatusCode::UNAUTHORIZED,
                "Token de autenticación inválido o ausente".into(),
            ));
        }
    }

    // 2. Extraer archivo y parámetros del multipart
    let mut image_bytes: Option<Vec<u8>> = None;
    let mut scale: u32 = 4;
    let mut model_name: String = "realesrgan-x4plus".to_string();
    let mut engine = None;
    let mut sharpness = 0.5f32;

    while let Some(mut field) = multipart.next_field().await.map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            format!("Error leyendo multipart: {}", e),
        )
    })? {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "image" | "file" => {
                let mut bytes = Vec::with_capacity(2 * 1024 * 1024);
                while let Some(chunk) = field.chunk().await.map_err(|e| {
                    (
                        StatusCode::BAD_REQUEST,
                        format!("Error leyendo bytes de imagen: {}", e),
                    )
                })? {
                    bytes.extend_from_slice(&chunk);
                }
                image_bytes = Some(bytes);
            }
            "scale" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                scale = text
                    .trim()
                    .parse()
                    .map_err(|_| (StatusCode::BAD_REQUEST, "Escala inválida".into()))?;
            }
            "engine" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                engine = Some(
                    text.trim()
                        .parse::<Engine>()
                        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?,
                );
            }
            "sharpness" => {
                let text = field
                    .text()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
                sharpness = text
                    .trim()
                    .parse()
                    .map_err(|_| (StatusCode::BAD_REQUEST, "Nitidez inválida".into()))?;
            }
            "model" => {
                if let Ok(text) = field.text().await {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        model_name = trimmed.to_string();
                    }
                }
            }
            _ => {}
        }
    }

    let image_data = image_bytes.ok_or((
        StatusCode::BAD_REQUEST,
        "No se proporcionó ningún archivo de imagen ('image')".into(),
    ))?;

    if image_data.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            "El archivo de imagen está vacío".into(),
        ));
    }
    let engine = engine.unwrap_or_else(|| model_name.parse().unwrap_or(Engine::Ncnn));
    prisma_upscaler_processing::validate(scale, sharpness)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    if engine == Engine::Ncnn && scale == 1 {
        return Err((
            StatusCode::BAD_REQUEST,
            "NCNN admite escalas 2, 3 y 4".into(),
        ));
    }
    if engine == Engine::DlssNr
        && (!prisma_upscaler_processing::visual_enhancer_available() || scale != 1)
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "DLSS NR requiere Visual Enhancer externo en Windows con RTX y escala 1".into(),
        ));
    }

    // 3. Adquirir permiso del semáforo para proteger la GPU
    let _permit = state.semaphore.clone().acquire_owned().await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error en el semáforo de concurrencia: {}", e),
        )
    })?;

    state.active_jobs.fetch_add(1, Ordering::SeqCst);

    // Creamos un guard RAII o decremento al finalizar
    let active_counter = Arc::clone(&state.active_jobs);
    struct JobGuard(Arc<AtomicUsize>);
    impl Drop for JobGuard {
        fn drop(&mut self) {
            self.0.fetch_sub(1, Ordering::SeqCst);
        }
    }
    let _guard = JobGuard(active_counter);

    // 4. Preparar archivos temporales
    let temp_dir = tempfile::Builder::new()
        .prefix("prisma_upscale_")
        .tempdir()
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Error creando carpeta temporal: {}", e),
            )
        })?;

    let in_path = temp_dir.path().join("input.png");
    let out_path = temp_dir.path().join("output.png");

    tokio::fs::write(&in_path, &image_data).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Error guardando imagen temporal: {}", e),
        )
    })?;

    if engine != Engine::Ncnn {
        let gpu = state.config.spatial_gpu;
        let (output_bytes, adapter) = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
            // Keep the permit, job counter and temp files alive even if HTTP disconnects.
            let (_permit, _guard, _temp) = (_permit, _guard, temp_dir);
            let adapter = prisma_upscaler_processing::process(
                &in_path, &out_path, engine, scale, sharpness, gpu,
            )?;
            Ok((std::fs::read(&out_path)?, adapter))
        })
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e.to_string()))?;
        return Ok(Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", "image/png")
            .header("X-Upscale-Engine", engine.id())
            .header(
                "X-Upscale-Device",
                adapter
                    .chars()
                    .filter(|c| c.is_ascii() && !c.is_control())
                    .collect::<String>(),
            )
            .header("X-Upscale-Scale", scale.to_string())
            .body(axum::body::Body::from(output_bytes))
            .unwrap());
    }

    // 5. Inferencia con GPU
    let upscale_result = state
        .upscaler
        .upscale(&in_path, &out_path, scale, &model_name)
        .await;

    match upscale_result {
        Ok(_) => {
            let output_bytes = tokio::fs::read(&out_path).await.map_err(|e| {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    format!("Error leyendo resultado: {}", e),
                )
            })?;

            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "image/png")
                .header("X-Upscale-Model", model_name)
                .header("X-Upscale-Engine", "ncnn")
                .header("X-Upscale-Scale", scale.to_string())
                .body(axum::body::Body::from(output_bytes))
                .unwrap())
        }
        Err(e) => {
            tracing::error!("Error durante el escalado: {:?}", e);
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Fallo de procesamiento: {}", e),
            ))
        }
    }
}
