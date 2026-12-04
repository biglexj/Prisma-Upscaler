//! Operaciones reales para los ajustes de la GUI nativa.
use crate::{config::Preferencias, engine::Resultado, models::Modelo};
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::{Duration, Instant},
};

const LIMITE_DESCARGA: u64 = 512 * 1024 * 1024;
pub const MOTOR_URL: &str = "https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip";

#[derive(Clone)]
pub struct ArchivoModelo {
    pub id: String,
    pub listo: bool,
    pub protegido: bool,
}

pub fn modelos(dir: &Path) -> Result<Vec<ArchivoModelo>, String> {
    let carpeta = dir.join("models");
    if !carpeta.exists() {
        return Ok(vec![]);
    }
    let mut ids = std::collections::BTreeSet::new();
    for entrada in
        fs::read_dir(&carpeta).map_err(|e| format!("No se pudo leer el catálogo: {e}"))?
    {
        let ruta = entrada.map_err(|e| e.to_string())?.path();
        if ruta.is_file()
            && ruta
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case("param") || s.eq_ignore_ascii_case("bin"))
        {
            if let Some(id) = ruta.file_stem().and_then(|s| s.to_str()) {
                ids.insert(id.to_string());
            }
        }
    }
    Ok(ids
        .into_iter()
        .map(|id| {
            let listo = ["param", "bin"].iter().all(|ext| {
                fs::metadata(carpeta.join(format!("{id}.{ext}")))
                    .is_ok_and(|m| m.is_file() && m.len() > 0)
            });
            let protegido = crate::models::modelo_base(&id).is_some();
            ArchivoModelo {
                id,
                listo,
                protegido,
            }
        })
        .collect())
}
pub fn validar_id(id: &str) -> Result<(), String> {
    if id.trim().is_empty()
        || id != id.trim()
        || id == "."
        || id == ".."
        || id.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
    {
        return Err("El identificador del modelo no es válido.".into());
    }
    Ok(())
}
fn cliente(segundos: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(segundos))
        .user_agent(concat!("Prisma-Upscaler/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "No se pudo crear la conexión HTTP.".into())
}
fn error_http(etapa: &str, error: reqwest::Error) -> String {
    if let Some(estado) = error.status() {
        format!("{etapa}: HTTP {estado}.")
    } else if error.is_timeout() {
        format!("{etapa}: se agotó el tiempo de espera.")
    } else {
        format!("{etapa}: no se pudo conectar o recibir una respuesta válida.")
    }
}
async fn descargar(url: &str, destino: &Path, limite: u64) -> Result<(), String> {
    let mut respuesta = cliente(300)?
        .get(url)
        .send()
        .await
        .map_err(|e| error_http("Descarga", e))?
        .error_for_status()
        .map_err(|e| error_http("Descarga", e))?;
    if respuesta.content_length().is_some_and(|n| n > limite) {
        return Err("La descarga supera el límite permitido.".into());
    }
    let mut archivo = fs::File::create(destino).map_err(|e| e.to_string())?;
    let mut total = 0;
    while let Some(bytes) = respuesta
        .chunk()
        .await
        .map_err(|e| error_http("Descarga interrumpida", e))?
    {
        total += bytes.len() as u64;
        if total > limite {
            return Err("La descarga supera el límite permitido.".into());
        }
        archivo
            .write_all(&bytes)
            .map_err(|e| format!("No se pudo guardar la descarga: {e}"))?;
    }
    if total == 0 {
        return Err("El servidor devolvió un archivo vacío.".into());
    }
    Ok(())
}
/// Verifica la pareja antes de reemplazar archivos e intenta restaurar los
/// anteriores si la escritura de cualquiera de las dos piezas falla.
fn instalar_par(carpeta: &Path, id: &str, param: &Path, bin: &Path) -> Result<(), String> {
    validar_id(id)?;
    let mut cabecera = [0u8; 8];
    let leidos = fs::File::open(param)
        .and_then(|mut f| f.read(&mut cabecera))
        .map_err(|e| e.to_string())?;
    if !String::from_utf8_lossy(&cabecera[..leidos])
        .trim_start_matches('\u{feff}')
        .starts_with("7767517")
        || fs::metadata(bin).map_err(|e| e.to_string())?.len() == 0
    {
        return Err("El modelo no contiene una pareja NCNN .param y .bin válida.".into());
    }
    fs::create_dir_all(carpeta).map_err(|e| e.to_string())?;
    let temporal = tempfile::tempdir_in(carpeta).map_err(|e| e.to_string())?;
    let destinos = [
        carpeta.join(format!("{id}.param")),
        carpeta.join(format!("{id}.bin")),
    ];
    let originales = destinos.each_ref().map(|p| p.exists());
    for (i, destino) in destinos.iter().enumerate() {
        if originales[i] {
            fs::copy(destino, temporal.path().join(format!("backup-{i}")))
                .map_err(|e| e.to_string())?;
        }
    }
    let preparados = [
        temporal.path().join("nuevo.param"),
        temporal.path().join("nuevo.bin"),
    ];
    fs::copy(param, &preparados[0]).map_err(|e| e.to_string())?;
    fs::copy(bin, &preparados[1]).map_err(|e| e.to_string())?;
    for (i, origen) in preparados.iter().enumerate() {
        if let Err(error) = fs::copy(origen, &destinos[i]) {
            for (j, destino) in destinos.iter().enumerate().take(i + 1) {
                if originales[j] {
                    let _ = fs::copy(temporal.path().join(format!("backup-{j}")), destino);
                } else {
                    let _ = fs::remove_file(destino);
                }
            }
            return Err(format!("No se pudo instalar el modelo: {error}"));
        }
    }
    Ok(())
}
pub fn importar(dir: &Path, archivo: &Path) -> Result<String, String> {
    let id = archivo
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("Nombre de modelo no válido.")?;
    validar_id(id)?;
    if crate::models::modelo_base(id).is_some() {
        return Err("Usa otro nombre para conservar los modelos base.".into());
    }
    let extension = archivo.extension().and_then(|s| s.to_str()).unwrap_or("");
    if !["param", "bin"]
        .iter()
        .any(|e| extension.eq_ignore_ascii_case(e))
    {
        return Err("Selecciona un archivo .param o .bin de un modelo NCNN.".into());
    }
    let param = archivo.with_extension("param");
    let bin = archivo.with_extension("bin");
    instalar_par(&dir.join("models"), id, &param, &bin)?;
    Ok(id.into())
}
pub fn eliminar(dir: &Path, id: &str) -> Result<(), String> {
    prisma_upscaler_processing::model_files::remove_model_files(&dir.join("models"), id)
}
fn enlaces(id: &str) -> Result<(&'static str, &'static str), String> {
    Ok(match id {
        "ultrasharp" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultrasharp-4x.bin",
        ),
        "remacri" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/remacri-4x.bin",
        ),
        "ultramix_balanced" => (
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.param",
            "https://raw.githubusercontent.com/upscayl/upscayl/main/resources/models/ultramix-balanced-4x.bin",
        ),
        "siax_anime" => (
            "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.param",
            "https://raw.githubusercontent.com/upscayl/custom-models/main/models/4x_NMKD-Siax_200k.bin",
        ),
        "animesharp" => (
            "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.param",
            "https://huggingface.co/Kim2091/AnimeSharp/resolve/main/NCNN/4x-AnimeSharp-fp16.bin",
        ),
        _ => return Err("Este modelo no tiene una descarga directa configurada.".into()),
    })
}
pub fn descargable(id: &str) -> bool {
    enlaces(id).is_ok()
}
pub async fn descargar_modelo(dir: &Path, id: &str) -> Result<String, String> {
    let (param_url, bin_url) = enlaces(id)?;
    let temporal = tempfile::tempdir().map_err(|e| e.to_string())?;
    let param = temporal.path().join("modelo.param");
    let bin = temporal.path().join("modelo.bin");
    descargar(param_url, &param, 8 * 1024 * 1024).await?;
    descargar(bin_url, &bin, LIMITE_DESCARGA).await?;
    instalar_par(&dir.join("models"), id, &param, &bin)?;
    Ok(format!("Modelo «{id}» instalado."))
}
pub async fn instalar_motor(dir: &Path) -> Result<String, String> {
    let temporal = tempfile::tempdir().map_err(|e| e.to_string())?;
    let paquete = temporal.path().join("motor.zip");
    descargar(MOTOR_URL, &paquete, 150 * 1024 * 1024).await?;
    let extraido = temporal.path().join("motor");
    let destino = dir.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let mut zip = zip::ZipArchive::new(fs::File::open(&paquete).map_err(|e| e.to_string())?)
            .map_err(|e| format!("El paquete del motor no es válido: {e}"))?;
        let mut total = 0u64;
        for i in 0..zip.len() {
            let mut entrada = zip.by_index(i).map_err(|e| e.to_string())?;
            total += entrada.size();
            if total > LIMITE_DESCARGA {
                return Err("El paquete descomprimido es demasiado grande.".into());
            }
            let nombre = entrada
                .enclosed_name()
                .ok_or("El paquete contiene una ruta no válida.")?;
            if entrada.is_symlink() {
                return Err("El paquete contiene un enlace no válido.".into());
            }
            let ruta = extraido.join(nombre);
            if entrada.is_dir() {
                fs::create_dir_all(&ruta).map_err(|e| e.to_string())?;
            } else {
                fs::create_dir_all(ruta.parent().unwrap()).map_err(|e| e.to_string())?;
                let mut archivo = fs::File::create(&ruta).map_err(|e| e.to_string())?;
                std::io::copy(&mut entrada, &mut archivo).map_err(|e| e.to_string())?;
            }
        }
        let binario = extraido.join("realesrgan-ncnn-vulkan.exe");
        if !binario.is_file() {
            return Err("El paquete no contiene el ejecutable de NCNN Vulkan.".into());
        }
        for id in ["realesrgan-x4plus", "realesrgan-x4plus-anime"] {
            instalar_par(
                &destino.join("models"),
                id,
                &extraido.join(format!("models/{id}.param")),
                &extraido.join(format!("models/{id}.bin")),
            )?;
        }
        fs::copy(binario, destino.join("realesrgan-ncnn-vulkan.exe"))
            .map_err(|e| format!("No se pudo instalar el ejecutable: {e}"))?;
        // Mantiene las bibliotecas auxiliares que entregue el paquete oficial.
        for entrada in fs::read_dir(&extraido).map_err(|e| e.to_string())? {
            let ruta = entrada.map_err(|e| e.to_string())?.path();
            if ruta
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
            {
                fs::copy(&ruta, destino.join(ruta.file_name().unwrap()))
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok::<_, String>(())
    })
    .await
    .map_err(|e| format!("La instalación se interrumpió: {e}"))??;
    Ok("Motor NCNN Vulkan y sus dos modelos oficiales instalados. Los demás modelos se descargan desde el catálogo.".into())
}

