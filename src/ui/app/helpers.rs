use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::*;
use std::sync::Arc;
use crate::{models::Modelo, theme};

pub(in crate::ui) const LADO_PREVIA_RAPIDA: u32 = 960;
pub(in crate::ui) const MAX_LADO_VISOR: u32 = 2560;

pub(in crate::ui) fn tamano_vista_imagen(ancho: u32, alto: u32, maximo: u32) -> (u32, u32) {
    let ancho = ancho.max(1);
    let alto = alto.max(1);
    let maximo = maximo.max(1);
    let mayor = ancho.max(alto);
    if mayor <= maximo {
        return (ancho, alto);
    }
    let escala = maximo as f64 / mayor as f64;
    (
        ((ancho as f64 * escala).round() as u32).max(1),
        ((alto as f64 * escala).round() as u32).max(1),
    )
}

fn leer_orientacion(ruta: &std::path::Path) -> Option<image::metadata::Orientation> {
    use image::{ImageDecoder, ImageReader};

    let lector = ImageReader::open(ruta).ok()?.with_guessed_format().ok()?;
    let mut decodificador = lector.into_decoder().ok()?;
    decodificador.orientation().ok()
}

#[cfg(target_os = "windows")]
fn cargar_vista_wic(
    ruta: &std::path::Path,
    maximo: u32,
    rapido: bool,
) -> Result<(Arc<RenderImage>, (u32, u32)), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::{
        Win32::{
            Foundation::GENERIC_READ,
            Graphics::Imaging::{
                CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGRA, IWICBitmapSource,
                IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapInterpolationModeFant,
                WICBitmapInterpolationModeLinear, WICBitmapPaletteTypeCustom,
                WICDecodeMetadataCacheOnDemand,
            },
            System::Com::{
                CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
            },
        },
        core::{Interface, PCWSTR},
    };

    let wide: Vec<u16> = ruta
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let factory: IWICImagingFactory = CoCreateInstance(
            &CLSID_WICImagingFactory,
            None::<&windows::core::IUnknown>,
            CLSCTX_INPROC_SERVER,
        )
        .map_err(|e| e.to_string())?;
        let decoder = factory
            .CreateDecoderFromFilename(
                PCWSTR(wide.as_ptr()),
                None,
                GENERIC_READ,
                WICDecodeMetadataCacheOnDemand,
            )
            .map_err(|e| e.to_string())?;
        let frame = decoder.GetFrame(0).map_err(|e| e.to_string())?;
        let (mut ancho, mut alto) = (0u32, 0u32);
        frame
            .GetSize(&mut ancho, &mut alto)
            .map_err(|e| e.to_string())?;
        if ancho == 0 || alto == 0 {
            return Err("La imagen tiene dimensiones vacías.".into());
        }

        let (vw, vh) = tamano_vista_imagen(ancho, alto, maximo);
        let source: IWICBitmapSource = if (vw, vh) != (ancho, alto) {
            let scaler = factory.CreateBitmapScaler().map_err(|e| e.to_string())?;
            let modo = if rapido {
                WICBitmapInterpolationModeLinear
            } else {
                WICBitmapInterpolationModeFant
            };
            scaler
                .Initialize(&frame, vw, vh, modo)
                .map_err(|e| e.to_string())?;
            scaler.cast().map_err(|e| e.to_string())?
        } else {
            frame.cast().map_err(|e| e.to_string())?
        };

        let formato = source.GetPixelFormat().map_err(|e| e.to_string())?;
        let final_source: IWICBitmapSource = if formato != GUID_WICPixelFormat32bppBGRA {
            let converter = factory.CreateFormatConverter().map_err(|e| e.to_string())?;
            converter
                .Initialize(
                    &source,
                    &GUID_WICPixelFormat32bppBGRA,
                    WICBitmapDitherTypeNone,
                    None::<&windows::Win32::Graphics::Imaging::IWICPalette>,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .map_err(|e| e.to_string())?;
            converter.cast().map_err(|e| e.to_string())?
        } else {
            source
        };

        let stride = vw.checked_mul(4).ok_or("La imagen es demasiado grande.")?;
        let tamano = (stride as usize)
            .checked_mul(vh as usize)
            .ok_or("La imagen es demasiado grande.")?;
        let mut bgra = vec![0u8; tamano];
        final_source
            .CopyPixels(std::ptr::null(), stride, &mut bgra)
            .map_err(|e| e.to_string())?;

        let imagen = image::RgbaImage::from_raw(vw, vh, bgra)
            .ok_or("No se pudo construir la vista previa BGRA.")?;
        Ok((
            Arc::new(RenderImage::new(vec![image::Frame::new(imagen)])),
            (ancho, alto),
        ))
    }
}

