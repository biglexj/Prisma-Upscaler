use anyhow::{bail, Context, Result};
use clap::Parser;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::multipart::{Form, Part};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Parser, Debug)]
#[command(
    name = "prisma-upscaler-cli",
    author = "biglexj",
    version = "0.2.0",
    about = "🚀 Cliente CLI de Prisma para escalado remoto e inferencia por lotes con IA en GPU Nvidia"
)]
struct Args {
    /// Ruta de la imagen o carpeta para aumento por lotes (Batch Upscale)
    #[arg(value_name = "ENTRADA")]
    input: Option<PathBuf>,

    /// Archivo o carpeta de destino de salida
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Factor de escala deseado (2, 3 o 4)
    #[arg(short, long, default_value_t = 4)]
    scale: u32,

    /// Modelo de IA (realesrgan-x4plus, digital-art, remacri, ultrasharp, ultramix_balanced)
    #[arg(short, long, default_value = "realesrgan-x4plus")]
    model: String,

    /// URL del servidor prisma-upscaler (local o remoto)
    #[arg(
        short = 'u',
        long,
        env = "PRISMA_UPSCALER_URL",
        default_value = "http://localhost:8085"
    )]
    server: String,

    /// Token de autenticación si el servidor lo requiere
    #[arg(short, long, env = "PRISMA_UPSCALER_TOKEN")]
    token: Option<String>,

    /// Comprueba el estado del servidor remoto y modelos disponibles
    #[arg(long)]
    info: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()?;

    let server_url = args.server.trim_end_matches('/');

    // 1. Modo informativo / health check
    if args.info {
        println!("{}", "🔍 Consultando estado del servidor remoto...".cyan().bold());
        return check_server_info(&client, server_url).await;
    }

    // 2. Validar argumento de entrada
    let input_path = match &args.input {
        Some(path) => path,
        None => {
            println!("{}", "Error: Debes especificar una imagen o carpeta de entrada, o usar --info".red().bold());
            println!("Ejemplo individual: {} foto.png -s 4 -m digital-art", "upscale".yellow());
            println!("Ejemplo por lotes : {} .\\MisFotos\\ -s 4 -m digital-art", "upscale".yellow());
            std::process::exit(1);
        }
    };

    if !input_path.exists() {
        bail!("La ruta de entrada no existe: {}", input_path.display());
    }

    // 3. Diferenciar entre modo directorio (Lotes) o archivo individual
    if input_path.is_dir() {
        process_batch(&client, server_url, input_path, &args).await
    } else {
        process_single_image(&client, server_url, input_path, args.output.as_deref(), &args).await
    }
}

async fn process_single_image(
    client: &reqwest::Client,
    server_url: &str,
    input_path: &Path,
    output_override: Option<&Path>,
    args: &Args,
) -> Result<()> {
    let output_path = match output_override {
        Some(out) => {
            if out.is_dir() {
                let stem = input_path.file_stem().and_then(|s| s.to_str()).unwrap_or("output");
                let ext = input_path.extension().and_then(|e| e.to_str()).unwrap_or("png");
                out.join(format!("{}_upscaled_{}x.{}", stem, args.scale, ext))
            } else {
                out.to_path_buf()
            }
        }
        None => generate_default_output_name(input_path, args.scale),
    };

    println!("{}", "==================================================".dimmed());
    println!("  {} {}", "✨ PRISMA UPSCALER CLI".bold().cyan(), "v0.2.0".dimmed());
    println!("{}", "==================================================".dimmed());
    println!("  {} : {}", "Entrada".bold(), input_path.display().to_string().yellow());
    println!("  {}  : {}", "Salida".bold(), output_path.display().to_string().green());
    println!("  {}  : {}x", "Escala".bold(), args.scale.to_string().magenta());
    println!("  {}  : {}", "Modelo".bold(), args.model.cyan());
    println!("  {} : {}", "Servidor".bold(), server_url.blue());
    println!("{}", "--------------------------------------------------".dimmed());

    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ")
            .template("{spinner:.green} {msg}")?,
    );
    spinner.enable_steady_tick(Duration::from_millis(80));
    spinner.set_message("Cargando imagen e iniciando inferencia en GPU Nvidia...");

    let start_time = Instant::now();
    upload_and_upscale_image(client, server_url, input_path, &output_path, args.scale, &args.model, args.token.as_deref()).await?;
    let elapsed = start_time.elapsed();

    spinner.finish_and_clear();

    println!("{}", "🎉 ¡Escalado completado con éxito al 10,000 millones por ciento!".green().bold());
    println!("  ⏱️  Tiempo total : {:.2} segundos", elapsed.as_secs_f64());
    println!("  📁 Guardado en   : {}", output_path.display().to_string().bold());
    println!("{}", "==================================================".dimmed());

    Ok(())
}

