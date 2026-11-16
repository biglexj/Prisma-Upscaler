//! Interfaz GPUI (GPUI Kit) de Prisma Upscaler.
//!
//! Migración del flujo principal de la GUI de Tauri v2 + React 19: cabecera,
//! panel de pasos, selección de imagen, elección de motor y escala, ejecución
//! real del motor y comparador antes/después.
//!
//! Ejecutar con el toolchain por defecto de la máquina:
//!
//! ```bash
//! mise dev:gpui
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
        .with_assets(gpui_kit::assets::AllAssets)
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
            options.titlebar = Some(TitlebarOptions {
                title: Some(format!("Prisma Upscaler · gpui {GPUI}").into()),
                ..Default::default()
            });

            gpui_kit::open_window(options, cx, move |window, cx| {
                cx.new(|cx| PrismaApp::new(handle.clone(), window, cx))
            })
            .expect("no se pudo abrir la ventana");
        });
}
