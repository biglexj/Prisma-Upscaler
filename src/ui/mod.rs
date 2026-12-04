pub(crate) mod ajustes;
pub(crate) mod app;
pub(crate) mod theme;
pub(crate) mod visor;

use gpui_kit::{Div, ObjectFit, ParentElement, RenderImage, Styled, StyledImage, div, img};
use std::sync::Arc;

fn fondo_dialogo(imagen: Option<&Arc<RenderImage>>, paleta: theme::Tokens) -> Div {
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .children(imagen.cloned().map(|imagen| {
            img(imagen)
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover)
        }))
        .child(div().absolute().inset_0().bg(theme::hexa(paleta.bg_base, 0.70)))
}
