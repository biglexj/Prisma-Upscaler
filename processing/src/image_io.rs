//! Detect the payload, never trust the filename extension. Originals stay untouched.
use anyhow::{bail, Context, Result};
use image::{DynamicImage, ImageFormat};
use std::{
    io::Cursor,
    path::Path,
    time::{Duration, Instant},
};

fn is_heif(bytes: &[u8]) -> bool {
    if bytes.len() < 16 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let size = u32::from_be_bytes(bytes[..4].try_into().unwrap()) as usize;
    let end = size.min(bytes.len()).min(4096);
    (8..end.saturating_sub(3)).step_by(4).any(|offset| {
        offset != 12
            && matches!(
                &bytes[offset..offset + 4],
                b"heic" | b"heix" | b"hevc" | b"hevx" | b"mif1" | b"msf1" | b"avif" | b"avis"
            )
    })
}

fn read_bounded(path: &Path) -> Result<Vec<u8>> {
    let metadata = std::fs::metadata(path)?;
    if metadata.len() > 100 * 1024 * 1024 {
        bail!("La imagen supera el límite de 100 MiB");
    }
    std::fs::read(path).context("No se pudo leer la imagen")
}

fn decode_bytes(bytes: &[u8]) -> Result<DynamicImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16384);
    limits.max_image_height = Some(16384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .context("Imagen no válida o demasiado grande")
}

fn convert_heif(bytes: &[u8]) -> Result<Vec<u8>> {
    let work = tempfile::tempdir()?;
    let source = work.path().join("source.heic");
    let result = work.path().join("decoded.png");
    std::fs::write(&source, bytes)?;
    let program = std::env::var_os("PRISMA_MAGICK_BIN").unwrap_or_else(|| "magick".into());
    let mut command = std::process::Command::new(program);
    command
        .args([
            "-limit", "memory", "256MiB", "-limit", "map", "256MiB", "-limit", "disk", "512MiB",
        ])
        .arg(format!("{}[0]", source.display()))
        .args(["-auto-orient", "-depth", "8"])
        .arg(format!("PNG32:{}", result.display()));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let stderr = work.path().join("stderr.txt");
    command
        .stdout(std::process::Stdio::null())
        .stderr(std::fs::File::create(&stderr)?);
    let mut child = command.spawn().context("El contenido es HEIC/HEIF/AVIF, aunque su extensión pueda ser .png. Se necesita ImageMagick con soporte HEIC; instala magick o configura PRISMA_MAGICK_BIN")?;
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("La decodificación HEIC excedió 60 segundos");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    if !status.success() {
        bail!(
            "No se pudo decodificar HEIC/HEIF/AVIF con ImageMagick: {}",
            std::fs::read_to_string(stderr)
                .unwrap_or_default()
                .chars()
                .take(2048)
                .collect::<String>()
        );
    }
    read_bounded(&result)
}

pub fn decode(path: &Path) -> Result<DynamicImage> {
    let bytes = read_bounded(path)?;
    let bytes = if is_heif(&bytes) {
        convert_heif(&bytes)?
    } else {
        bytes
    };
    decode_bytes(&bytes)
}

/// Validated browser-compatible bytes and the MIME type of their actual content.
pub fn preview(path: &Path) -> Result<(Vec<u8>, &'static str)> {
    let bytes = read_bounded(path)?;
    let bytes = if is_heif(&bytes) {
        convert_heif(&bytes)?
    } else {
        bytes
    };
    let format = image::guess_format(&bytes).context("Formato de imagen no reconocido")?;
    match format {
        ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP => {
            image::ImageReader::with_format(Cursor::new(&bytes), format)
                .into_dimensions()
                .context("La cabecera de la imagen no es válida")?;
            let mime = match format {
                ImageFormat::Png => "image/png",
                ImageFormat::Jpeg => "image/jpeg",
                ImageFormat::WebP => "image/webp",
                _ => unreachable!(),
            };
            Ok((bytes, mime))
        }
        _ => {
            let decoded = decode_bytes(&bytes)?;
            let mut png = Cursor::new(Vec::new());
            decoded.write_to(&mut png, ImageFormat::Png)?;
            Ok((png.into_inner(), "image/png"))
        }
    }
}

/// Normalize for NCNN/STB, which does not decode HEIF or WebP reliably.
pub fn normalize_png(input: &Path, output: &Path) -> Result<()> {
    let decoded = decode(input)?;
    decoded.save_with_format(output, ImageFormat::Png)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires ImageMagick HEIC and PRISMA_TEST_HEIC pointing to a real fixture"]
    fn real_heic_preview_and_normalization() {
        let path = std::env::var_os("PRISMA_TEST_HEIC").expect("PRISMA_TEST_HEIC is required");
        let input = Path::new(&path);
        let original = std::fs::read(input).unwrap();
        assert!(is_heif(&original));
        let (png, mime) = preview(input).unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Png);
        let decoded = decode_bytes(&png).unwrap();
        println!(
            "HEIC preview: {}x{}, {} PNG bytes",
            decoded.width(),
            decoded.height(),
            png.len()
        );
        let work = tempfile::tempdir().unwrap();
        let normalized = work.path().join("normalized.png");
        normalize_png(input, &normalized).unwrap();
        let normalized_image = image::open(normalized).unwrap().to_rgba8();
        assert_eq!(
            (normalized_image.width(), normalized_image.height()),
            (decoded.width(), decoded.height())
        );
        assert!(
            normalized_image.as_raw() == decoded.to_rgba8().as_raw(),
            "Normalized PNG pixels differ from preview"
        );
        assert!(
            std::fs::read(input).unwrap() == original,
            "The original file changed"
        );
        if let Some(output) = std::env::var_os("PRISMA_TEST_PREVIEW_OUTPUT") {
            use std::io::Write;
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .unwrap()
                .write_all(&png)
                .unwrap();
        }
    }
    #[test]
    fn preview_detects_content_and_rejects_corruption() {
        let work = tempfile::tempdir().unwrap();
        let path = work.path().join("disguised.png");
        image::RgbImage::from_pixel(2, 3, image::Rgb([80, 120, 160]))
            .save_with_format(&path, ImageFormat::Jpeg)
            .unwrap();
        let (_, mime) = preview(&path).unwrap();
        assert_eq!(mime, "image/jpeg");
        std::fs::write(&path, b"not an image").unwrap();
        assert!(preview(&path).is_err());
        assert!(!is_heif(b"bad"));
    }
    #[test]
    fn detects_heif_brands() {
        assert!(is_heif(b"\0\0\0\x1cftypheic\0\0\0\0mif1heicmiaf"));
        assert!(is_heif(b"\0\0\0\x18ftypmif1\0\0\0\0heicmiaf"));
        assert!(!is_heif(b"\0\0\0\x18ftypisom\0\0\0\0mp42isom"));
    }
}
