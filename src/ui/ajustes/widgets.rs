use super::*;
use crate::{
    theme::{self, Tokens},
    ui::app::PrismaApp,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon as Icono, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder;

/// Enlaces oficiales del proyecto, portados de `desktop/src/services/types.ts`.
pub(super) const SITIO: &str = "https://biglexj.com/desarrollo/prisma-upscaler";
pub(super) const DONACIONES: &str = "https://www.biglexj.com/donaciones";
pub(super) const CAFE: &str = "https://buymeacoffee.com/biglexj";
pub(super) const GITHUB: &str = "https://github.com/biglexj";
pub(super) const REPOSITORIO: &str = "https://github.com/biglexj/Prisma-Upscaler";
pub(super) const OPENMODELDB: &str = "https://openmodeldb.info/";
pub(super) const HUGGINGFACE: &str = "https://huggingface.co/models?pipeline_tag=image-to-image&sort=trending";
pub(super) const COMPROBANDO_SERVIDOR: &str = "Comprobando el servidor…";


pub(super) fn valor_bytes(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes < 1024 * 1024 {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MiB", bytes as f64 / MIB)
    }
}

/// Estilo visual de los botones del diálogo.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Estilo {
    /// Acción principal, con el color de marca.
    Primaria,
    /// Acción secundaria, sobre la superficie elevada.
    Secundaria,
    /// Elemento seleccionado (pestañas y preajustes).
    Activo,
    /// Acción discreta, sinemphasis.
    Fantasma,
}

// --- Utilidades de estilo ----------------------------------------------------

/// Icono con color y tamaño explícitos.
pub(super) fn icono(nombre: IconName, color: u32, tamano: f32) -> Icono {
    Icono::new(nombre)
        .size(px(tamano))
        .text_color(theme::hex(color))
}
/// Texto secundario.
pub(super) fn texto(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(theme::hex(p.text_muted))
        .child(contenido.into())
}
/// Texto terciario, para metadatos y pies.
pub(super) fn texto_dim(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(theme::hex(p.text_dim))
        .child(contenido.into())
}
/// Título de tarjeta.
pub(super) fn sub_titulo(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(p.text_main))
        .child(contenido.into())
}
/// Título principal.
pub(super) fn titulo(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::hex(p.text_main))
        .child(contenido.into())
}
/// Etiqueta de formulario con icono.
pub(super) fn etiqueta(p: Tokens, nombre: IconName, contenido: impl Into<SharedString>) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(p.text_muted))
        .child(icono(nombre, p.primary, 14.0))
        .child(contenido.into())
}
/// Píldora de estado.
pub(super) fn chip(contenido: impl Into<SharedString>, color: u32) -> Div {
    div()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .rounded(px(5.0))
        .px_2()
        .py(px(2.0))
        .bg(theme::hexa(color, 0.15))
        .text_color(theme::hex(color))
        .child(contenido.into())
}
/// Píldora de estado con icono.
pub(super) fn chip_icono(nombre: IconName, contenido: impl Into<SharedString>, color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .rounded(px(5.0))
        .px_2()
        .py(px(3.0))
        .bg(theme::hexa(color, 0.15))
        .text_color(theme::hex(color))
        .child(icono(nombre, color, 12.0))
        .child(contenido.into())
}
/// Círculo con icono, para cabeceras de tarjeta.
pub(super) fn burbuja(nombre: IconName, color: u32, tamano: f32) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(tamano))
        .flex_shrink_0()
        .rounded(px(tamano * 0.32))
        .bg(theme::hexa(color, 0.16))
        .border_1()
        .border_color(theme::hexa(color, 0.34))
        .child(icono(nombre, color, tamano * 0.55))
}
/// Tarjeta base del diálogo.
pub(super) fn grupo(p: Tokens) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .p_4()
        .rounded(px(theme::RADIUS_MD))
        .border_1()
        .border_color(p.borde())
        .bg(theme::hex(p.bg_surface))
}

pub(super) fn acento_dialogo(p: Tokens) -> Div {
    div()
        .mx_6()
        .mt_3()
        .h(px(3.0))
        .flex_shrink_0()
        .rounded_full()
        .bg(theme::hex(p.primary))
}