#[derive(Clone, Debug, Deserialize)]
pub struct Salud {
    pub status: String,
    pub service: String,
    pub version: String,
    pub engine_ready: bool,
    pub models_ready: bool,
    /// Identificador de la GPU del servidor remoto, cuando lo publica.
    #[serde(default)]
    pub gpu_id: Option<i32>,
    pub hostname: Option<String>,
    pub os: Option<String>,
}

impl Salud {
    pub fn identidad(&self, direccion: &str) -> Option<String> {
        let etiqueta = |value: &Option<String>| {
            value.as_deref()
                .map(|texto| texto.trim().chars().filter(|c| !c.is_control()).take(64).collect::<String>())
                .filter(|texto| !texto.is_empty())
        };
        match (etiqueta(&self.hostname), etiqueta(&self.os)) {
            (Some(nombre), Some(os)) => Some(format!("{nombre} · {os}")),
            (Some(nombre), None) => Some(nombre),
            (None, Some(os)) => Some(format!("{direccion} · {os}")),
            (None, None) => None,
        }
    }
}
pub async fn comprobar_servidor(url: &str) -> Result<Salud, String> {
    let base = crate::config::normalizar_servidor(url)?;
    let salud: Salud = cliente(15)?
        .get(format!("{base}/health"))
        .send()
        .await
        .map_err(|e| error_http("Conexión", e))?
        .error_for_status()
        .map_err(|e| error_http("Conexión", e))?
        .json()
        .await
        .map_err(|_| "El servidor no devolvió un estado válido de Prisma Upscaler.".to_string())?;
    if salud.service != "prisma-upscaler-server"
        || !["ready", "degraded"].contains(&salud.status.as_str())
    {
        return Err(
            "La dirección no corresponde a un servidor compatible de Prisma Upscaler.".into(),
        );
    }
    Ok(salud)
}
pub async fn escalar_remoto(
    entrada: &Path,
    salida: &Path,
    modelo: &Modelo,
    escala: u32,
    opciones: &Preferencias,
    token: &str,
) -> Result<Resultado, String> {
    let inicio = Instant::now();
    let base = crate::config::normalizar_servidor(&opciones.servidor)?;
    let datos = tokio::fs::read(entrada)
        .await
        .map_err(|e| format!("No se pudo leer la imagen: {e}"))?;
    if datos.len() > 100 * 1024 * 1024 {
        return Err("La imagen supera el límite de 100 MB del servidor.".into());
    }
    let nombre = entrada
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("imagen.png")
        .to_string();
    let mime = match entrada
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        _ => "image/png",
    };
    let parte = reqwest::multipart::Part::bytes(datos)
        .file_name(nombre)
        .mime_str(mime)
        .map_err(|e| e.to_string())?;
    let form = reqwest::multipart::Form::new()
        .part("image", parte)
        .text("scale", escala.to_string())
        .text("model", modelo.id.to_string());
    // No reenviar un token personalizado a otra dirección mediante una redirección.
    let cliente = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(600))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| "No se pudo crear la conexión remota.".to_string())?;
    let mut peticion = cliente
        .post(format!("{base}/api/v1/upscale"))
        .multipart(form);
    if !token.is_empty() {
        peticion = peticion.header("X-Prisma-Token", token);
    }
    let mut respuesta = peticion
        .send()
        .await
        .map_err(|e| error_http("Escalado remoto", e))?
        .error_for_status()
        .map_err(|e| error_http("Escalado remoto", e))?;
    if !respuesta.status().is_success() {
        return Err(format!("El servidor devolvió HTTP {}.", respuesta.status()));
    }
    let mut bytes = Vec::new();
    while let Some(parte) = respuesta
        .chunk()
        .await
        .map_err(|e| error_http("Resultado remoto", e))?
    {
        if bytes.len() as u64 + parte.len() as u64 > LIMITE_DESCARGA {
            return Err("El resultado supera el tamaño permitido.".into());
        }
        bytes.extend_from_slice(&parte);
    }
    let entrada = entrada.to_path_buf();
    let destino = salida.to_path_buf();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let imagen = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
            .map_err(|_| "El servidor no devolvió una imagen PNG válida.".to_string())?;
        let (ancho, alto) = image::image_dimensions(&entrada)
            .map_err(|e| format!("No se pudo comprobar la imagen original: {e}"))?;
        if imagen.width() != ancho * escala || imagen.height() != alto * escala {
            return Err("El resultado del servidor no corresponde a la escala solicitada.".into());
        }
        let carpeta = destino.parent().unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(carpeta)
            .map_err(|e| format!("No se pudo crear la carpeta de salida: {e}"))?;
        let mut temporal = tempfile::NamedTempFile::new_in(carpeta)
            .map_err(|e| format!("No se pudo preparar el archivo de salida: {e}"))?;
        temporal
            .write_all(&bytes)
            .map_err(|e| format!("No se pudo escribir el resultado: {e}"))?;
        temporal
            .persist(&destino)
            .map_err(|e| format!("No se pudo guardar el resultado: {e}"))?;
        Ok(())
    })
    .await
    .map_err(|e| format!("La validación remota se interrumpió: {e}"))??;
    Ok(Resultado {
        ruta_salida: salida.to_path_buf(),
        escala,
        duracion_seg: inicio.elapsed().as_secs_f64(),
        gpu: "Servidor remoto".into(),
    })
}

