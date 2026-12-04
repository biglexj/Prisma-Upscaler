//! Diálogo nativo de Windows para elegir archivos y carpetas.
//!
//! Se usa la API `GetOpenFileNameW` de `comdlg32` a través del crate
//! `windows`, que ya forma parte del árbol de dependencias de GPUI: no se
//! añade ninguna dependencia nueva al proyecto.

use std::{os::windows::ffi::OsStrExt, path::{Path, PathBuf}};

use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};
use windows::core::{PCWSTR, PWSTR};

pub fn ejecutar_instalador(ruta: &Path) -> Result<(), String> {
    use windows::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let ruta: Vec<u16> = ruta.as_os_str().encode_wide().chain([0]).collect();
    let resultado = unsafe {
        ShellExecuteW(None, windows::core::w!("open"), PCWSTR(ruta.as_ptr()),
            PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
    };
    if resultado.0 as isize <= 32 {
        return Err("Windows no abrió el instalador. Puedes volver a intentarlo.".into());
    }
    Ok(())
}

/// Abre el diálogo "Abrir" y devuelve la ruta elegida.
pub fn elegir_archivo(titulo: &str, filtro: Option<(&str, &[&str])>) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 1024];
    let titulo_wide: Vec<u16> = titulo.encode_utf16().chain(std::iter::once(0)).collect();

    // Filtro con el formato: "Imágenes\0*.png;*.jpg;*.jpeg;*.webp\0Todos los archivos\0*.*\0\0"
    let filtro_wide = filtro.map(|(nombre, extensiones)| {
        let mut texto = String::new();
        texto.push_str(nombre);
        texto.push('\0');
        for extension in extensiones {
            texto.push_str(&format!("*.{extension}"));
            texto.push(';');
        }
        texto.pop();
        texto.push('\0');
        texto.push_str("Todos los archivos\0*.*\0\0");
        texto
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect::<Vec<u16>>()
    });

    let mut opciones = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: PCWSTR(titulo_wide.as_ptr()),
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };

    if let Some(filtro) = filtro_wide.as_ref() {
        opciones.lpstrFilter = PCWSTR(filtro.as_ptr());
        opciones.nFilterIndex = 1;
    }

    // `GetOpenFileNameW` es modal: bloquea este hilo hasta que el usuario
    // confirme o cancele.
    let aceptado = unsafe { GetOpenFileNameW(&mut opciones) }.as_bool();
    if !aceptado {
        return None;
    }

    let ruta = buffer
        .iter()
        .take_while(|c| **c != 0)
        .copied()
        .collect::<Vec<u16>>();
    if ruta.is_empty() {
        return None;
    }

    Some(PathBuf::from(String::from_utf16_lossy(&ruta)))
}

/// Abre el diálogo "Seleccionar carpeta".
pub fn elegir_carpeta(titulo: &str) -> Result<Option<PathBuf>, String> {
    use windows::Win32::{System::Com::*, UI::Shell::*};
    // GPUI ya inicializa COM en el hilo de la ventana. Se equilibra únicamente
    // la inicialización que esta llamada haya podido realizar.
    unsafe {
        let inicializado = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let resultado = (|| -> windows::core::Result<PathBuf> {
            let dialogo: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            dialogo.SetOptions(
                FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST | FOS_NOCHANGEDIR,
            )?;
            let titulo: Vec<u16> = titulo.encode_utf16().chain(std::iter::once(0)).collect();
            dialogo.SetTitle(PCWSTR(titulo.as_ptr()))?;
            dialogo.Show(None)?;
            let carpeta = dialogo.GetResult()?;
            let ruta = carpeta.GetDisplayName(SIGDN_FILESYSPATH)?;
            let texto = ruta.to_string();
            CoTaskMemFree(Some(ruta.0.cast()));
            Ok(PathBuf::from(texto?))
        })();
        if inicializado {
            CoUninitialize();
        }
        match resultado {
            Ok(ruta) => Ok(Some(ruta)),
            Err(error)
                if error.code()
                    == windows::core::HRESULT::from_win32(
                        windows::Win32::Foundation::ERROR_CANCELLED.0,
                    ) =>
            {
                Ok(None)
            }
            Err(error) => Err(format!("No se pudo abrir el selector de carpetas: {error}")),
        }
    }
}
