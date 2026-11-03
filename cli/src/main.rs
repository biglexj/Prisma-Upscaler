use anyhow::{bail, Context, Result};
use clap::Parser;
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use prisma_upscaler_processing::Engine;
use reqwest::multipart::{Form, Part};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Parser, Debug)]
#[command(
    name = "prisma-upscaler-cli",
    author = "biglexj",
    version,
    about = "Prisma Upscaler: procesamiento local o remoto en NVIDIA, AMD e Intel"
)]
struct Args {
    /// Mostrar licencias de los shaders integrados
    #[arg(long)]
    licenses: bool,
    /// Ejecutar en esta máquina, sin servidor HTTP
    #[arg(long)]
    local: bool,

    /// Motor: ncnn, nis, fsr1, dlss-nr o rtx-video (últimos dos externos Windows)
    #[arg(long, default_value = "ncnn")]
    engine: Engine,

    /// Nitidez de NIS/FSR1 entre 0 y 1
    #[arg(long, default_value_t = 0.5)]
    sharpness: f32,

    /// Listar dispositivos locales Vulkan/DirectX12
    #[arg(long)]
    devices: bool,

    /// Índice local del dispositivo; usar --devices para ver índices
    #[arg(long)]
    gpu: Option<usize>,

    /// Binario NCNN para --local --engine ncnn
    #[arg(long, env = "PRISMA_UPSCALER_BIN")]
    binary: Option<PathBuf>,

    /// Directorio de modelos NCNN para ejecución local
    #[arg(long, env = "PRISMA_MODELS_DIR")]
    models_dir: Option<PathBuf>,
    /// Ruta de la imagen o carpeta para aumento por lotes (Batch Upscale)
    #[arg(value_name = "ENTRADA")]
    input: Option<PathBuf>,

    /// Archivo o carpeta de destino de salida
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Factor de escala (1 a 4; NCNN admite 2 a 4 y DLSS NR solo 1)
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
    if args.licenses {
        println!("{}", prisma_upscaler_processing::THIRD_PARTY_NOTICES);
        return Ok(());
    }
    if args.devices {
        for (index, name) in prisma_upscaler_processing::spatial::adapters()
            .iter()
            .enumerate()
        {
            println!("{index}: {name}");
        }
        return Ok(());
    }
    prisma_upscaler_processing::validate(args.scale, args.sharpness)?;
    if !args.local && args.gpu.is_some() {
        bail!("--gpu selecciona un dispositivo local. En el servidor configura PRISMA_SPATIAL_GPU o PRISMA_GPU_ID.");
    }
    if args.engine == Engine::Ncnn && args.scale == 1 && !args.info {
        bail!("NCNN admite escalas 2, 3 y 4");
    }
    if args.info && args.local {
        println!("Motores integrados: NIS, AMD FSR1 (EASU + RCAS). NCNN requiere binario/modelos.");
        println!(
            "Visual Enhancer externo configurado: {}",
            prisma_upscaler_processing::visual_enhancer_available()
        );
        for (index, name) in prisma_upscaler_processing::spatial::adapters()
            .iter()
            .enumerate()
        {
            println!("{index}: {name}");
        }
        return Ok(());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(600))
        .build()?;

    let server_url = args.server.trim_end_matches('/');

    // 1. Modo informativo / health check
    if args.info {
        println!(
            "{}",
            "🔍 Consultando estado del servidor remoto...".cyan().bold()
        );
        return check_server_info(&client, server_url).await;
    }