fn cargar_vista_rust(
    ruta: &std::path::Path,
    orientacion: Option<image::metadata::Orientation>,
    maximo: u32,
    rapido: bool,
) -> Result<(Arc<RenderImage>, (u32, u32)), String> {
    use image::{DynamicImage, GenericImageView, ImageDecoder, ImageReader, imageops::FilterType};

    let bytes = std::fs::read(ruta).map_err(|e| e.to_string())?;
    let mut decodificador = ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_decoder()
        .map_err(|e| e.to_string())?;
    let orientacion = orientacion.unwrap_or_else(|| {
        decodificador
            .orientation()
            .unwrap_or(image::metadata::Orientation::NoTransforms)
    });
    let mut imagen = DynamicImage::from_decoder(decodificador).map_err(|e| e.to_string())?;
    imagen.apply_orientation(orientacion);

    let dimensiones = imagen.dimensions();
    let (vw, vh) = tamano_vista_imagen(dimensiones.0, dimensiones.1, maximo);
    let vista = if (vw, vh) != dimensiones {
        if rapido {
            imagen.resize_exact(vw, vh, FilterType::Nearest)
        } else {
            imagen.thumbnail_exact(vw, vh)
        }
    } else {
        imagen
    };

    let mut bgra = vista.into_rgba8();
    for pixel in bgra.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Ok((
        Arc::new(RenderImage::new(vec![image::Frame::new(bgra)])),
        dimensiones,
    ))
}

pub(in crate::ui) fn cargar_vista_imagen_limite(
    ruta: &std::path::Path,
    maximo: u32,
    rapido: bool,
) -> Result<(Arc<RenderImage>, (u32, u32)), String> {
    let orientacion = leer_orientacion(ruta);
    #[cfg(target_os = "windows")]
    if orientacion == Some(image::metadata::Orientation::NoTransforms) {
        if let Ok(resultado) = cargar_vista_wic(ruta, maximo, rapido) {
            return Ok(resultado);
        }
    }
    cargar_vista_rust(ruta, orientacion, maximo, rapido)
}

pub(in crate::ui) fn cargar_vista_imagen(
    ruta: &std::path::Path,
) -> Result<(Arc<RenderImage>, (u32, u32)), String> {
    cargar_vista_imagen_limite(ruta, MAX_LADO_VISOR, false)
}

pub(in crate::ui) fn indicador_procesando(
    icono: IconName,
    color: Hsla,
    tamano: Pixels,
    animar: bool,
) -> AnyElement {
    let icon = Icon::new(icono).size(tamano).text_color(color);
    if animar {
        icon.with_animation(
            "procesando-giro",
            Animation::new(std::time::Duration::from_millis(900))
                .repeat()
                .with_easing(ease_in_out)
                .with_max_fps(20.0),
            |icon, delta| icon.transform(Transformation::rotate(percentage(delta))),
        )
        .into_any_element()
    } else {
        icon.into_any_element()
    }
}

pub(in crate::ui) fn indicador_destello(
    icono: IconName,
    color: Hsla,
    tamano: Pixels,
    animar: bool,
) -> AnyElement {
    let caja = div().size(tamano).flex().items_center().justify_center();
    if animar {
        caja.with_animation(
            "procesando-destello",
            Animation::new(std::time::Duration::from_millis(1200))
                .repeat()
                .with_max_fps(20.0),
            move |caja, delta| {
                let pulso = (1.0 - (delta * std::f32::consts::TAU).cos()) * 0.5;
                caja.opacity(0.40 + 0.60 * pulso)
                    .child(Icon::new(icono).size(tamano * (0.86 + 0.18 * pulso)).text_color(color))
            },
        )
        .into_any_element()
    } else {
        caja.child(Icon::new(icono).size(tamano).text_color(color))
            .into_any_element()
    }
}

