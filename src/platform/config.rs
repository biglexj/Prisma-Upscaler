//! Preferencias de la GUI nativa. El token se guarda en el almacén de Windows.
use crate::theme;
use gpui_kit::{App, Bounds, Pixels, Size, Window, WindowBounds, point, px, size};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const PLANTILLA_NOMBRE_PREDETERMINADA: &str = "{nombre}-prisma-upscaler-x{escala}";
pub const SERVIDOR_LOCAL: &str = "http://localhost:8085";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    #[default]
    Local,
    Remoto,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ServidorRemoto {
    pub direccion: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    credencial_heredada: bool,
}

impl ServidorRemoto {
    pub fn nuevo(direccion: String) -> Self {
        Self { direccion, credencial_heredada: false }
    }

    fn destino_credencial(&self) -> String {
        use sha2::{Digest, Sha256};
        if self.credencial_heredada {
            "PrismaUpscaler.GPUI/Servidor".into()
        } else {
            format!("PrismaUpscaler.GPUI/Servidor/{:x}", Sha256::digest(self.direccion.as_bytes()))
        }
    }

    pub fn leer_token(&self) -> Result<String, String> {
        credenciales::leer(&self.destino_credencial())
    }

    pub fn guardar_token(&self, token: &str) -> Result<(), String> {
        credenciales::guardar(&self.destino_credencial(), token)
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferencias {
    pub tema: String,
    pub modo_color: theme::ModoColor,
    pub efectos: bool,
    pub plantilla_nombre: String,
    pub rellenar_visor: bool,
    pub modo: Modo,
    pub servidor: String,
    pub servidores: Vec<ServidorRemoto>,
    pub daemon_local: String,
    pub directorio_motor: Option<PathBuf>,
}
impl Default for Preferencias {
    fn default() -> Self {
        Self {
            tema: "aurora".into(),
            modo_color: theme::ModoColor::Automatico,
            efectos: true,
            plantilla_nombre: PLANTILLA_NOMBRE_PREDETERMINADA.into(),
            rellenar_visor: false,
            modo: Modo::Local,
            servidor: SERVIDOR_LOCAL.into(),
            servidores: vec![],
            daemon_local: SERVIDOR_LOCAL.into(),
            directorio_motor: None,
        }
    }
}
impl Preferencias {
    pub fn buscar_servidor(&self, direccion: &str) -> Option<&ServidorRemoto> {
        self.servidores.iter().find(|servidor| servidor.direccion == direccion)
    }

    pub fn tokens(&self) -> theme::Tokens {
        let mut tokens = theme::resolver(&self.tema, self.modo_color).tokens;
        tokens.efectos = self.efectos;
        tokens
    }
    pub fn validar(&mut self) -> Result<(), String> {
        if !theme::familia_valida(&self.tema) {
            return Err("El tema guardado ya no está disponible.".into());
        }
        self.tema = theme::normalizar_familia(&self.tema).into();
        self.servidor = normalizar_servidor(&self.servidor)?;
        self.daemon_local = normalizar_servidor(&self.daemon_local)?;
        for servidor in &mut self.servidores {
            servidor.direccion = normalizar_servidor(&servidor.direccion)?;
        }
        if self.modo == Modo::Remoto && self.buscar_servidor(&self.servidor).is_none() {
            self.servidores.push(ServidorRemoto::nuevo(self.servidor.clone()));
        }
        self.plantilla_nombre = match self.plantilla_nombre.trim() {
            "" => PLANTILLA_NOMBRE_PREDETERMINADA.into(),
            plantilla => plantilla.into(),
        };
        Ok(())
    }
}
pub fn normalizar_servidor(valor: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(valor.trim())
        .map_err(|_| "Introduce una dirección HTTP o HTTPS válida.")?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(
            "La dirección debe usar HTTP o HTTPS, sin credenciales, parámetros ni fragmentos."
                .into(),
        );
    }
    Ok(url.to_string().trim_end_matches('/').to_string())
}
pub fn ruta() -> Result<PathBuf, String> {
    let base = std::env::var_os("LOCALAPPDATA")
        .ok_or("No se encuentra la carpeta de configuración de Windows.")?;
    Ok(PathBuf::from(base)
        .join("PrismaUpscaler")
        .join("settings-gpui.json"))
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EstadoVentana {
    pub x: f32,
    pub y: f32,
    pub ancho: f32,
    pub alto: f32,
    #[serde(default)]
    pub maximizada: bool,
}

fn ruta_estado_ventana() -> Result<PathBuf, String> {
    Ok(ruta()?
        .parent()
        .ok_or("La ruta de configuración no tiene carpeta.")?
        .join("window-state-gpui.json"))
}

const PROPORCION_VENTANA: f32 = 3.0 / 2.0;

pub fn minimo_ventana() -> Size<Pixels> {
    size(px(480.0), px(520.0))
}

fn tamano_inicial(alto_pantalla: Pixels, area: Size<Pixels>, minimo: Size<Pixels>) -> Size<Pixels> {
    let alto_preferido = alto_pantalla * (2.0 / 3.0);
    let alto_minimo = minimo.height.max(minimo.width / PROPORCION_VENTANA);
    let alto_maximo = area.height.min(area.width / PROPORCION_VENTANA);
    let alto = alto_preferido.max(alto_minimo).min(alto_maximo);
    size(
        (alto * PROPORCION_VENTANA).max(minimo.width),
        alto.max(minimo.height),
    )
    .min(&area)
}

pub fn resolver_bounds_ventana(cx: &App) -> (WindowBounds, bool) {
    let defecto = cx.primary_display().map_or_else(
        || Bounds::centered(None, size(px(1080.0), px(720.0)), cx),
        |monitor| {
            let area = monitor.visible_bounds();
            let tamano = tamano_inicial(monitor.bounds().size.height, area.size, minimo_ventana());
            Bounds::centered_at(area.center(), tamano)
        },
    );
    let guardado = ruta_estado_ventana()
        .ok()
        .and_then(|ruta| fs::read(ruta).ok())
        .and_then(|bytes| serde_json::from_slice::<EstadoVentana>(&bytes).ok());
    let Some(guardado) = guardado else {
        return (WindowBounds::Windowed(defecto), true);
    };
    let w = guardado.ancho.max(480.0);
    let h = guardado.alto.max(520.0);
    let restaurado = cx
        .displays()
        .into_iter()
        .find_map(|d| {
            let db = d.bounds();
            let dx = f32::from(db.origin.x);
            let dy = f32::from(db.origin.y);
            let dw = f32::from(db.size.width);
            let dh = f32::from(db.size.height);
            let ix0 = guardado.x.max(dx);
            let iy0 = guardado.y.max(dy);
            let ix1 = (guardado.x + w).min(dx + dw);
            let iy1 = (guardado.y + h).min(dy + dh);
            if guardado.y >= dy && (ix1 - ix0) >= 120.0 && (iy1 - iy0) >= 80.0 {
                Some(Bounds {
                    origin: point(px(guardado.x), px(guardado.y)),
                    size: size(px(w.min(dw).max(480.0)), px(h.min(dh).max(520.0))),
                })
            } else {
                None
            }
        });

    if guardado.maximizada {
        (WindowBounds::Maximized(restaurado.unwrap_or(defecto)), false)
    } else {
        match restaurado {
            Some(bounds) => (WindowBounds::Windowed(bounds), false),
            None => (WindowBounds::Windowed(defecto), true),
        }
    }
}

#[cfg(windows)]
pub fn ajustar_marco_inicial(window: &Window, cx: &App) -> windows::core::Result<()> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::{HWND, RECT},
        Graphics::{
            Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
        },
        UI::WindowsAndMessaging::{
            GetClientRect, GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
        },
    };

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return Ok(());
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return Ok(());
    };
    let hwnd = HWND(handle.hwnd.get() as *mut std::ffi::c_void);
    let mut monitor = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut exterior = RECT::default();
    let mut marco = RECT::default();
    let mut cliente = RECT::default();
    let escala = window.scale_factor();
    unsafe {
        let pantalla = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(pantalla, &mut monitor).ok()?;
        GetWindowRect(hwnd, &mut exterior)?;
        GetClientRect(hwnd, &mut cliente)?;
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&mut marco as *mut RECT).cast(),
            std::mem::size_of::<RECT>() as u32,
        )?;
    }

    // GPUI dimensiona el cliente. El margen visible incluye la barra de título.
    let area = monitor.rcWork;
    let ancho_area = area.right - area.left;
    let alto_area = area.bottom - area.top;
    let ancho_marco = marco.right - marco.left;
    let alto_marco = marco.bottom - marco.top;
    let minimo = minimo_ventana();
    let tamano = tamano_inicial(
        px((monitor.rcMonitor.bottom - monitor.rcMonitor.top) as f32),
        size(px(ancho_area as f32), px(alto_area as f32)),
        size(
            minimo.width * escala + px((ancho_marco - cliente.right) as f32),
            minimo.height * escala + px((alto_marco - cliente.bottom) as f32),
        ),
    );
    let ancho = f32::from(tamano.width).round() as i32;
    let alto = f32::from(tamano.height).round() as i32;
    // SetWindowPos entrega mensajes de movimiento y tamaño de forma síncrona.
    cx.foreground_executor()
        .spawn(async move {
            let resultado = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    area.left + (ancho_area - ancho) / 2 + exterior.left - marco.left,
                    area.top + (alto_area - alto) / 2 + exterior.top - marco.top,
                    ancho + (exterior.right - exterior.left) - ancho_marco,
                    alto + (exterior.bottom - exterior.top) - alto_marco,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                )
            };
            if let Err(error) = resultado {
                eprintln!("No se pudo ajustar el marco inicial: {error}");
            }
        })
        .detach();
    Ok(())
}