pub(super) fn contenido_licencias(p: Tokens) -> Div {
    let avisos = include_str!("../../../THIRD_PARTY_NOTICES.md");
    let contenido = avisos.split_once('\n').map_or(avisos, |(_, texto)| texto.trim_start());
    grupo(p).child(
        div()
            .text_size(px(13.0))
            .line_height(px(20.0))
            .text_color(theme::hex(p.text_main))
            .child(contenido),
    )
}

pub(super) fn ancho_dialogo(ventana: Pixels, proporcion: f32, minimo: f32, maximo: f32) -> Pixels {
    (ventana * proporcion)
        .clamp(px(minimo), px(maximo))
        .min((ventana - px(48.0)).max(px(1.0)))
}
/// Tarjeta teñida con el color de su estado.
pub(super) fn grupo_tintado(p: Tokens, color: u32, alfa: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_3()
        .w_full()
        .p_4()
        .rounded(px(theme::RADIUS_MD))
        .border_1()
        .border_color(theme::hexa(color, 0.30))
        .bg(theme::tinte(p.bg_surface, color, alfa))
}
/// Llamada informativa con icono, equivalente a `.engine-info-callout`.
pub(super) fn llamada(p: Tokens, nombre: IconName, encabezado: &str, cuerpo: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .px_4()
        .py_3()
        .rounded(px(theme::RADIUS_MD))
        .bg(theme::hexa(p.primary, 0.07))
        .border_1()
        .border_color(theme::hexa(p.primary, 0.22))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(icono(nombre, p.primary, 14.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::hex(p.text_main))
                        .child(encabezado.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(theme::hex(p.text_muted))
                .child(cuerpo.to_string()),
        )
}
/// Banda de aviso o error.
pub(super) fn alerta(p: Tokens, nombre: IconName, mensaje: &str, color: u32) -> Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .bg(theme::hexa(color, 0.12))
        .border_1()
        .border_color(theme::hexa(color, 0.30))
        .child(icono(nombre, color, 14.0))
        .child(
            div()
                .flex_1()
                .text_size(px(11.5))
                .text_color(theme::hex(p.text_main))
                .child(mensaje.to_string()),
        )
}
/// Botón del diálogo, con icono opcional.
pub(super) fn boton(
    p: Tokens,
    id: impl Into<ElementId>,
    etiqueta: &str,
    nombre: Option<IconName>,
    estilo: Estilo,
    deshabilitado: bool,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let color = match estilo {
        Estilo::Primaria => p.on_accent,
        Estilo::Secundaria => p.text_main,
        Estilo::Activo => p.text_main,
        Estilo::Fantasma => p.text_muted,
    };
    let leading = nombre.map(|n| {
        icono(n, if deshabilitado { p.text_muted } else { color }, 14.0).into_any_element()
    });
    boton_con_marca(p, id, etiqueta, leading, estilo, deshabilitado, accion, entidad)
}