pub(in crate::ui) fn icono_selector(paleta: theme::Tokens, icono: IconName) -> Div {
    div()
        .flex_none()
        .size(px(34.0))
        .rounded(px(12.0))
        .bg(theme::hexa(paleta.primary, 0.12))
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(icono)
                .size(px(18.0))
                .text_color(theme::hex(paleta.primary)),
        )
}

/// Respuesta compartida de los selectores y botones secundarios.
pub(in crate::ui) fn resaltar_control(paleta: theme::Tokens) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |estilo| {
        estilo
            .bg(theme::hex(paleta.bg_surface_hover))
            .border_color(theme::hexa(paleta.primary, 0.4))
            .shadow(paleta.resplandor(paleta.primary, 0.15, 14.0))
    }
}

pub(in crate::ui) fn presionar_control(paleta: theme::Tokens) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |estilo| {
        estilo
            .bg(theme::hex(paleta.bg_surface_active))
            .shadow(paleta.sombra_control())
    }
}

/// Tarjeta del panel lateral, equivalente a `.step-card`.
pub(in crate::ui) fn tarjeta(paleta: theme::Tokens) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .items_start()
        .rounded(px(12.0))
        .border_1()
        .border_color(paleta.borde())
        .bg(theme::hex(paleta.bg_surface_elevated))
        .shadow(paleta.sombra_control())
}

/// Etiqueta de paso, equivalente a `.step-badge`.
pub(in crate::ui) fn badge_paso(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .flex_shrink_0()
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .rounded(px(4.0))
        .px_2()
        .py(px(3.0))
        .bg(theme::hexa(paleta.on_overlay, 0.08))
        .text_color(theme::hex(paleta.text_muted))
        .child(texto.to_uppercase())
}

/// Encabezado de paso, equivalente a `.step-header`: insignia y título en la
/// misma fila, con 8 px de separación.
pub(in crate::ui) fn encabezado_paso(paleta: theme::Tokens, numero: &str, titulo: &str) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .child(badge_paso(paleta, numero))
        .child(titulo_paso(paleta, titulo))
}

/// Título de paso, equivalente a `.step-title`.
pub(in crate::ui) fn titulo_paso(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .text_size(px(13.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::hex(paleta.text_main))
        .child(texto.to_string())
}

/// Texto secundario, equivalente a `.sub-text`.
pub(in crate::ui) fn texto_secundario(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .text_size(px(11.0))
        .text_color(theme::hex(paleta.text_dim))
        .child(texto.to_string())
}

/// Píldora de estado, equivalente a `.status-chip`.
pub(in crate::ui) fn chip(texto: &str, color: u32) -> gpui::Div {
    div()
        .flex_shrink_0()
        .whitespace_nowrap()
        .text_size(px(11.0))
        .rounded(px(4.0))
        .px_2()
        .py(px(2.0))
        .bg(theme::hexa(color, 0.15))
        .text_color(theme::hex(color))
        .child(texto.to_string())
}

/// Etiqueta sobre la vista previa, equivalente a `.comparativa-tag`.
pub(in crate::ui) fn tag_comparativa(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(2.5))
        .rounded(px(5.0))
        .bg(theme::hexa(paleta.bg_overlay, 0.85))
        .shadow(paleta.sombra_suave())
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(paleta.on_overlay))
        .child(texto.to_string())
}

/// Vista previa de la comparativa de un modelo, equivalente a
/// `.model-card-comparativa-wrapper`. Sin imagen, no se muestra nada.
pub(in crate::ui) fn vista_previa(paleta: theme::Tokens, modelo: &Modelo) -> Vec<gpui::AnyElement> {
    let Some(archivo) = modelo.previa else {
        return Vec::new();
    };
    let recurso = format!("models/{archivo}");
    let escala = modelo.escalas.last().copied().unwrap_or(4);

    vec![
        div()
            .relative()
            .w_full()
            .h(px(150.0))
            .mt_1()
            .rounded(px(12.0))
            .overflow_hidden()
            .border_1()
            .border_color(theme::hexa(paleta.on_overlay, 0.1))
            .bg(theme::hexa(paleta.shadow, 0.4))
            .shadow(paleta.sombra_suave())
            .child(img(recurso).w_full().h_full())
            // Etiquetas de la comparativa.
            .child(
                div()
                    .absolute()
                    .bottom(px(8.0))
                    .left(px(8.0))
                    .child(tag_comparativa(paleta, "Antes (Original)")),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(8.0))
                    .right(px(8.0))
                    .child(tag_comparativa(
                        paleta,
                        &format!("Después (Super-Resolución {escala}x)"),
                    )),
            )
            // Insignia central del divisor.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(24.0))
                            .rounded_full()
                            .bg(theme::hexa(paleta.bg_overlay, 0.88))
                            .border_1()
                            .border_color(theme::hexa(paleta.primary, 0.65))
                            .shadow(paleta.resplandor(paleta.primary, 0.30, 12.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(12.0))
                            .text_color(rgb(paleta.on_overlay))
                            .child("⚡"),
                    ),
            )
            .into_any_element(),
    ]
}

