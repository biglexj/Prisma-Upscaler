//! Interfaz GPUI (GPUI Kit) de Prisma Upscaler.
//!
//! Entrada de la aplicación de escritorio en Windows.
//!
//! Ejecutar con el toolchain por defecto de la máquina:
//!
//! ```bash
//! mise dev
//! ```

// El catálogo de modelos y las paletas se portan completos, aunque algunas
// entradas aún no se muestran en la interfaz migrada.
#![allow(dead_code)]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod features;
mod platform;
mod ui;

use features::{actualizaciones, escalado::{engine, models, servicios}, lotes};
use platform::{config, dialogo, modal_backdrop};
use ui::{ajustes, app, theme};

use app::PrismaApp;
use gpui_kit::*;
use std::borrow::Cow;

struct PrismaAssets;

const ASSETS_PRISMA: &[(&str, &[u8])] = &[
    ("icons/acerca-info.svg", include_bytes!("ui/ajustes/acerca-info.svg")),
    ("icons/acerca-actualizaciones.svg", include_bytes!("ui/ajustes/acerca-actualizaciones.svg")),
    ("icons/acerca-corazon.svg", include_bytes!("ui/ajustes/acerca-corazon.svg")),
    ("icons/acerca-cafe.svg", include_bytes!("ui/ajustes/acerca-cafe.svg")),
    (
        "icons/prisma-comparar.svg",
        include_bytes!("ui/prisma-comparar.svg"),
    ),
    (
        "icons/biglexj-symbol.svg",
        include_bytes!("../assets/branding/icons/biglexj-symbol-white.svg"),
    ),
    (
        "branding/prisma-upscaler.png",
        include_bytes!("../assets/branding/icons/icon.png"),
    ),
    (
        "models/realesrgan-x4plus-anime.webp",
        include_bytes!("../assets/models/realesrgan-x4plus-anime.webp"),
    ),
    (
        "models/realesrgan-x4plus.webp",
        include_bytes!("../assets/models/realesrgan-x4plus.webp"),
    ),
    (
        "models/ultrasharp.webp",
        include_bytes!("../assets/models/ultrasharp.webp"),
    ),
    (
        "models/remacri.webp",
        include_bytes!("../assets/models/remacri.webp"),
    ),
    (
        "models/ultramix_balanced.webp",
        include_bytes!("../assets/models/ultramix_balanced.webp"),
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

            let mut options = WindowOptions::default();
            let (bounds, usar_medida_inicial) = config::resolver_bounds_ventana(cx);
            options.window_bounds = Some(bounds);
            let minimo = config::minimo_ventana();
            options.window_min_size = Some(
                cx.primary_display()
                    .map_or(minimo, |monitor| minimo.min(&monitor.visible_bounds().size)),
            );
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
                #[cfg(windows)]
                if usar_medida_inicial {
                    window.on_next_frame(|window, cx| {
                        if let Err(error) = config::ajustar_marco_inicial(window, cx) {
                            eprintln!("No se pudo ajustar el marco inicial: {error}");
                        }
                    });
                }
                let app = cx.new(|cx| PrismaApp::new(handle.clone(), window, cx));
                app.update(cx, |app, cx| {
                    app.buscar_actualizacion(false, cx);
                    app.refrescar_servidores_remotos(cx);
                });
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
