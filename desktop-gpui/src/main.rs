//! Prueba de humo: ventana GPUI (GPUI Kit) con la versión de GPUI visible en
//! el título de la ventana y en la cabecera.
//!
//! Ejecutar con toolchain MSVC (GPUI no compila con el target por defecto
//! `x86_64-pc-windows-gnullvm` de la máquina):
//!
//! ```bash
//! mise dev:gpui
//! ```

use gpui_kit::component::button::*;
use gpui_kit::component::*;
use gpui_kit::*;

/// Versión de GPUI realmente compilada, resuelta en build.rs desde Cargo.lock.
const GPUI: &str = env!("GPUI_VERSION");

fn linea_versiones() -> String {
    format!("gpui {GPUI}")
}

fn titulo_ventana() -> String {
    format!("Prisma Upscaler · gpui {GPUI}")
}

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
            // Cabecera: versión de GPUI, arriba y visible de un vistazo.
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(0x9aa0a6))
                    .child(linea_versiones()),
            )
            .child("Prisma Upscaler - GPUI Kit")
            .child(
                Button::new("ok")
                    .primary()
                    .label("Let's Go!")
                    .on_click(|_, _, _| println!("Clicked!")),
            )
    }
}

fn main() {
    println!("Prisma Upscaler - prueba GPUI");
    println!("  {}\n", linea_versiones());

    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);

        // La ventana abre con los bounds por defecto, que pueden exceder la
        // pantalla y dejar el titulo recortado: se fija un tamano y se centra.
        let tamano = gpui_kit::Size {
            width: px(560.0),
            height: px(300.0),
        };

        let mut options = WindowOptions::default();
        options.window_bounds = Some(WindowBounds::Windowed(gpui_kit::Bounds::centered(None, tamano, cx)));
        options.titlebar = Some(TitlebarOptions {
            title: Some(titulo_ventana().into()),
            ..Default::default()
        });

        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Demo)).expect("Failed to open window");
    });
}