pub fn guardar_estado_ventana(window: &Window) {
    let Ok(ruta_estado) = ruta_estado_ventana() else {
        return;
    };
    let maximizada = window.is_maximized();
    let previo = fs::read(&ruta_estado)
        .ok()
        .and_then(|b| serde_json::from_slice::<EstadoVentana>(&b).ok());
    let estado = match (maximizada, previo) {
        (true, Some(mut previo)) => {
            previo.maximizada = true;
            previo
        }
        _ => {
            let b = if maximizada {
                window.window_bounds().get_bounds()
            } else {
                window.bounds()
            };
            EstadoVentana {
                x: f32::from(b.origin.x),
                y: f32::from(b.origin.y),
                ancho: f32::from(b.size.width),
                alto: f32::from(b.size.height),
                maximizada,
            }
        }
    };
    if let Some(carpeta) = ruta_estado.parent() {
        let _ = fs::create_dir_all(carpeta);
    }
    if let Ok(json) = serde_json::to_vec_pretty(&estado) {
        let _ = fs::write(&ruta_estado, json);
    }
}
pub fn cargar() -> Result<Preferencias, String> {
    cargar_desde(&ruta()?)
}
fn cargar_desde(ruta: &Path) -> Result<Preferencias, String> {
    let bytes = match fs::read(ruta) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Preferencias::default()),
        Err(e) => return Err(format!("No se pudieron leer los ajustes: {e}")),
    };
    let mut preferencias: Preferencias = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Los ajustes guardados no son válidos: {e}"))?;
    if preferencias.servidores.is_empty() {
        let direccion = normalizar_servidor(&preferencias.servidor)?;
        if preferencias.modo == Modo::Local && direccion != SERVIDOR_LOCAL {
            preferencias.daemon_local = direccion.clone();
        }
        if preferencias.modo == Modo::Remoto || direccion != SERVIDOR_LOCAL {
            preferencias.servidores.push(ServidorRemoto {
                direccion,
                credencial_heredada: true,
            });
        }
    }
    preferencias.validar()?;
    Ok(preferencias)
}
pub fn guardar(preferencias: &Preferencias) -> Result<(), String> {
    guardar_en(preferencias, &ruta()?)
}
fn guardar_en(preferencias: &Preferencias, ruta: &Path) -> Result<(), String> {
    use std::io::Write;
    let mut copia = preferencias.clone();
    copia.validar()?;
    let carpeta = ruta
        .parent()
        .ok_or("La ruta de configuración no tiene carpeta.")?;
    fs::create_dir_all(carpeta)
        .map_err(|e| format!("No se pudo crear la carpeta de ajustes: {e}"))?;
    let mut temporal = tempfile::NamedTempFile::new_in(carpeta).map_err(|e| e.to_string())?;
    temporal
        .write_all(&serde_json::to_vec_pretty(&copia).map_err(|e| e.to_string())?)
        .map_err(|e| format!("No se pudieron escribir los ajustes: {e}"))?;
    temporal.as_file().sync_all().map_err(|e| e.to_string())?;
    temporal
        .persist(ruta)
        .map_err(|e| format!("No se pudieron guardar los ajustes: {e}"))?;
    Ok(())
}