async fn process_batch(
    client: &reqwest::Client,
    server_url: &str,
    input_dir: &Path,
    args: &Args,
) -> Result<()> {
    // Buscar archivos de imagen compatibles
    let valid_extensions = ["png", "jpg", "jpeg", "webp"];
    let mut image_files: Vec<PathBuf> = Vec::new();

    for entry in std::fs::read_dir(input_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if valid_extensions.contains(&ext.to_lowercase().as_str()) {
                    // Evitar reprocesar archivos ya escalados
                    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                    if !file_name.contains("_upscaled_") {
                        image_files.push(path);
                    }
                }
            }
        }
    }

    if image_files.is_empty() {
        bail!("No se encontraron imágenes (.png, .jpg, .webp) en el directorio: {}", input_dir.display());
    }

    // Carpeta de salida para el lote
    let output_dir = match &args.output {
        Some(out) => out.clone(),
        None => input_dir.join(format!("upscaled_{}x", args.scale)),
    };

    if !output_dir.exists() {
        std::fs::create_dir_all(&output_dir)?;
    }

    println!("{}", "==================================================".dimmed());
    println!("  {} {}", "📦 PRISMA UPSCALER - AUMENTO POR LOTES".bold().cyan(), "v0.2.0".dimmed());
    println!("{}", "==================================================".dimmed());
    println!("  {} : {}", "Carpeta Origen".bold(), input_dir.display().to_string().yellow());
    println!("  {} : {}", "Carpeta Salida".bold(), output_dir.display().to_string().green());
    println!("  {} : {} imágenes", "Total Lote".bold(), image_files.len().to_string().cyan().bold());
    println!("  {} : {}x | {}", "Configuración".bold(), args.scale, args.model);
    println!("  {} : {}", "Servidor".bold(), server_url.blue());
    println!("{}", "--------------------------------------------------".dimmed());

    let batch_start = Instant::now();
    let total = image_files.len();

    for (index, file_path) in image_files.iter().enumerate() {
        let current_num = index + 1;
        let file_name = file_path.file_name().and_then(|n| n.to_str()).unwrap_or("image");
        let dest_file = output_dir.join(file_name);

        print!("[{}/{}] Escalando: {} ... ", current_num, total, file_name.yellow());

        let start_item = Instant::now();
        match upload_and_upscale_image(client, server_url, file_path, &dest_file, args.scale, &args.model, args.token.as_deref()).await {
            Ok(_) => {
                let duration = start_item.elapsed().as_secs_f64();
                println!("{} ({:.1}s)", "✓ LISTO".green().bold(), duration);
            }
            Err(e) => {
                println!("{} ({})", "✗ ERROR".red().bold(), e);
            }
        }
    }

    let total_elapsed = batch_start.elapsed();
    println!("{}", "==================================================".dimmed());
    println!("🎉 ¡Proceso por lotes finalizado al 10,000 millones por ciento!");
    println!("  ⏱️  Tiempo total : {:.2} segundos", total_elapsed.as_secs_f64());
    println!("  📁 Resultados en : {}", output_dir.display().to_string().bold());
    println!("{}", "==================================================".dimmed());

    Ok(())
}

async fn upload_and_upscale_image(
    client: &reqwest::Client,
    server_url: &str,
    input_path: &Path,
    output_path: &Path,
    scale: u32,
    model: &str,
    token: Option<&str>,
) -> Result<()> {
    let file_bytes = tokio::fs::read(input_path)
        .await
        .with_context(|| format!("No se pudo leer {}", input_path.display()))?;

    let file_name = input_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("image.png")
        .to_string();

    let part = Part::bytes(file_bytes)
        .file_name(file_name)
        .mime_str("image/png")?;

    let form = Form::new()
        .part("image", part)
        .text("scale", scale.to_string())
        .text("model", model.to_string());

    let upscale_endpoint = format!("{}/api/v1/upscale", server_url);
    let mut req = client.post(&upscale_endpoint).multipart(form);

    if let Some(t) = token {
        req = req.header("X-Prisma-Token", t);
    }

    let response = req.send().await.with_context(|| {
        format!(
            "No se pudo conectar con el servidor en {}. ¿Está activa la laptop?",
            server_url
        )
    })?;

    let status = response.status();
    if !status.is_success() {
        let err_body = response.text().await.unwrap_or_else(|_| "Sin respuesta".into());
        bail!("El servidor retornó un error [{}]: {}", status, err_body);
    }

    let result_bytes = response.bytes().await?;

    if let Some(parent) = output_path.parent() {
        if !parent.exists() {
            tokio::fs::create_dir_all(parent).await?;
        }
    }

    tokio::fs::write(output_path, &result_bytes)
        .await
        .with_context(|| format!("No se pudo guardar la imagen en {}", output_path.display()))?;

    Ok(())
}

fn generate_default_output_name(input: &Path, scale: u32) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");

    parent.join(format!("{}_upscaled_{}x.{}", stem, scale, ext))
}

async fn check_server_info(client: &reqwest::Client, base_url: &str) -> Result<()> {
    let health_url = format!("{}/health", base_url);
    let models_url = format!("{}/api/v1/models", base_url);

    let res = client.get(&health_url).send().await?;
    let health_json: serde_json::Value = res.json().await?;

    println!("\n  {} : {}", "Estado del Servidor".bold(), format!("{:?}", health_json["status"]).green());
    println!("  {}      : {}", "Versión".bold(), health_json["version"]);
    println!("  {}       : GPU {}", "Hardware".bold(), health_json["gpu_id"]);
    println!("  {}   : {}", "Tareas activas".bold(), health_json["active_jobs"]);
    println!("  {}     : {}", "Motor listo".bold(), health_json["engine_ready"]);
    println!("  {}   : {}", "Modelos listos".bold(), health_json["models_ready"]);

    if let Ok(models_res) = client.get(&models_url).send().await {
        if let Ok(models_json) = models_res.json::<serde_json::Value>().await {
            if let Some(arr) = models_json["models"].as_array() {
                println!("\n  {} :", "Modelos Disponibles".bold().cyan());
                for m in arr {
                    let id = m["id"].as_str().unwrap_or("");
                    let name = m["name"].as_str().unwrap_or("");
                    let desc = m["description"].as_str().unwrap_or("");
                    println!("    • {} ({}) - {}", id.yellow(), name.bold(), desc.dimmed());
                }
            }
        }
    }
    println!();
    Ok(())
}