    // 2. Validar argumento de entrada
    let input_path = match &args.input {
        Some(path) => path,
        None => {
            println!(
                "{}",
                "Error: Debes especificar una imagen o carpeta de entrada, o usar --info"
                    .red()
                    .bold()
            );
            println!(
                "Ejemplo individual: {} foto.png -s 4 -m digital-art",
                "upscale".yellow()
            );
            println!(
                "Ejemplo por lotes : {} .\\MisFotos\\ -s 4 -m digital-art",
                "upscale".yellow()
            );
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
        process_single_image(
            &client,
            server_url,
            input_path,
            args.output.as_deref(),
            &args,
        )
        .await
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
                let stem = input_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("output");
                out.join(format!("{}_upscaled_{}x.png", stem, args.scale))
            } else {
                out.to_path_buf()
            }
        }
        None => generate_default_output_name(input_path, args.scale),
    };
    validate_destination(input_path, &output_path)?;

    println!(
        "{}",
        "==================================================".dimmed()
    );
    println!(
        "  {} {}",
        "✨ PRISMA UPSCALER CLI".bold().cyan(),
        concat!("v", env!("CARGO_PKG_VERSION")).dimmed()
    );
    println!(
        "{}",
        "==================================================".dimmed()
    );
    println!(
        "  {} : {}",
        "Entrada".bold(),
        input_path.display().to_string().yellow()
    );
    println!(
        "  {}  : {}",
        "Salida".bold(),
        output_path.display().to_string().green()
    );
    println!(
        "  {}  : {}x",
        "Escala".bold(),
        args.scale.to_string().magenta()
    );
    println!("  {}  : {}", "Modelo".bold(), args.model.cyan());
    println!(
        "  Motor: {} | Nitidez: {} | Local: {}",
        args.engine.id(),
        args.sharpness,
        args.local
    );
    println!("  {} : {}", "Servidor".bold(), server_url.blue());
    println!(
        "{}",
        "--------------------------------------------------".dimmed()
    );

    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        ProgressStyle::default_spinner()
            .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏ ")
            .template("{spinner:.green} {msg}")?,
    );
    spinner.enable_steady_tick(Duration::from_millis(80));
    spinner.set_message("Procesando imagen...");

    let start_time = Instant::now();
    upload_and_upscale_image(client, server_url, input_path, &output_path, args).await?;
    let elapsed = start_time.elapsed();

    spinner.finish_and_clear();

    println!("{}", "Escalado completado.".green().bold());
    println!("  ⏱️  Tiempo total : {:.2} segundos", elapsed.as_secs_f64());
    println!(
        "  📁 Guardado en   : {}",
        output_path.display().to_string().bold()
    );
    println!(
        "{}",
        "==================================================".dimmed()
    );

    Ok(())
}

async fn process_batch(
    client: &reqwest::Client,
    server_url: &str,
    input_dir: &Path,
    args: &Args,
) -> Result<()> {
    // Buscar archivos de imagen compatibles
    let valid_extensions = ["png", "jpg", "jpeg", "webp", "heic", "heif", "avif"];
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
        bail!(
            "No se encontraron imágenes (.png, .jpg, .webp) en el directorio: {}",
            input_dir.display()
        );
    }

    // Carpeta de salida para el lote
    let output_dir = match &args.output {
        Some(out) => out.clone(),
        None => input_dir.join(format!("upscaled_{}x", args.scale)),
    };

    if !output_dir.exists() {
        std::fs::create_dir_all(&output_dir)?;
    }

    println!(
        "{}",
        "==================================================".dimmed()
    );
    println!(
        "  {} {}",
        "📦 PRISMA UPSCALER - AUMENTO POR LOTES".bold().cyan(),
        concat!("v", env!("CARGO_PKG_VERSION")).dimmed()
    );
    println!(
        "{}",
        "==================================================".dimmed()
    );
    println!(
        "  {} : {}",
        "Carpeta Origen".bold(),
        input_dir.display().to_string().yellow()
    );
    println!(
        "  {} : {}",
        "Carpeta Salida".bold(),
        output_dir.display().to_string().green()
    );
    println!(
        "  {} : {} imágenes",
        "Total Lote".bold(),
        image_files.len().to_string().cyan().bold()
    );
    println!(
        "  {} : {}x | {}",
        "Configuración".bold(),
        args.scale,
        args.model
    );
    println!("  {} : {}", "Servidor".bold(), server_url.blue());
    println!(
        "{}",
        "--------------------------------------------------".dimmed()
    );

    let batch_start = Instant::now();
    let total = image_files.len();
    let mut failed = 0;

    for (index, file_path) in image_files.iter().enumerate() {
        let current_num = index + 1;
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image");
        let stem = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image");
        let dest_file = output_dir.join(format!("{stem}_upscaled_{}x.png", args.scale));

        print!(
            "[{}/{}] Escalando: {} ... ",
            current_num,
            total,
            file_name.yellow()
        );

        let start_item = Instant::now();
        match upload_and_upscale_image(client, server_url, file_path, &dest_file, args).await {
            Ok(_) => {
                let duration = start_item.elapsed().as_secs_f64();
                println!("{} ({:.1}s)", "✓ LISTO".green().bold(), duration);
            }
            Err(e) => {
                failed += 1;
                println!("{} ({})", "✗ ERROR".red().bold(), e);
            }
        }
    }

    let total_elapsed = batch_start.elapsed();
    println!(
        "{}",
        "==================================================".dimmed()
    );
    println!(
        "Lote finalizado: {} correctas, {} fallidas.",
        total - failed,
        failed
    );
    println!(
        "  ⏱️  Tiempo total : {:.2} segundos",
        total_elapsed.as_secs_f64()
    );
    println!(
        "  📁 Resultados en : {}",
        output_dir.display().to_string().bold()
    );
    println!(
        "{}",
        "==================================================".dimmed()
    );

    if failed > 0 {
        bail!("{failed} imágenes fallaron");
    }
    Ok(())
}