#[cfg(target_os = "windows")]
mod credenciales {
    use windows::{
        Win32::{Foundation::ERROR_NOT_FOUND, Security::Credentials::*},
        core::{HRESULT, PCWSTR, PWSTR},
    };
    pub fn leer(destino: &str) -> Result<String, String> {
        let destino: Vec<u16> = destino.encode_utf16().chain([0]).collect();
        let mut puntero = std::ptr::null_mut();
        match unsafe { CredReadW(PCWSTR(destino.as_ptr()), CRED_TYPE_GENERIC, None, &mut puntero) } {
            Ok(()) => {
                let resultado = unsafe {
                    let credencial = &*puntero;
                    if credencial.CredentialBlobSize == 0 {
                        Ok(String::new())
                    } else {
                        String::from_utf8(
                            std::slice::from_raw_parts(
                                credencial.CredentialBlob,
                                credencial.CredentialBlobSize as usize,
                            )
                            .to_vec(),
                        )
                        .map_err(|_| "El token guardado no es válido.".to_string())
                    }
                };
                unsafe { CredFree(puntero.cast()) };
                resultado
            }
            Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => Ok(String::new()),
            Err(_) => {
                Err("No se pudo leer el token del almacén de credenciales de Windows.".into())
            }
        }
    }
    pub fn guardar(destino: &str, token: &str) -> Result<(), String> {
        let mut destino: Vec<u16> = destino.encode_utf16().chain([0]).collect();
        if token.is_empty() {
            return match unsafe { CredDeleteW(PCWSTR(destino.as_ptr()), CRED_TYPE_GENERIC, None) } {
                Ok(()) => Ok(()),
                Err(e) if e.code() == HRESULT::from_win32(ERROR_NOT_FOUND.0) => Ok(()),
                Err(_) => Err("No se pudo borrar el token guardado en Windows.".into()),
            };
        }
        let mut bytes = token.as_bytes().to_vec();
        if bytes.len() > CRED_MAX_CREDENTIAL_BLOB_SIZE as usize {
            return Err("El token es demasiado largo.".into());
        }
        let credencial = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(destino.as_mut_ptr()),
            CredentialBlobSize: bytes.len() as u32,
            CredentialBlob: bytes.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        unsafe { CredWriteW(&credencial, 0) }
            .map_err(|_| "No se pudo guardar el token en Windows.".into())
    }
}
#[cfg(not(target_os = "windows"))]
mod credenciales {
    pub fn leer(_: &str) -> Result<String, String> { Ok(String::new()) }
    pub fn guardar(_: &str, _: &str) -> Result<(), String> {
        Err("El almacén de credenciales solo está disponible en Windows.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapta_el_tamano_inicial_al_monitor_y_al_minimo() {
        let minimo = minimo_ventana();
        let casos = [
            (2160.0, 3756.0, 2160.0, 2160.0, 1440.0),
            (1440.0, 2560.0, 1400.0, 1440.0, 960.0),
            (1080.0, 1920.0, 1040.0, 1080.0, 720.0),
            (720.0, 1280.0, 680.0, 780.0, 520.0),
            (1200.0, 600.0, 1160.0, 600.0, 520.0),
            (480.0, 600.0, 440.0, 600.0, 440.0),
        ];
        for (alto_pantalla, ancho_util, alto_util, ancho, alto) in casos {
            assert_eq!(
                tamano_inicial(px(alto_pantalla), size(px(ancho_util), px(alto_util)), minimo),
                size(px(ancho), px(alto)),
            );
        }
    }
    #[test]
    fn normaliza_y_rechaza_direcciones_ambiguas() {
        assert_eq!(
            normalizar_servidor(" https://localhost:8085/ ").unwrap(),
            "https://localhost:8085"
        );
        for valor in [
            "file:///tmp/server",
            "localhost:8085",
            "https://u:p@server",
            "https://server/?token=secreto",
        ] {
            assert!(normalizar_servidor(valor).is_err());
        }
    }
    #[test]
    fn persiste_preferencias_y_reporta_archivos_invalidos() {
        let temp = tempfile::tempdir().unwrap();
        let ruta = temp.path().join("settings.json");
        fs::write(&ruta, br#"{"efectos":false}"#).unwrap();
        assert_eq!(
            cargar_desde(&ruta).unwrap().plantilla_nombre,
            PLANTILLA_NOMBRE_PREDETERMINADA,
        );
        let mut preferencias = Preferencias::default();
        preferencias.efectos = false;
        preferencias.modo = Modo::Remoto;
        preferencias.servidor = "https://localhost:9000".into();
        preferencias.plantilla_nombre = " {nombre}-mejorada-x{escala} ".into();
        guardar_en(&preferencias, &ruta).unwrap();
        let cargadas = cargar_desde(&ruta).unwrap();
        assert!(!cargadas.efectos);
        assert_eq!(cargadas.plantilla_nombre, "{nombre}-mejorada-x{escala}");
        preferencias.efectos = true;
        guardar_en(&preferencias, &ruta).unwrap();
        assert!(cargar_desde(&ruta).unwrap().efectos);
        assert!(!fs::read_to_string(&ruta).unwrap().contains("token"));
        fs::write(&ruta, b"invalid").unwrap();
        assert!(cargar_desde(&ruta).is_err());
    }

    #[test]
    fn migra_el_servidor_anterior_y_separa_las_credenciales() {
        let temp = tempfile::tempdir().unwrap();
        let ruta = temp.path().join("settings.json");
        fs::write(&ruta, br#"{"modo":"remoto","servidor":"http://servidor-anterior:8085/"}"#).unwrap();
        let mut preferencias = cargar_desde(&ruta).unwrap();
        let anterior = preferencias.servidor.clone();
        assert_eq!(anterior, "http://servidor-anterior:8085");
        assert_eq!(
            preferencias.buscar_servidor(&anterior).unwrap().destino_credencial(),
            "PrismaUpscaler.GPUI/Servidor",
        );

        preferencias.servidor = "http://segundo:8085".into();
        guardar_en(&preferencias, &ruta).unwrap();
        let guardadas = cargar_desde(&ruta).unwrap();
        assert_eq!(guardadas.servidores.len(), 2);
        assert_ne!(
            guardadas.buscar_servidor(&anterior).unwrap().destino_credencial(),
            guardadas.buscar_servidor(&guardadas.servidor).unwrap().destino_credencial(),
        );
    }
}