pub fn abrir_carpeta(ruta: &Path) -> Result<(), String> {
    fs::create_dir_all(ruta).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer.exe")
        .arg(ruta)
        .spawn()
        .map_err(|e| format!("No se pudo abrir la carpeta: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn servidor_falso(
        estado: &str,
        tipo: &str,
        cuerpo: Vec<u8>,
    ) -> (String, std::thread::JoinHandle<String>) {
        let servidor = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", servidor.local_addr().unwrap());
        let estado = estado.to_string();
        let tipo = tipo.to_string();
        let hilo = std::thread::spawn(move || {
            let (mut socket, _) = servidor.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut datos = Vec::new();
            let mut bloque = [0u8; 4096];
            loop {
                let n = socket.read(&mut bloque).unwrap();
                if n == 0 {
                    break;
                }
                datos.extend_from_slice(&bloque[..n]);
                if let Some(fin) = datos.windows(4).position(|b| b == b"\r\n\r\n") {
                    let cabeceras = String::from_utf8_lossy(&datos[..fin]).to_ascii_lowercase();
                    let longitud = cabeceras
                        .lines()
                        .find_map(|l| {
                            l.strip_prefix("content-length:")
                                .and_then(|n| n.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if datos.len() >= fin + 4 + longitud {
                        break;
                    }
                }
            }
            write!(socket, "HTTP/1.1 {estado}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", cuerpo.len()).unwrap();
            socket.write_all(&cuerpo).unwrap();
            String::from_utf8_lossy(&datos).into_owned()
        });
        (url, hilo)
    }
    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap()
    }
    #[test]
    fn conexion_no_confunde_http_exitoso_con_servicio_compatible() {
        let rt = runtime();
        let salud = br#"{"status":"ready","service":"prisma-upscaler-server","version":"1.0.2","engine_ready":true,"models_ready":true}"#;
        let (url, hilo) = servidor_falso("200 OK", "application/json", salud.to_vec());
        let salud = rt.block_on(comprobar_servidor(&url)).unwrap();
        assert_eq!(salud.status, "ready");
        assert_eq!(salud.identidad(&url), None);
        assert!(hilo.join().unwrap().starts_with("GET /health "));
        let (url, hilo) = servidor_falso("200 OK", "application/json", br#"{"status":"ready","service":"prisma-upscaler-server","version":"2.0.0","engine_ready":true,"models_ready":true,"hostname":"biglexj","os":"CachyOS"}"#.to_vec());
        let salud = rt.block_on(comprobar_servidor(&url)).unwrap();
        assert_eq!(salud.identidad(&url).as_deref(), Some("biglexj · CachyOS"));
        hilo.join().unwrap();
        let (url, hilo) = servidor_falso("200 OK", "application/json", br#"{"status":"ready","service":"otro","version":"1","engine_ready":true,"models_ready":true}"#.to_vec());
        assert!(rt.block_on(comprobar_servidor(&url)).is_err());
        hilo.join().unwrap();
        let (url, hilo) =
            servidor_falso("503 Service Unavailable", "text/plain", b"offline".to_vec());
        assert!(
            rt.block_on(comprobar_servidor(&url))
                .unwrap_err()
                .contains("503")
        );
        hilo.join().unwrap();
    }
    #[test]
    fn remoto_envia_token_y_solo_guarda_resultados_validos() {
        let temp = tempfile::tempdir().unwrap();
        let entrada = temp.path().join("entrada.png");
        image::DynamicImage::new_rgb8(2, 2).save(&entrada).unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(4, 4)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let (url, hilo) = servidor_falso("200 OK", "image/png", png.into_inner());
        let mut opciones = Preferencias::default();
        opciones.modo = crate::config::Modo::Remoto;
        opciones.servidor = url;
        opciones.plantilla_nombre = "{nombre}-mejorada-x{escala}".into();
        let modelo = crate::models::modelo_por_defecto();
        let resultado = runtime()
            .block_on(crate::engine::escalar(
                &entrada,
                None,
                &modelo,
                2,
                &opciones,
                "token-de-prueba",
            ))
            .unwrap();
        assert!(resultado.ruta_salida.ends_with("entrada-mejorada-x2.png"));
        assert_eq!(
            image::image_dimensions(&resultado.ruta_salida).unwrap(),
            (4, 4)
        );
        let peticion = hilo.join().unwrap();
        assert!(peticion.starts_with("POST /api/v1/upscale "));
        assert!(
            peticion
                .to_ascii_lowercase()
                .contains("x-prisma-token: token-de-prueba")
        );
        assert!(peticion.contains("name=\"model\""));
        assert!(peticion.contains(modelo.id.as_ref()));
        let anterior = fs::read(&resultado.ruta_salida).unwrap();
        let (url, hilo) = servidor_falso("200 OK", "text/html", b"<html>error</html>".to_vec());
        opciones.servidor = url;
        assert!(
            runtime()
                .block_on(crate::engine::escalar(&entrada, None, &modelo, 2, &opciones, ""))
                .is_err()
        );
        hilo.join().unwrap();
        assert_eq!(fs::read(&resultado.ruta_salida).unwrap(), anterior);
    }
    #[test]
    fn importar_exige_pareja_y_no_reemplaza_modelos_base() {
        let temp = tempfile::tempdir().unwrap();
        let origen = temp.path().join("origen");
        fs::create_dir_all(&origen).unwrap();
        let motor = temp.path().join("motor");
        fs::write(origen.join("custom.param"), b"7767517\n1 1").unwrap();
        assert!(importar(&motor, &origen.join("custom.param")).is_err());
        fs::write(origen.join("custom.bin"), b"weights").unwrap();
        importar(&motor, &origen.join("custom.bin")).unwrap();
        assert!(modelos(&motor).unwrap()[0].listo);
        fs::write(origen.join("custom.param"), b"<html>error").unwrap();
        assert!(importar(&motor, &origen.join("custom.param")).is_err());
        assert_eq!(
            fs::read(motor.join("models/custom.param")).unwrap(),
            b"7767517\n1 1"
        );
        fs::write(origen.join("realesrgan-x4plus.param"), b"7767517").unwrap();
        assert!(importar(&motor, &origen.join("realesrgan-x4plus.param")).is_err());
        for id in ["../escape", "x/y", "x\\y", "C:escape"] {
            assert!(validar_id(id).is_err());
        }
    }
    #[test]
    fn inventario_distingue_parejas_incompletas() {
        let temp = tempfile::tempdir().unwrap();
        let carpeta = temp.path().join("models");
        fs::create_dir_all(&carpeta).unwrap();
        fs::write(carpeta.join("incompleto.bin"), b"weights").unwrap();
        assert!(!modelos(temp.path()).unwrap()[0].listo);
    }
}
