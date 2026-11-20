//! Interfaz GPUI (GPUI Kit) de Prisma Upscaler.
//!
//! Migración del flujo principal de la GUI de Tauri v2 + React 19: cabecera,
//! panel de pasos, selección de imagen, elección de motor y escala, ejecución
//! real del motor y comparador antes/después.
//!
//! Ejecutar con el toolchain por defecto de la máquina:
//!
//! ```bash
//! mise dev gpui
//! ```

// El catálogo de modelos y las paletas se portan completos, aunque algunas
// entradas aún no se muestran en la interfaz migrada.
#![allow(dead_code)]

mod ajustes;
mod app;
mod config;
mod dialogo;
mod engine;
mod lotes;
mod models;
mod servicios;
mod theme;

use app::PrismaApp;
use gpui_kit::*;
use std::borrow::Cow;

struct PrismaAssets;

const ASSETS_PRISMA: &[(&str, &[u8])] = &[
    (
        "icons/prisma-comparar.svg",
        include_bytes!("prisma-comparar.svg"),
    ),
    (
        "branding/prisma-upscaler.png",
        include_bytes!("../../assets/branding/icons/icon.png"),
    ),
];

impl AssetSource for PrismaAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = ASSETS_PRISMA.iter().find(|(nombre, _)| *nombre == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        gpui_kit::assets::AllAssets.load(path)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut assets = gpui_kit::assets::AllAssets.list(path)?;
        assets.extend(ASSETS_PRISMA.iter().filter_map(|&(nombre, _)| {
            nombre.starts_with(path).then(|| SharedString::from(nombre))
        }));
        Ok(assets)
    }
}

/// Versión de GPUI realmente compilada, resuelta en build.rs desde Cargo.lock.
const GPUI: &str = env!("GPUI_VERSION");

fn main() {
    println!("Prisma Upscaler - interfaz GPUI");
    println!("  gpui {GPUI}");

    // Runtime de Tokio para las inferencias: `processing` es asíncrono.
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("no se pudo crear el runtime de Tokio");
    let handle = runtime.handle().clone();

    // El runtime debe vivir mientras la aplicación; se mantiene en un hilo
    // dedicado que espera indefinidamente.
    std::thread::spawn(move || {
        runtime.block_on(async { std::future::pending::<()>().await });
    });

    gpui_kit::application()
        // Los iconos de Lucide que usa la interfaz actual (folder, settings,
        // clock, maximize-2...) vienen con GPUI Kit.
        .with_assets(PrismaAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            theme::aplicar(theme::CLASICO.tokens, cx);

            let tamano = Size {
                width: px(1180.0),
                height: px(760.0),
            };

            let mut options = WindowOptions::default();
            options.window_bounds =
                Some(WindowBounds::Windowed(Bounds::centered(None, tamano, cx)));
            let pestana = std::env::var("PRISMA_AJUSTES").unwrap_or_default();
            let pid = std::process::id();
            let titulo = if pestana.is_empty() {
                "Prisma Upscaler".to_string()
            } else {
                format!("Prisma Upscaler · {pestana} · {pid}")
            };
            options.titlebar = Some(TitlebarOptions {
                title: Some(titulo.into()),
                ..Default::default()
            });

            gpui_kit::open_window(options, cx, move |window, cx| {
                let app = cx.new(|cx| PrismaApp::new(handle.clone(), window, cx));
                if let Some(pestana) = std::env::var_os("PRISMA_AJUSTES") {
                    app.update(cx, |app, cx| {
                        let nombre = pestana.to_string_lossy();
                        if nombre == "acerca" {
                            app.abrir_acerca(window, cx);
                        } else {
                            app.abrir_ajustes(window, cx);
                            app.ajustes.pestana = match nombre.as_ref() {
                                "apariencia" => crate::ajustes::Pestana::Apariencia,
                                "modelos" => crate::ajustes::Pestana::Modelos,
                                _ => crate::ajustes::Pestana::Conexion,
                            };
                            if nombre == "remoto" {
                                app.ajustes.borrador.modo = crate::config::Modo::Remoto;
                                app.ajustes.pestana = crate::ajustes::Pestana::Conexion;
                            }
                        }
                        cx.notify();
                    });
                }
                app
            })
            .expect("no se pudo abrir la ventana");
        });
}
