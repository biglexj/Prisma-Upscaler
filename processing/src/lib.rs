pub mod image_io;
pub mod model_files;
pub mod ncnn;
pub mod spatial;
pub const THIRD_PARTY_NOTICES: &str = include_str!("../../THIRD_PARTY_NOTICES.md");

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Engine {
    #[default]
    Ncnn,
    Nis,
    Fsr1,
    DlssNr,
    RtxVideo,
}
impl Engine {
    pub fn id(self) -> &'static str {
        match self {
            Self::Ncnn => "ncnn",
            Self::Nis => "nis",
            Self::Fsr1 => "fsr1",
            Self::DlssNr => "dlss-nr",
            Self::RtxVideo => "rtx-video",
        }
    }
}
impl std::str::FromStr for Engine {
    type Err = anyhow::Error;
    fn from_str(value: &str) -> Result<Self> {
        match value {
            "ncnn" => Ok(Self::Ncnn),
            "nis" => Ok(Self::Nis),
            "fsr1" => Ok(Self::Fsr1),
            "dlss-nr" => Ok(Self::DlssNr),
            "rtx-video" => Ok(Self::RtxVideo),
            _ => bail!("Motor desconocido: {value}. Opciones: ncnn, nis, fsr1, dlss-nr, rtx-video"),
        }
    }
}

pub fn validate(scale: u32, sharpness: f32) -> Result<()> {
    if !(1..=4).contains(&scale) {
        bail!("La escala debe estar entre 1 y 4");
    }
    if !sharpness.is_finite() || !(0.0..=1.0).contains(&sharpness) {
        bail!("La nitidez debe estar entre 0 y 1");
    }
    Ok(())
}

/// Independent of NCNN model downloads. No automatic substitution of engines.
pub fn process(
    input: &Path,
    output: &Path,
    engine: Engine,
    scale: u32,
    sharpness: f32,
    gpu: Option<usize>,
) -> Result<String> {
    validate(scale, sharpness)?;
    if output.exists() {
        bail!("La salida ya existe: {}", output.display());
    }
    let image = image_io::decode(input)?.to_rgba8();
    let (width, height) = image.dimensions();
    let target = (
        width.checked_mul(scale).context("Ancho fuera de rango")?,
        height.checked_mul(scale).context("Alto fuera de rango")?,
    );
    if target.0 > 16384
        || target.1 > 16384
        || u64::from(target.0) * u64::from(target.1) > 32 * 1024 * 1024
    {
        bail!("Salida demasiado grande: máximo 32 millones de píxeles y 16384 por dimensión");
    }
    if matches!(engine, Engine::DlssNr | Engine::RtxVideo) {
        return external_enhance(input, output, engine, scale);
    }
    if engine == Engine::Ncnn {
        bail!("NCNN se ejecuta mediante su motor externo existente");
    }
    let context = spatial::Gpu::new(gpu)?;
    let mut image = image;
    if engine == Engine::Nis {
        // Official NIS accepts at most 2x per pass. Avoid sharpening twice.
        if scale > 2 {
            image = context.run(&image, (width * 2, height * 2), "nis", 0.0)?;
        }
        image = context.run(&image, target, "nis", sharpness)?;
    } else {
        if scale > 1 {
            image = context.run(&image, target, "fsr1", 0.0)?;
        }
        image = context.run(&image, target, "rcas", sharpness)?;
    }
    // Always explicit PNG: callers must use a matching extension.
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let staged = tempfile::NamedTempFile::new_in(parent)?;
    image.save_with_format(staged.path(), image::ImageFormat::Png)?;
    staged.persist_noclobber(output)?;
    Ok(context.name)
}

pub fn visual_enhancer_available() -> bool {
    cfg!(windows)
        && std::env::var_os("PRISMA_VISUAL_ENHANCER_CLI").is_some_and(|p| Path::new(&p).is_file())
        && spatial::has_nvidia_gpu()
}

