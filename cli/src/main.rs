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
    version = "0.1.0",
    about = "🚀 Cliente CLI de Prisma para escalado remoto de imágenes con IA en GPU Nvidia"
)]
struct Args {
    /// Ruta de la imagen de entrada a escalar
    #[arg(value_name = "IMAGEN")]
    input: Option<PathBuf>,

    /// Ruta del archivo de salida (por defecto: <nombre>_upscaled_<scale>x.png)
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Factor de escala deseado (2, 3 o 4)
    #[arg(short, long, default_value_t = 4)]
    scale: u32,

    /// Modelo de IA (realesrgan-x4plus, digital-art, remacri, ultrasharp, ultramix_balanced)
    #[arg(short, long, default_value = "realesrgan-x4plus")]
    model: String,

    /// URL del servidor remoto prisma-upscaler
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
        .timeout(Duration::from_secs(300))
        .build()?;

    let server_url = args.server.trim_end_matches('/');

    // 1. Modo informativo / health check
    if args.info {
        println!("{}", "🔍 Consultando estado del servidor remoto...".cyan().bold());
        return check_server_info(&client, server_url).await;
    }

    // 2. Validar que se haya pasado un archivo de entrada
    let input_path = match args.input {
        Some(path) => path,
        None => {
            println!("{}", "Error: Debes especificar una imagen de entrada o usar --info".red().bold());
            println!("Ejemplo: {} foto.png -s 4 -m digital-art", "prisma-upscaler-cli".yellow());
            std::process::exit(1);
        }
    };

    if !input_path.exists() {
        bail!("El archivo de entrada no existe: {}", input_path.display());
    }

    // 3. Determinar ruta de salida
    let output_path = match args.output {
        Some(out) => out,
        None => generate_default_output_name(&input_path, args.scale),
    };

    println!("{}", "==================================================".dimmed());
    println!("  {} {}", "✨ PRISMA UPSCALER CLI".bold().cyan(), "v0.1.0".dimmed());
    println!("{}", "==================================================".dimmed());
    println!("  {} : {}", "Entrada".bold(), input_path.display().to_string().yellow());
    println!("  {}  : {}", "Salida".bold(), output_path.display().to_string().green());
    println!("  {}  : {}x", "Escala".bold(), args.scale.to_string().magenta());
    println!("  {}  : {}", "Modelo".bold(), args.model.cyan());
    println!("  {} : {}", "Servidor".bold(), server_url.blue());
    println!("{}", "--------------------------------------------------".dimmed());

    // 4. Iniciar spinner de progreso
    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ")
            .template("{spinner:.green} {msg}")?,
    );
    spinner.enable_steady_tick(Duration::from_millis(80));
    spinner.set_message("Cargando archivo y enviando al servidor remoto...");

    let start_time = Instant::now();
    let file_bytes = tokio::fs::read(&input_path)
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
        .text("scale", args.scale.to_string())
        .text("model", args.model.clone());

    let upscale_endpoint = format!("{}/api/v1/upscale", server_url);
    let mut req = client.post(&upscale_endpoint).multipart(form);

    if let Some(token) = &args.token {
        req = req.header("X-Prisma-Token", token);
    }

    spinner.set_message("Procesando inferencia con IA en la GPU remota (esto puede tomar unos segundos)...");

    let response = req.send().await.with_context(|| {
        format!(
            "No se pudo conectar con el servidor en {}. ¿Está encendida la laptop y corriendo el servicio?",
            server_url
        )
    })?;

    let status = response.status();
    if !status.is_success() {
        spinner.finish_and_clear();
        let err_body = response.text().await.unwrap_or_else(|_| "Sin respuesta".into());
        bail!("El servidor retornó un error [{}]: {}", status, err_body);
    }

    spinner.set_message("Recibiendo imagen restaurada y guardando en disco...");
    let result_bytes = response.bytes().await?;

    tokio::fs::write(&output_path, &result_bytes)
        .await
        .with_context(|| format!("No se pudo guardar la imagen en {}", output_path.display()))?;

    let elapsed = start_time.elapsed();
    spinner.finish_and_clear();

    println!("{}", "🎉 ¡Escalado completado con éxito al 10,000 millones por ciento!".green().bold());
    println!("  ⏱️  Tiempo total : {:.2} segundos", elapsed.as_secs_f64());
    println!("  📁 Guardado en   : {}", output_path.display().to_string().bold());
    println!("{}", "==================================================".dimmed());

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
