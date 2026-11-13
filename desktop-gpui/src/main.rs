//! Prueba de humo: ventana GPUI (GPUI Kit) con un botón.
//!
//! Ejecutar con toolchain MSVC (GPUI no compila con el target por defecto
//! `x86_64-pc-windows-gnullvm` de la máquina):
//!
//! ```bash
//! cargo +stable-x86_64-pc-windows-msvc run --manifest-path desktop-gpui/Cargo.toml
//! ```

use gpui_kit::component::button::*;
use gpui_kit::component::*;
use gpui_kit::*;

struct Demo;

impl Render for Demo {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .gap_2()
            .size_full()
            .items_center()
            .justify_center()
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
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);

        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Demo))
            .expect("Failed to open window");
    });
}