/// Extensiones de imagen aceptadas al arrastrar un archivo sobre la zona.
pub(in crate::ui) fn es_imagen(ruta: &std::path::Path) -> bool {
    matches!(
        ruta.extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "bmp")
    )
}

/// Distintivo flotante del comparador, equivalente a `.comparison-badge`.
pub(in crate::ui) fn distintivo_visor(paleta: theme::Tokens, texto: impl Into<SharedString>, borde: Hsla) -> Div {
    div()
        .px_3()
        .py(px(5.0))
        .rounded(px(8.0))
        .bg(theme::hexa(paleta.bg_overlay, 0.85))
        .border_1()
        .border_color(borde)
        .shadow(paleta.sombra_suave())
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(rgb(paleta.on_overlay))
        .child(texto.into())
}

/// Píldora con icono, como las que llevan icono en la interfaz original.
pub(in crate::ui) fn chip_con_icon(icon: IconName, texto: &str, color: u32) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .whitespace_nowrap()
        .items_center()
        .gap_1()
        .text_size(px(11.0))
        .rounded(px(4.0))
        .px_2()
        .py(px(2.0))
        .bg(theme::hexa(color, 0.15))
        .text_color(theme::hex(color))
        .child(icon)
        .child(texto.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        LADO_PREVIA_RAPIDA, MAX_LADO_VISOR, cargar_vista_imagen, cargar_vista_imagen_limite,
        tamano_vista_imagen,
    };

    #[test]
    fn tamano_vista_imagen_preserva_proporcion_y_acota_lados_grandes() {
        assert_eq!(tamano_vista_imagen(1920, 1080, MAX_LADO_VISOR), (1920, 1080));
        assert_eq!(tamano_vista_imagen(7680, 4320, MAX_LADO_VISOR), (2560, 1440));
        assert_eq!(tamano_vista_imagen(3000, 6000, MAX_LADO_VISOR), (1280, 2560));
        assert_eq!(tamano_vista_imagen(10000, 1, MAX_LADO_VISOR), (2560, 1));
    }

    #[test]
    fn cargar_vista_imagen_devuelve_dimensiones_reales_y_vista_reducida() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("grande.png");
        image::DynamicImage::new_rgb8(3200, 1600).save(&ruta).unwrap();
        let (vista, dimensiones) = cargar_vista_imagen(&ruta).unwrap();
        assert_eq!(dimensiones, (3200, 1600));
        let size = vista.size(0);
        assert_eq!((size.width.0, size.height.0), (2560, 1280));
    }

    #[test]
    fn cargar_vista_imagen_limite_entrega_previa_rapida_y_canales_bgra() {
        let dir = tempfile::tempdir().unwrap();
        let ruta = dir.path().join("fullhd.png");
        let imagen = image::RgbImage::from_pixel(1920, 1080, image::Rgb([220, 40, 20]));
        imagen.save(&ruta).unwrap();

        let (rapida, dim_rapida) =
            cargar_vista_imagen_limite(&ruta, LADO_PREVIA_RAPIDA, true).unwrap();
        assert_eq!(dim_rapida, (1920, 1080));
        assert_eq!((rapida.size(0).width.0, rapida.size(0).height.0), (960, 540));
        assert_eq!(&rapida.as_bytes(0).unwrap()[..4], &[20, 40, 220, 255]);

        let (nitida, dim_nitida) =
            cargar_vista_imagen_limite(&ruta, MAX_LADO_VISOR, false).unwrap();
        assert_eq!(dim_nitida, (1920, 1080));
        assert_eq!(
            (nitida.size(0).width.0, nitida.size(0).height.0),
            (1920, 1080)
        );
        assert_eq!(&nitida.as_bytes(0).unwrap()[..4], &[20, 40, 220, 255]);
    }
}

