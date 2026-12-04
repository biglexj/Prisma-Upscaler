//! Consulta y descarga del instalador oficial de Prisma Upscaler GPUI.
use crate::app::PrismaApp;
use gpui_kit::Context;
use reqwest::{Client, StatusCode, Url, header};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    future::{Future, poll_fn},
    path::{Path, PathBuf},
    sync::Arc,
    task::Poll,
    time::{Duration, Instant},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Notify;

const MANIFIESTO: &str = match option_env!("PRISMA_UPDATE_MANIFEST_URL") {
    Some(url) => url,
    None => "https://biglexj.com/desarrollo/prisma-upscaler/updates/windows-x64.json",
};
const FICHA_PUBLICA: &str = "https://biglexj.com/desarrollo/prisma-upscaler";
const ARCHIVO_FINAL: &str = "Prisma-Upscaler-GPUI-Setup.exe";
const ARCHIVO_PARCIAL: &str = "instalador.part";
const ARCHIVO_ETAG: &str = "instalador.etag";
pub const MENSAJE_SIN_ACTUALIZACIONES: &str = "Estás en la última versión";

#[derive(Debug, Deserialize)]
pub struct Publicacion {
    pub producto: String,
    pub destino: String,
    pub version: Version,
    pub notas: Option<String>,
    pub instalador: Instalador,
}

#[derive(Debug, Deserialize)]
pub struct Instalador {
    pub url: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug)]
pub enum Estado {
    Inicial,
    Buscando,
    SinActualizaciones,
    Posterior(Version),
    SinInstalador(Version),
    Disponible,
    Descargando(u64),
    Pausando(u64),
    Pausada(u64),
    Verificando,
    Lista,
    Instalando,
    ErrorConsulta(String),
    ErrorDescarga(String),
    ErrorInstalacion(String),
}

pub struct Actualizacion {
    pub estado: Estado,
    pub publicacion: Option<Arc<Publicacion>>,
    pub panel: bool,
    pausa: Option<Arc<Notify>>,
}

impl Default for Actualizacion {
    fn default() -> Self {
        Self {
            estado: Estado::Inicial,
            publicacion: None,
            panel: false,
            pausa: None,
        }
    }
}