fn external_enhance(input: &Path, output: &Path, engine: Engine, scale: u32) -> Result<String> {
    if !visual_enhancer_available() {
        bail!("Visual Enhancer requiere Windows, una RTX compatible y PRISMA_VISUAL_ENHANCER_CLI apuntando a VE_CLI.exe. No está disponible en AMD o Linux.");
    }
    if engine == Engine::DlssNr && scale != 1 {
        bail!("DLSS NR procesa a escala 1. Para ampliar el resultado, ejecuta después NIS o FSR1.");
    }
    let program =
        std::env::var_os("PRISMA_VISUAL_ENHANCER_CLI").context("Falta Visual Enhancer")?;
    let program = std::fs::canonicalize(program)?;
    let input = std::fs::canonicalize(input)?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temporary = tempfile::Builder::new()
        .prefix("prisma-nr-")
        .tempdir_in(parent)?;
    let result = temporary.path().join("result.png");
    let mut command = std::process::Command::new(&program);
    command.current_dir(program.parent().context("Ruta inválida")?);
    if engine == Engine::DlssNr {
        command.arg("render").arg(input);
    } else {
        command
            .arg("upscale")
            .arg(input)
            .arg("--engine")
            .arg("rtx")
            .arg("--scale")
            .arg(scale.to_string());
    }
    command
        .arg("--output")
        .arg(&result)
        .arg("--format")
        .arg("png")
        .arg("--json");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let stdout_path = temporary.path().join("stdout.json");
    let stderr_path = temporary.path().join("stderr.txt");
    command
        .stdout(std::fs::File::create(&stdout_path)?)
        .stderr(std::fs::File::create(&stderr_path)?);
    let mut child = command
        .spawn()
        .context("No se pudo iniciar Visual Enhancer")?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("Visual Enhancer excedió el tiempo máximo de 600 segundos");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    if !status.success() {
        bail!(
            "Visual Enhancer falló: {}",
            std::fs::read_to_string(stderr_path)
                .unwrap_or_default()
                .chars()
                .take(4096)
                .collect::<String>()
        );
    }
    if !result.is_file() {
        bail!("Visual Enhancer no produjo la imagen esperada");
    }
    image::open(&result).context("Salida inválida de Visual Enhancer")?;
    let staged = tempfile::NamedTempFile::new_in(parent)?;
    std::fs::copy(result, staged.path())?;
    staged.persist_noclobber(output)?;
    Ok(format!(
        "Visual Enhancer externo ({}); compatibilidad RTX determinada por su runtime",
        engine.id()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_invalid_parameters() {
        for scale in [0, 5, u32::MAX] {
            assert!(validate(scale, 0.5).is_err());
        }
        for sharpness in [-0.1, 1.1, f32::NAN, f32::INFINITY] {
            assert!(validate(2, sharpness).is_err());
        }
        assert!("fsr4".parse::<Engine>().is_err());
    }
    #[test]
    #[ignore = "Requires a real Vulkan or DX12 GPU"]
    fn gpu_black_and_white_small_images() {
        let temp = tempfile::tempdir().unwrap();
        for (case, width, height, pixel) in [
            ("black", 1, 1, [0u8, 0, 0, 0]),
            ("white", 1, 17, [255u8, 255, 255, 255]),
        ] {
            let input = temp.path().join(format!("{case}.png"));
            image::RgbaImage::from_pixel(width, height, image::Rgba(pixel))
                .save(&input)
                .unwrap();
            for engine in [Engine::Nis, Engine::Fsr1] {
                for scale in [1, 4] {
                    let output = temp
                        .path()
                        .join(format!("{case}-{}-{scale}.png", engine.id()));
                    process(&input, &output, engine, scale, 1.0, None).unwrap();
                    let result = image::open(output).unwrap().to_rgba8();
                    assert_eq!(result.dimensions(), (width * scale, height * scale));
                    for p in result.pixels() {
                        for (actual, expected) in p.0.into_iter().zip(pixel) {
                            assert!(
                                actual.abs_diff(expected) <= 2,
                                "{case} {engine:?} {scale}x: {p:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    #[ignore = "Requires a real Vulkan or DX12 GPU"]
    fn gpu_constant_and_alpha_all_scales() {
        let temp = tempfile::tempdir().unwrap();
        let input = temp.path().join("source.png");
        image::RgbaImage::from_pixel(17, 13, image::Rgba([80, 120, 160, 97]))
            .save(&input)
            .unwrap();
        for engine in [Engine::Nis, Engine::Fsr1] {
            for scale in 1..=4 {
                let output = temp.path().join(format!("{}-{scale}.png", engine.id()));
                let adapter = process(&input, &output, engine, scale, 0.5, None).unwrap();
                println!("{} {scale}x: {adapter}", engine.id());
                let result = image::open(&output).unwrap().to_rgba8();
                assert_eq!(result.dimensions(), (17 * scale, 13 * scale));
                for p in result.pixels() {
                    for (actual, expected) in p.0.into_iter().zip([80u8, 120, 160, 97]) {
                        assert!(actual.abs_diff(expected) <= 2, "{engine:?} {scale}x: {p:?}");
                    }
                }
                assert!(process(&input, &output, engine, scale, 0.5, None).is_err());
            }
        }
    }
}