pub(super) fn boton_con_marca(
    p: Tokens,
    id: impl Into<ElementId>,
    etiqueta: &str,
    leading: Option<AnyElement>,
    estilo: Estilo,
    deshabilitado: bool,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    let (fondo, borde, color, sombra): (Background, Hsla, u32, Vec<BoxShadow>) = match estilo {
        _ if deshabilitado => (
            theme::hex(p.bg_surface_elevated).into(),
            p.borde(),
            p.text_muted,
            vec![],
        ),
        Estilo::Primaria => (
            theme::hex(p.primary).into(),
            theme::hex(p.primary),
            p.on_accent,
            p.sombra_control(),
        ),
        Estilo::Secundaria => (
            theme::hex(p.bg_surface_elevated).into(),
            p.borde(),
            p.text_main,
            p.sombra_control(),
        ),
        Estilo::Activo => (
            theme::hexa(p.primary, 0.18).into(),
            theme::hex(p.primary),
            p.text_main,
            p.resplandor(p.primary, 0.18, 16.0),
        ),
        Estilo::Fantasma => (
            theme::hexa(p.on_overlay, 0.05).into(),
            theme::hexa(p.border_color, 0.05),
            p.text_muted,
            vec![],
        ),
    };
    let fondo_hover: Background = match estilo {
        Estilo::Primaria => theme::hex(p.primary_hover).into(),
        Estilo::Secundaria => theme::hex(p.bg_surface_hover).into(),
        Estilo::Activo => theme::hexa(p.primary, 0.26).into(),
        Estilo::Fantasma => theme::hexa(p.on_overlay, 0.10).into(),
    };
    div()
        .id(id)
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(borde)
        .bg(fondo)
        .shadow(sombra)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(color))
        .cursor(if deshabilitado {
            CursorStyle::Arrow
        } else {
            CursorStyle::PointingHand
        })
        .when(!deshabilitado, |b| b.hover(move |s| s.bg(fondo_hover)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if !deshabilitado {
                entidad.update(cx, |this, cx| {
                    this.accion_ajustes(accion.clone(), window, cx)
                });
            }
        })
        .children(leading)
        .child(etiqueta.to_string())
}
/// Botón de icono, sin etiqueta.
pub(super) fn boton_icono(
    p: Tokens,
    id: impl Into<ElementId>,
    nombre: IconName,
    descripcion: &'static str,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(30.0))
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(theme::hexa(p.border_color, 0.05))
        .bg(theme::hexa(p.on_overlay, 0.05))
        .text_color(theme::hex(p.text_muted))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| {
            s.bg(theme::hexa(p.on_overlay, 0.12))
                .text_color(theme::hex(p.text_main))
        })
        .tooltip(move |window, cx| Tooltip::new(descripcion).build(window, cx))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(accion.clone(), window, cx)
            })
        })
        .child(icono(nombre, p.text_muted, 15.0))
}
/// Pestaña del diálogo, con contador opcional.
pub(super) fn pestana_boton(
    p: Tokens,
    nombre: IconName,
    etiqueta: &str,
    contador: Option<usize>,
    activa: bool,
    pestana: Pestana,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let id = format!("ajustes-pestana-{etiqueta}");
    let (fondo, borde, color) = if activa {
        (
            theme::hexa(p.primary, 0.18),
            theme::hex(p.primary),
            p.text_main,
        )
    } else {
        (
            theme::hexa(p.on_overlay, 0.04),
            theme::hexa(p.border_color, 0.05),
            p.text_muted,
        )
    };
    let fondo_hover = if activa {
        theme::hexa(p.primary, 0.26)
    } else {
        theme::hexa(p.on_overlay, 0.09)
    };
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(borde)
        .bg(fondo)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(color))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| s.bg(fondo_hover))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(Accion::Pestana(pestana), window, cx)
            })
        })
        .child(icono(nombre, color, 14.0))
        .child(etiqueta.to_string())
        .when_some(contador, |v, n| v.child(chip(n.to_string(), color)))
}
/// Preajuste de modalidad, equivalente a `.preset-btn`.
pub(super) fn preajuste(
    p: Tokens,
    id: impl Into<ElementId>,
    nombre: IconName,
    etiqueta: &str,
    activo: bool,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let (fondo, borde, color) = if activo {
        (
            theme::hexa(p.primary, 0.18),
            theme::hex(p.primary),
            p.text_main,
        )
    } else {
        (theme::hex(p.bg_surface_elevated), p.borde(), p.text_muted)
    };
    let fondo_hover = if activo {
        theme::hexa(p.primary, 0.26)
    } else {
        theme::hex(p.bg_surface_hover)
    };
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(borde)
        .bg(fondo)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(color))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| s.bg(fondo_hover))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(accion.clone(), window, cx)
            })
        })
        .child(icono(nombre, color, 15.0))
        .child(etiqueta.to_string())
}
/// Enlace de texto con acción, equivalente a `.advanced-toggle-btn`.
pub(super) fn enlace_texto(
    p: Tokens,
    id: impl Into<ElementId>,
    texto: &str,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id(id)
        .text_size(px(11.5))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(p.text_dim))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| s.text_color(theme::hex(p.primary)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(accion.clone(), window, cx)
            })
        })
        .child(texto.to_string())
}

pub(super) fn animaciones_del_sistema() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };

    let mut habilitadas = 0i32;
    // SPI_GETCLIENTAREAANIMATION escribe un BOOL de Win32 en el búfer.
    let consulta = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut habilitadas as *mut i32).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    consulta.is_ok() && habilitadas != 0
}

