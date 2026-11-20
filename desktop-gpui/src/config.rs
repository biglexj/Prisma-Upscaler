//! Preferencias de la GUI nativa. El token se guarda en el almacén de Windows.
use crate::theme;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const PLANTILLA_NOMBRE_PREDETERMINADA: &str = "{nombre}-prisma-upscaler-x{escala}";

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    #[default]
    Local,
    Remoto,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferencias {
    pub tema: String,
    pub modo_color: theme::ModoColor,
    pub efectos: bool,
    pub plantilla_nombre: String,
    pub modo: Modo,
    pub servidor: String,
    pub directorio_motor: Option<PathBuf>,
}
impl Default for Preferencias {
    fn default() -> Self {
        Self {
            tema: "aurora".into(),
            modo_color: theme::ModoColor::Automatico,
            efectos: true,
            plantilla_nombre: PLANTILLA_NOMBRE_PREDETERMINADA.into(),
            modo: Modo::Local,
            servidor: "http://localhost:8085".into(),
            directorio_motor: None,
        }
    }
}
impl Preferencias {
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
        core::{HRESULT, PWSTR, w},
    };
    const DESTINO: windows::core::PCWSTR = w!("PrismaUpscaler.GPUI/Servidor");
    pub fn leer() -> Result<String, String> {
        let mut puntero = std::ptr::null_mut();
        match unsafe { CredReadW(DESTINO, CRED_TYPE_GENERIC, None, &mut puntero) } {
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
    pub fn guardar(token: &str) -> Result<(), String> {
        if token.is_empty() {
            return match unsafe { CredDeleteW(DESTINO, CRED_TYPE_GENERIC, None) } {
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
            TargetName: PWSTR(DESTINO.0.cast_mut()),
            CredentialBlobSize: bytes.len() as u32,
            CredentialBlob: bytes.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        unsafe { CredWriteW(&credencial, 0) }
            .map_err(|_| "No se pudo guardar el token en Windows.".into())
    }
}
#[cfg(target_os = "windows")]
pub use credenciales::{guardar as guardar_token, leer as leer_token};

#[cfg(test)]
mod tests {
    use super::*;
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
}
