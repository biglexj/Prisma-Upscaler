mod config;
mod upscaler;

use axum::{
    extract::{DefaultBodyLimit, Multipart, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use config::ServerConfig;
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use upscaler::Upscaler;

#[derive(Clone)]
struct AppState {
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

    let config = ServerConfig::load();
    let addr = format!("{}:{}", config.host, config.port);

    tracing::info!("Iniciando Prisma Upscaler Server v{}", env!("CARGO_PKG_VERSION"));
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

async fn health_check(State(state): State<AppState>) -> impl IntoResponse {
    let binary_exists = std::path::Path::new(&state.config.upscayl_bin).exists();
    let models_exist = std::path::Path::new(&state.config.models_dir).exists();

    Json(json!({
        "status": if binary_exists && models_exist { "ready" } else { "degraded" },
        "service": "prisma-upscaler-server",
        "version": env!("CARGO_PKG_VERSION"),
        "gpu_id": state.config.gpu_id,
        "active_jobs": state.active_jobs.load(Ordering::Relaxed),
        "max_concurrency": state.config.max_concurrency,
        "engine_ready": binary_exists,
        "models_ready": models_exist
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

async fn list_models() -> impl IntoResponse {
    Json(json!({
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
            Some(val) => val == state.config.api_token || val == format!("Bearer {}", state.config.api_token),
            None => false,
        };

        if !token_matches {
            return Err((StatusCode::UNAUTHORIZED, "Token de autenticación inválido o ausente".into()));
        }
    }

    // 2. Extraer archivo y parámetros del multipart
    let mut image_bytes: Option<Vec<u8>> = None;
    let mut scale: u32 = 4;
    let mut model_name: String = "realesrgan-x4plus".to_string();

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Error leyendo multipart: {}", e)))?
    {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "image" | "file" => {
                let mut bytes = Vec::with_capacity(2 * 1024 * 1024);
                while let Some(chunk) = field
                    .chunk()
                    .await
                    .map_err(|e| (StatusCode::BAD_REQUEST, format!("Error leyendo bytes de imagen: {}", e)))?
                {
                    bytes.extend_from_slice(&chunk);
                }
                image_bytes = Some(bytes);
            }
            "scale" => {
                if let Ok(text) = field.text().await {
                    if let Ok(parsed) = text.trim().parse::<u32>() {
                        scale = parsed;
                    }
                }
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

    let image_data = image_bytes.ok_or((StatusCode::BAD_REQUEST, "No se proporcionó ningún archivo de imagen ('image')".into()))?;

    if image_data.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "El archivo de imagen está vacío".into()));
    }

    // 3. Adquirir permiso del semáforo para proteger la GPU
    let _permit = state.semaphore.acquire().await.map_err(|e| {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("Error en el semáforo de concurrencia: {}", e))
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
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Error creando carpeta temporal: {}", e)))?;

    let in_path = temp_dir.path().join("input.png");
    let out_path = temp_dir.path().join("output.png");

    tokio::fs::write(&in_path, &image_data)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Error guardando imagen temporal: {}", e)))?;

    // 5. Inferencia con GPU
    let upscale_result = state.upscaler.upscale(&in_path, &out_path, scale, &model_name).await;

    match upscale_result {
        Ok(_) => {
            let output_bytes = tokio::fs::read(&out_path)
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Error leyendo resultado: {}", e)))?;

            Ok(Response::builder()
                .status(StatusCode::OK)
                .header("Content-Type", "image/png")
                .header("X-Upscale-Model", model_name)
                .header("X-Upscale-Scale", scale.to_string())
                .body(axum::body::Body::from(output_bytes))
                .unwrap())
        }
        Err(e) => {
            tracing::error!("Error durante el escalado: {:?}", e);
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("Fallo de procesamiento: {}", e)))
        }
    }
}