async fn upload_and_upscale_image(
    client: &reqwest::Client,
    server_url: &str,
    input_path: &Path,
    output_path: &Path,
    args: &Args,
) -> Result<()> {
    validate_destination(input_path, output_path)?;
    if let Some(parent) = output_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        tokio::fs::create_dir_all(parent).await?;
    }
    if args.local {
        let parent = output_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let work = tempfile::tempdir_in(parent)?;
        let result = work.path().join("output.png");
        if args.engine == Engine::Ncnn {
            let binary = args
                .binary
                .as_ref()
                .context("NCNN local requiere --binary o PRISMA_UPSCALER_BIN")?;
            let models = args
                .models_dir
                .as_ref()
                .context("NCNN local requiere --models-dir o PRISMA_MODELS_DIR")?;
            let upscaler = prisma_upscaler_processing::ncnn::Upscaler::new(
                std::fs::canonicalize(binary)?,
                std::fs::canonicalize(models)?,
                args.gpu.unwrap_or(0) as i32,
                600,
            );
            upscaler
                .upscale(
                    &std::fs::canonicalize(input_path)?,
                    &result,
                    args.scale,
                    &args.model,
                )
                .await?;
        } else {
            let input = input_path.to_owned();
            let output = result.clone();
            let (engine, scale, sharpness, gpu) =
                (args.engine, args.scale, args.sharpness, args.gpu);
            let adapter = tokio::task::spawn_blocking(move || {
                prisma_upscaler_processing::process(&input, &output, engine, scale, sharpness, gpu)
            })
            .await??;
            println!("Dispositivo: {adapter}");
        }
        write_new(output_path, &tokio::fs::read(result).await?).await?;
        return Ok(());
    }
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
        .text("scale", args.scale.to_string())
        .text("model", args.model.clone())
        .text("engine", args.engine.id())
        .text("sharpness", args.sharpness.to_string());

    let upscale_endpoint = format!("{}/api/v1/upscale", server_url);
    let mut req = client.post(&upscale_endpoint).multipart(form);

    if let Some(t) = args.token.as_deref() {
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
        let err_body = response
            .text()
            .await
            .unwrap_or_else(|_| "Sin respuesta".into());
        bail!("El servidor retornó un error [{}]: {}", status, err_body);
    }

    let result_bytes = response.bytes().await?;

    if let Some(parent) = output_path.parent() {
        if !parent.exists() {
            tokio::fs::create_dir_all(parent).await?;
        }
    }

    write_new(output_path, &result_bytes).await?;

    Ok(())
}

fn generate_default_output_name(input: &Path, scale: u32) -> PathBuf {
    let parent = input.parent().unwrap_or_else(|| Path::new("."));
    let stem = input
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    parent.join(format!("{}_upscaled_{}x.png", stem, scale))
}

fn validate_destination(input: &Path, output: &Path) -> Result<()> {
    if input == output || output.exists() {
        bail!(
            "La salida ya existe o coincide con la entrada: {}",
            output.display()
        );
    }
    if !output
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        bail!("La salida debe tener extensión .png");
    }
    Ok(())
}
async fn write_new(output: &Path, bytes: &[u8]) -> Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .await?;
    file.write_all(bytes).await?;
    file.flush().await?;
    Ok(())
}

async fn check_server_info(client: &reqwest::Client, base_url: &str) -> Result<()> {
    let health_url = format!("{}/health", base_url);
    let models_url = format!("{}/api/v1/models", base_url);

    let res = client.get(&health_url).send().await?;
    let health_json: serde_json::Value = res.json().await?;

    println!(
        "\n  {} : {}",
        "Estado del Servidor".bold(),
        format!("{:?}", health_json["status"]).green()
    );
    println!("  {}      : {}", "Versión".bold(), health_json["version"]);
    println!(
        "  {}       : GPU {}",
        "Hardware".bold(),
        health_json["gpu_id"]
    );
    println!(
        "  {}   : {}",
        "Tareas activas".bold(),
        health_json["active_jobs"]
    );
    println!(
        "  {}     : {}",
        "Motor listo".bold(),
        health_json["engine_ready"]
    );
    println!(
        "  {}   : {}",
        "Modelos listos".bold(),
        health_json["models_ready"]
    );
    println!("  Motores: {}", health_json["engines"]);

    if let Ok(models_res) = client.get(&models_url).send().await {
        if let Ok(models_json) = models_res.json::<serde_json::Value>().await {
            if let Some(arr) = models_json["models"].as_array() {
                println!("\n  {} :", "Modelos Disponibles".bold().cyan());
                for m in arr {
                    let id = m["id"].as_str().unwrap_or("");
                    let name = m["name"].as_str().unwrap_or("");
                    let desc = m["description"].as_str().unwrap_or("");
                    println!(
                        "    • {} ({}) - {}",
                        id.yellow(),
                        name.bold(),
                        desc.dimmed()
                    );
                }
            }
        }
    }
    println!();
    Ok(())
}