impl PrismaApp {
    pub fn buscar_actualizacion(&mut self, _manual: bool, cx: &mut Context<Self>) {
        if matches!(
            self.actualizacion.estado,
            Estado::Buscando
                | Estado::Descargando(_)
                | Estado::Pausando(_)
                | Estado::Verificando
                | Estado::Instalando
        ) {
            return;
        }
        self.actualizacion.estado = Estado::Buscando;
        let tarea = self.runtime.spawn(consultar());
        cx.spawn(async move |this, cx| {
            let resultado = tarea
                .await
                .unwrap_or_else(|_| Err("Se interrumpió la consulta.".into()));
            let _ = this.update(cx, |this, cx| {
                let actualizacion = &mut this.actualizacion;
                match resultado {
                    Ok((publicacion, estado)) => {
                        actualizacion.publicacion = publicacion.map(Arc::new);
                        actualizacion.estado = estado;
                    }
                    Err(error) => actualizacion.estado = Estado::ErrorConsulta(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn descargar_actualizacion(&mut self, cx: &mut Context<Self>) {
        let bytes = match self.actualizacion.estado {
            Estado::Pausada(bytes) => bytes,
            Estado::Disponible | Estado::ErrorDescarga(_) | Estado::ErrorInstalacion(_) => 0,
            _ => return,
        };
        let Some(publicacion) = self.actualizacion.publicacion.clone() else {
            return;
        };
        let pausa = Arc::new(Notify::new());
        self.actualizacion.pausa = Some(pausa.clone());
        self.actualizacion.estado = Estado::Descargando(bytes);
        self.actualizacion.panel = true;
        let (enviar, mut recibir) = tokio::sync::mpsc::unbounded_channel();
        let tarea = self.runtime.spawn(async move {
            publicacion
                .descargar(pausa, |estado| {
                    let _ = enviar.send(estado);
                })
                .await
        });
        cx.spawn(async move |this, cx| {
            while let Some(estado) = recibir.recv().await {
                let _ = this.update(cx, |this, cx| {
                    if !matches!(this.actualizacion.estado, Estado::Pausando(_)) {
                        this.actualizacion.estado = estado;
                        cx.notify();
                    }
                });
            }
            let estado = tarea
                .await
                .unwrap_or_else(|_| Err("Se interrumpió la descarga.".into()))
                .unwrap_or_else(Estado::ErrorDescarga);
            let _ = this.update(cx, |this, cx| {
                this.actualizacion.estado = estado;
                this.actualizacion.pausa = None;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn pausar_actualizacion(&mut self, cx: &mut Context<Self>) {
        if let (Estado::Descargando(bytes), Some(pausa)) =
            (&self.actualizacion.estado, &self.actualizacion.pausa)
        {
            pausa.notify_one();
            self.actualizacion.estado = Estado::Pausando(*bytes);
            cx.notify();
        }
    }

    pub fn instalar_actualizacion(&mut self, cx: &mut Context<Self>) {
        if self.procesando
            || self.ajustes.ocupado.is_some()
            || !matches!(self.actualizacion.estado, Estado::Lista)
        {
            return;
        }
        let Some(publicacion) = self.actualizacion.publicacion.clone() else {
            return;
        };
        self.actualizacion.estado = Estado::Instalando;
        let tarea = self
            .runtime
            .spawn(async move { publicacion.instalar().await });
        cx.spawn(async move |this, cx| {
            let resultado = tarea
                .await
                .unwrap_or_else(|_| Err("Se interrumpió el inicio del instalador.".into()));
            let _ = this.update(cx, |this, cx| match resultado {
                Ok(()) => cx.quit(),
                Err(error) => {
                    this.actualizacion.estado = Estado::ErrorInstalacion(error);
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }
}

pub fn cliente() -> Result<Client, String> {
    Client::builder()
        .https_only(true)
        .user_agent(concat!("Prisma-Upscaler-GPUI/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .read_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

pub async fn consultar() -> Result<(Option<Publicacion>, Estado), String> {
    let instalada = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;
    let cliente = cliente()?;
    let respuesta = cliente
        .get(MANIFIESTO)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| "No se pudo comprobar si hay actualizaciones.")?;
    if option_env!("PRISMA_UPDATE_MANIFEST_URL").is_none()
        && matches!(respuesta.status(), StatusCode::NOT_FOUND | StatusCode::GONE)
    {
        let publicada = consultar_ficha_publica(&cliente).await?;
        return Ok((
            None,
            comparar_versiones(&instalada, publicada, cfg!(debug_assertions)),
        ));
    }
    if !respuesta.status().is_success() {
        return Err("No se pudo comprobar si hay actualizaciones.".into());
    }
    let mut publicacion: Publicacion = respuesta
        .json()
        .await
        .map_err(|_| "La información de la actualización no es válida.")?;
    publicacion.validar()?;
    publicacion.notas = publicacion
        .notas
        .map(|notas| notas.trim().chars().take(280).collect::<String>())
        .filter(|notas| !notas.is_empty());
    let estado = match comparar_versiones(
        &instalada,
        publicacion.version.clone(),
        cfg!(debug_assertions),
    ) {
        Estado::SinInstalador(_) => publicacion.recuperar().await?,
        estado => estado,
    };
    Ok((Some(publicacion), estado))
}

async fn consultar_ficha_publica(cliente: &Client) -> Result<Version, String> {
    let error = "No se pudo confirmar la versión publicada.";
    let html = cliente
        .get(FICHA_PUBLICA)
        .timeout(Duration::from_secs(15))
        .send()
        .await
        .map_err(|_| error)?
        .error_for_status()
        .map_err(|_| error)?
        .text()
        .await
        .map_err(|_| error)?;
    version_en_ficha(&html).ok_or_else(|| error.into())
}

fn version_en_ficha(html: &str) -> Option<Version> {
    use std::sync::LazyLock;
    static ENLACE: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"(?i)<a\s[^>]*>").unwrap());
    static ATRIBUTO: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(r#"(?i)\s(id|href)\s*=\s*(?:"([^"]*)"|'([^']*)')"#).unwrap()
    });

    for enlace in ENLACE.find_iter(html) {
        let mut primario = false;
        let mut href = None;
        for atributo in ATRIBUTO.captures_iter(enlace.as_str()) {
            let valor = atributo.get(2).or_else(|| atributo.get(3))?.as_str();
            if atributo[1].eq_ignore_ascii_case("id") {
                primario = valor == "btn-primary-download";
            } else {
                href = Some(valor);
            }
        }
        if primario {
            let (tag, archivo) = href?
                .strip_prefix("https://github.com/biglexj/Prisma-Upscaler/releases/download/v")?
                .split_once('/')?;
            let version = Version::parse(tag).ok()?;
            return (!archivo.is_empty() && version.pre.is_empty()).then_some(version);
        }
    }
    None
}

fn comparar_versiones(instalada: &Version, publicada: Version, desarrollo: bool) -> Estado {
    match instalada.cmp_precedence(&publicada) {
        std::cmp::Ordering::Greater if desarrollo => Estado::Posterior(publicada),
        std::cmp::Ordering::Greater | std::cmp::Ordering::Equal => Estado::SinActualizaciones,
        std::cmp::Ordering::Less => Estado::SinInstalador(publicada),
    }
}

impl Publicacion {
    fn validar(&self) -> Result<(), String> {
        let url =
            Url::parse(&self.instalador.url).map_err(|_| "La URL del instalador no es válida.")?;
        if self.producto != "prisma-upscaler"
            || self.destino != "gpui-windows-x64"
            || self.version.major < 2
            || !self.version.pre.is_empty()
            || url.scheme() != "https"
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || self.instalador.bytes == 0
            || self.instalador.sha256.len() != 64
            || !self
                .instalador
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit())
        {
            return Err("El manifiesto no identifica un instalador estable y verificable de Prisma Upscaler GPUI.".into());
        }
        Ok(())
    }

    fn carpeta(&self) -> Result<PathBuf, String> {
        let ajustes = crate::config::ruta()?;
        Ok(ajustes.with_file_name("updates").join(format!(
            "{}-{}",
            self.version,
            self.instalador.sha256.to_ascii_lowercase()
        )))
    }

    async fn recuperar(&self) -> Result<Estado, String> {
        self.recuperar_en(&self.carpeta()?).await
    }

    async fn recuperar_en(&self, carpeta: &Path) -> Result<Estado, String> {
        if self.verificar(&carpeta.join(ARCHIVO_FINAL)).await? {
            return Ok(Estado::Lista);
        }
        let bytes = longitud(&carpeta.join(ARCHIVO_PARCIAL)).await?;
        Ok(if bytes > 0 && bytes <= self.instalador.bytes {
            Estado::Pausada(bytes)
        } else {
            Estado::Disponible
        })
    }

    async fn verificar(&self, ruta: &Path) -> Result<bool, String> {
        if longitud(ruta).await? != self.instalador.bytes {
            return Ok(false);
        }
        let mut archivo = tokio::fs::File::open(ruta).await.map_err(error_cache)?;
        let mut hash = Sha256::new();
        let mut bloque = vec![0; 128 * 1024];
        loop {
            let leidos = archivo.read(&mut bloque).await.map_err(error_cache)?;
            if leidos == 0 {
                break;
            }
            hash.update(&bloque[..leidos]);
        }
        Ok(format!("{:x}", hash.finalize()).eq_ignore_ascii_case(&self.instalador.sha256))
    }

    pub async fn descargar(
        &self,
        pausa: Arc<Notify>,
        mut progreso: impl FnMut(Estado),
    ) -> Result<Estado, String> {
        self.transferir(&cliente()?, &self.carpeta()?, pausa, &mut progreso)
            .await
    }

    async fn transferir(
        &self,
        cliente: &Client,
        carpeta: &Path,
        pausa: Arc<Notify>,
        progreso: &mut impl FnMut(Estado),
    ) -> Result<Estado, String> {
        tokio::fs::create_dir_all(carpeta)
            .await
            .map_err(error_cache)?;
        let _bloqueo = bloqueo(carpeta)?;
        let finalizado = carpeta.join(ARCHIVO_FINAL);
        let parcial = carpeta.join(ARCHIVO_PARCIAL);
        let registro = carpeta.join(ARCHIVO_ETAG);
        if self.verificar(&finalizado).await? {
            return Ok(Estado::Lista);
        }
        let total = self.instalador.bytes;
        let mut bytes = longitud(&parcial).await?;
        if bytes != total {
            let etag = tokio::fs::read_to_string(&registro)
                .await
                .ok()
                .and_then(|valor| header::HeaderValue::from_str(valor.trim()).ok())
                .filter(etag_fuerte);
            if etag.is_none() || bytes > total {
                bytes = 0;
            }
            let mut pedido = cliente.get(&self.instalador.url);
            if let Some(etag) = etag.as_ref().filter(|_| bytes > 0) {
                pedido = pedido
                    .header(header::RANGE, format!("bytes={bytes}-"))
                    .header(header::IF_RANGE, etag);
            }
            let Some(respuesta) = mientras_activa(&pausa, pedido.send()).await else {
                return Ok(estado_pausa(longitud(&parcial).await?));
            };
            let mut respuesta = respuesta.map_err(error_descarga)?;
            match respuesta.status() {
                StatusCode::OK => bytes = 0,
                StatusCode::PARTIAL_CONTENT if bytes > 0 => {
                    let esperado = format!("bytes {bytes}-{}/{total}", total - 1);
                    if respuesta
                        .headers()
                        .get(header::CONTENT_RANGE)
                        .and_then(|h| h.to_str().ok())
                        != Some(&esperado)
                        || respuesta.headers().get(header::ETAG) != etag.as_ref()
                    {
                        return Err("El servidor devolvió un rango que no coincide con la descarga guardada.".into());
                    }
                }
                estado => {
                    return Err(format!(
                        "No se pudo descargar el instalador (HTTP {}).",
                        estado.as_u16()
                    ));
                }
            }
            if respuesta
                .content_length()
                .is_some_and(|longitud| longitud != total - bytes)
            {
                return Err("El tamaño del instalador no coincide con el publicado.".into());
            }
            if bytes == 0 {
                borrar(&registro).await?;
            }
            let mut archivo = tokio::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(bytes > 0)
                .truncate(bytes == 0)
                .open(&parcial)
                .await
                .map_err(error_cache)?;
            if bytes == 0 {
                if let Some(etag) = respuesta
                    .headers()
                    .get(header::ETAG)
                    .filter(|e| etag_fuerte(e))
                {
                    tokio::fs::write(&registro, etag.as_bytes())
                        .await
                        .map_err(error_cache)?;
                }
            }
            progreso(Estado::Descargando(bytes));
            let mut ultima_notificacion = Instant::now();
            loop {
                let Some(chunk) = mientras_activa(&pausa, respuesta.chunk()).await else {
                    archivo.sync_all().await.map_err(error_cache)?;
                    return Ok(estado_pausa(bytes));
                };
                let Some(chunk) = chunk.map_err(error_descarga)? else {
                    break;
                };
                if chunk.len() as u64 > total - bytes {
                    return Err("La descarga supera el tamaño del instalador publicado.".into());
                }
                archivo.write_all(&chunk).await.map_err(error_cache)?;
                bytes += chunk.len() as u64;
                if ultima_notificacion.elapsed() >= Duration::from_millis(100) {
                    progreso(Estado::Descargando(bytes));
                    ultima_notificacion = Instant::now();
                }
            }
            archivo.sync_all().await.map_err(error_cache)?;
            if bytes != total {
                return Err("La descarga se interrumpió. Puedes reintentar para continuar.".into());
            }
        }
        progreso(Estado::Verificando);
        if !self.verificar(&parcial).await? {
            borrar(&parcial).await?;
            borrar(&registro).await?;
            return Err(
                "El instalador no superó la verificación de integridad. Vuelve a descargarlo."
                    .into(),
            );
        }
        borrar(&finalizado).await?;
        tokio::fs::rename(&parcial, &finalizado)
            .await
            .map_err(error_cache)?;
        borrar(&registro).await?;
        Ok(Estado::Lista)
    }

    pub async fn instalar(&self) -> Result<(), String> {
        let carpeta = self.carpeta()?;
        let _bloqueo = bloqueo(&carpeta)?;
        let ruta = carpeta.join(ARCHIVO_FINAL);
        if !self.verificar(&ruta).await? {
            return Err(
                "El instalador falta o no superó la verificación. Descárgalo de nuevo.".into(),
            );
        }
        crate::dialogo::ejecutar_instalador(&ruta)
    }
}

fn bloqueo(carpeta: &Path) -> Result<File, String> {
    let archivo = File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(carpeta.join("descarga.lock"))
        .map_err(error_cache)?;
    archivo
        .try_lock()
        .map_err(|_| "Otra instancia está usando este instalador.")?;
    Ok(archivo)
}

fn etag_fuerte(etag: &header::HeaderValue) -> bool {
    let bytes = etag.as_bytes();
    bytes.len() >= 2 && bytes.first() == Some(&b'"') && bytes.last() == Some(&b'"')
}

fn estado_pausa(bytes: u64) -> Estado {
    if bytes > 0 {
        Estado::Pausada(bytes)
    } else {
        Estado::Disponible
    }
}

async fn mientras_activa<T>(pausa: &Notify, operacion: impl Future<Output = T>) -> Option<T> {
    let mut aviso = std::pin::pin!(pausa.notified());
    let mut operacion = std::pin::pin!(operacion);
    poll_fn(|cx| {
        if aviso.as_mut().poll(cx).is_ready() {
            return Poll::Ready(None);
        }
        operacion.as_mut().poll(cx).map(Some)
    })
    .await
}

async fn longitud(ruta: &Path) -> Result<u64, String> {
    match tokio::fs::metadata(ruta).await {
        Ok(info) => Ok(info.len()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error_cache(error)),
    }
}

async fn borrar(ruta: &Path) -> Result<(), String> {
    match tokio::fs::remove_file(ruta).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error_cache(error)),
    }
}

fn error_cache(error: std::io::Error) -> String {
    format!("No se pudo acceder a la descarga guardada: {error}")
}

fn error_descarga(_: reqwest::Error) -> String {
    "Se interrumpió la conexión con el servidor de descarga. Puedes reintentar para continuar."
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
    };

    fn publicacion(url: String, paquete: &[u8]) -> Publicacion {
        Publicacion {
            producto: "prisma-upscaler".into(),
            destino: "gpui-windows-x64".into(),
            version: Version::new(2, 1, 0),
            notas: None,
            instalador: Instalador {
                url,
                bytes: paquete.len() as u64,
                sha256: format!("{:x}", Sha256::digest(paquete)),
            },
        }
    }

    fn servidor(respuesta: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let socket = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/instalador.exe", socket.local_addr().unwrap());
        let servidor = std::thread::spawn(move || {
            let (mut conexion, _) = socket.accept().unwrap();
            conexion
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut lector = BufReader::new(&mut conexion);
            let mut headers = String::new();
            loop {
                let mut linea = String::new();
                let n = lector.read_line(&mut linea).unwrap();
                if n == 0 || linea == "\r\n" {
                    break;
                }
                headers.push_str(&linea);
            }
            conexion.write_all(respuesta).unwrap();
            headers
        });
        (url, servidor)
    }

    #[test]
    fn acepta_solo_paquetes_del_canal_gpui_verificable() {
        let mut release = publicacion("https://biglexj.com/installer.exe".into(), b"abc");
        assert!(release.validar().is_ok());
        release.destino = "tauri-windows-x64".into();
        assert!(release.validar().is_err());
        release.destino = "gpui-windows-x64".into();
        release.instalador.sha256 = "falta".into();
        assert!(release.validar().is_err());
    }

    #[test]
    fn la_ficha_confirma_la_version_sin_autorizar_la_instalacion() {
        let ficha = r#"<a href="https://github.com/biglexj/Prisma-Upscaler/releases/download/v9.0.0/notas">Notas</a>
          <a class="descarga" href="https://github.com/biglexj/Prisma-Upscaler/releases/download/v1.0.2/Prisma_Upscaler_1.0.2-setup.exe" id="btn-primary-download">Descargar EXE</a>"#;
        let publicada = version_en_ficha(ficha).unwrap();
        assert_eq!(publicada, Version::new(1, 0, 2));
        assert!(matches!(
            comparar_versiones(&Version::new(2, 0, 0), publicada.clone(), true),
            Estado::Posterior(_)
        ));
        assert!(matches!(
            comparar_versiones(&Version::new(2, 0, 0), publicada.clone(), false),
            Estado::SinActualizaciones
        ));
        assert!(matches!(
            comparar_versiones(&publicada, publicada.clone(), false),
            Estado::SinActualizaciones
        ));
        assert!(matches!(
            comparar_versiones(&Version::new(1, 0, 1), publicada, false),
            Estado::SinInstalador(_)
        ));
        let sin_identidad = ficha.replace("btn-primary-download", "otro");
        assert!(version_en_ficha(&sin_identidad).is_none());
        let otro_repositorio = ficha.replace("biglexj/Prisma-Upscaler", "biglexj/Otro");
        assert!(version_en_ficha(&otro_repositorio).is_none());
    }

    #[test]
    fn reanuda_parcial_y_reutiliza_el_instalador_verificado() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let carpeta = tempfile::tempdir().unwrap();
            let ruta = carpeta.path();
            let (url, servidor) = servidor(b"HTTP/1.1 206 Partial Content\r\nETag: \"uno\"\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\nConnection: close\r\n\r\ndef");
            let release = publicacion(url, b"abcdef");
            std::fs::write(ruta.join(ARCHIVO_PARCIAL), b"abc").unwrap();
            std::fs::write(ruta.join(ARCHIVO_ETAG), "\"uno\"").unwrap();
            assert!(matches!(release.recuperar_en(ruta).await.unwrap(), Estado::Pausada(3)));
            let cliente = Client::builder().timeout(Duration::from_secs(5)).build().unwrap();
            let pausa = Arc::new(Notify::new());
            let estado = release.transferir(&cliente, ruta, pausa.clone(), &mut |_| {}).await.unwrap();
            assert!(matches!(estado, Estado::Lista));
            let headers = servidor.join().unwrap().to_ascii_lowercase();
            assert!(headers.contains("range: bytes=3-\r\n"));
            assert!(headers.contains("if-range: \"uno\"\r\n"));
            assert_eq!(std::fs::read(ruta.join(ARCHIVO_FINAL)).unwrap(), b"abcdef");
            assert!(matches!(release.recuperar_en(ruta).await.unwrap(), Estado::Lista));
            assert!(matches!(release.transferir(&cliente, ruta, pausa, &mut |_| {}).await.unwrap(), Estado::Lista));
            std::fs::remove_file(ruta.join(ARCHIVO_FINAL)).unwrap();
            assert!(matches!(release.recuperar_en(ruta).await.unwrap(), Estado::Disponible));
        });
    }

    #[test]
    fn un_archivo_distinto_se_reinicia_y_un_hash_invalido_se_descarta() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let carpeta = tempfile::tempdir().unwrap();
            let ruta = carpeta.path();
            let (url, servidor) = servidor(b"HTTP/1.1 200 OK\r\nETag: \"dos\"\r\nContent-Length: 6\r\nConnection: close\r\n\r\nxyzdef");
            let release = publicacion(url, b"abcdef");
            std::fs::write(ruta.join(ARCHIVO_PARCIAL), b"abc").unwrap();
            std::fs::write(ruta.join(ARCHIVO_ETAG), "\"uno\"").unwrap();
            let cliente = Client::builder().timeout(Duration::from_secs(5)).build().unwrap();
            let mut estados = Vec::new();
            let resultado = release.transferir(&cliente, ruta, Arc::default(), &mut |estado| estados.push(estado)).await;
            servidor.join().unwrap();
            assert!(matches!(estados.first(), Some(Estado::Descargando(0))));
            assert!(resultado.unwrap_err().contains("integridad"));
            assert!(!ruta.join(ARCHIVO_FINAL).exists());
            assert!(!ruta.join(ARCHIVO_PARCIAL).exists());
        });
    }

    #[test]
    fn pausar_mantiene_el_parcial_y_su_etiqueta() {
        let runtime = tokio::runtime::Runtime::new().unwrap();
        runtime.block_on(async {
            let carpeta = tempfile::tempdir().unwrap();
            let ruta = carpeta.path();
            let (url, servidor) = servidor(b"HTTP/1.1 206 Partial Content\r\nETag: \"uno\"\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\nConnection: close\r\n\r\ndef");
            let release = publicacion(url, b"abcdef");
            std::fs::write(ruta.join(ARCHIVO_PARCIAL), b"abc").unwrap();
            std::fs::write(ruta.join(ARCHIVO_ETAG), "\"uno\"").unwrap();
            let cliente = Client::builder().timeout(Duration::from_secs(5)).build().unwrap();
            let pausa = Arc::new(Notify::new());
            let estado = release.transferir(&cliente, ruta, pausa.clone(), &mut |estado| {
                if matches!(estado, Estado::Descargando(3)) {
                    pausa.notify_one();
                }
            }).await.unwrap();
            servidor.join().unwrap();
            assert!(matches!(estado, Estado::Pausada(3)));
            assert_eq!(std::fs::read(ruta.join(ARCHIVO_PARCIAL)).unwrap(), b"abc");
            assert_eq!(std::fs::read_to_string(ruta.join(ARCHIVO_ETAG)).unwrap(), "\"uno\"");
            assert!(!ruta.join(ARCHIVO_FINAL).exists());
        });
    }
}
