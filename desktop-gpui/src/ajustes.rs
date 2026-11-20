//! Ajustes nativos: conexión, apariencia, modelos y datos del producto.
//!
//! La presentación reproduce la de la interfaz anterior (`desktop/src`): cada
//! pestaña se compone de tarjetas con color propio, distintivos de estado,
//! píldoras de metadatos y un pie de diálogo con las acciones principales.
use crate::{
    app::{PrismaApp, VERSION_APP},
    config::{self, Modo, Preferencias},
    dialogo, engine, models, servicios,
    theme::{self, Tokens},
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon as Icono,
    input::{Input, InputState},
    scroll::ScrollableElement,
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::{future::Future, path::PathBuf};

/// Enlaces oficiales del proyecto, portados de `desktop/src/services/types.ts`.
const SITIO: &str = "https://biglexj.com/desarrollo/prisma-upscaler";
const DONACIONES: &str = "https://www.biglexj.com/donaciones";
const CAFE: &str = "https://buymeacoffee.com/biglexj";
const GITHUB: &str = "https://github.com/biglexj";
const REPOSITORIO: &str = "https://github.com/biglexj/Prisma-Upscaler";
const OPENMODELDB: &str = "https://openmodeldb.info/";
const HUGGINGFACE: &str =
    "https://huggingface.co/models?pipeline_tag=image-to-image&sort=trending";
const GUIA_REMOTA: &str = "https://github.com/biglexj/prisma-upscaler/blob/main/docs/DEPLOYMENT_GUIDE.md";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pestana {
    Conexion,
    Apariencia,
    Modelos,
}

/// Pestañas del diálogo, con su icono y su etiqueta.
const PESTANAS: &[(Pestana, &str, IconName)] = &[
    (Pestana::Apariencia, "Preferencias", IconName::Palette),
    (Pestana::Conexion, "Motor", IconName::Cpu),
    (Pestana::Modelos, "Modelos", IconName::Layers),
];

#[derive(Clone)]
pub enum Accion {
    Pestana(Pestana),
    Modo(Modo),
    Tema(&'static str),
    ModoColor(theme::ModoColor),
    Efectos,
    RestablecerNombre,
    Avanzado,
    ElegirMotor,
    MotorPredeterminado,
    AbrirModelos,
    InstalarMotor,
    Descargar(String),
    Importar,
    PedirEliminar(String),
    Eliminar(String),
    CancelarEliminar,
    Refrescar,
    Probar,
    Guardar,
    Cerrar,
    CerrarAcerca,
    Enlace(&'static str),
    Licencias,
}
pub struct Ajustes {
    pub abierto: bool,
    pub pestana: Pestana,
    pub borrador: Preferencias,
    pub url: Entity<InputState>,
    pub token: Entity<InputState>,
    pub plantilla_nombre: Entity<InputState>,
    pub ocupado: Option<String>,
    pub error: Option<String>,
    pub aviso: Option<String>,
    pub salud: Option<(String, servicios::Salud)>,
    pub modelos: Vec<servicios::ArchivoModelo>,
    pub confirma_eliminacion: Option<String>,
    pub licencias: bool,
    /// `true` con las opciones avanzadas del daemon local desplegadas.
    pub avanzado: bool,
}
impl Ajustes {
    pub fn new(
        preferencias: &Preferencias,
        token: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self {
            abierto: false,
            pestana: Pestana::Conexion,
            borrador: preferencias.clone(),
            url: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(preferencias.servidor.clone())
                    .placeholder("https://servidor:8085")
            }),
            token: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(token.to_string())
                    .masked(true)
                    .placeholder("Token del servidor")
            }),
            plantilla_nombre: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(preferencias.plantilla_nombre.clone())
                    .placeholder(config::PLANTILLA_NOMBRE_PREDETERMINADA)
            }),
            ocupado: None,
            error: None,
            aviso: None,
            salud: None,
            modelos: vec![],
            confirma_eliminacion: None,
            licencias: false,
            avanzado: false,
        }
    }
    fn directorio(&self) -> PathBuf {
        self.borrador
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor)
    }
}

/// Estilo visual de los botones del diálogo.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Estilo {
    /// Acción principal, con el degradado de marca.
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
fn icono(nombre: IconName, color: u32, tamano: f32) -> Icono {
    Icono::new(nombre)
        .size(px(tamano))
        .text_color(theme::hex(color))
}
/// Texto secundario.
fn texto(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(theme::hex(p.text_muted))
        .child(contenido.into())
}
/// Texto terciario, para metadatos y pies.
fn texto_dim(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.0))
        .text_color(theme::hex(p.text_dim))
        .child(contenido.into())
}
/// Título de tarjeta.
fn sub_titulo(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(p.text_main))
        .child(contenido.into())
}
/// Título principal.
fn titulo(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::hex(p.text_main))
        .child(contenido.into())
}
/// Etiqueta de formulario con icono.
fn etiqueta(p: Tokens, nombre: IconName, contenido: impl Into<SharedString>) -> Div {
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
fn chip(contenido: impl Into<SharedString>, color: u32) -> Div {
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
fn chip_icono(nombre: IconName, contenido: impl Into<SharedString>, color: u32) -> Div {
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
fn burbuja(nombre: IconName, color: u32, tamano: f32) -> Div {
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
fn grupo(p: Tokens) -> Div {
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

fn acento_dialogo(p: Tokens) -> Div {
    div()
        .mx_5()
        .mt_1()
        .h(px(3.0))
        .flex_shrink_0()
        .rounded_full()
        .bg(theme::degradado(p.primary, p.accent_pink, 1.0))
}

fn ancho_dialogo(ventana: Pixels, proporcion: f32, minimo: f32, maximo: f32) -> Pixels {
    (ventana * proporcion)
        .clamp(px(minimo), px(maximo))
        .min((ventana - px(48.0)).max(px(1.0)))
}
/// Tarjeta teñida con el color de su estado.
fn grupo_tintado(p: Tokens, color: u32, alfa: f32) -> Div {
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
fn llamada(p: Tokens, nombre: IconName, encabezado: &str, cuerpo: &str) -> Div {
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
                        .text_size(px(11.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::hex(p.primary))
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
fn alerta(p: Tokens, nombre: IconName, mensaje: &str, color: u32) -> Div {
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
fn boton(
    p: Tokens,
    id: impl Into<ElementId>,
    etiqueta: &str,
    nombre: Option<IconName>,
    estilo: Estilo,
    deshabilitado: bool,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    let (fondo, borde, color, sombra): (Background, Hsla, u32, Vec<BoxShadow>) = match estilo {
        Estilo::Primaria => (
            theme::degradado(p.primary, p.primary_end, 1.0),
            theme::hexa(p.primary, 0.85),
            p.on_accent,
            p.sombra_accion(true),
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
            p.primary,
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
        .text_color(theme::hex(if deshabilitado {
            p.text_dim
        } else {
            color
        }))
        .cursor(if deshabilitado {
            CursorStyle::Arrow
        } else {
            CursorStyle::PointingHand
        })
        .when(!deshabilitado, |b| {
            b.hover(move |s| s.bg(fondo_hover))
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if !deshabilitado {
                entidad.update(cx, |this, cx| {
                    this.accion_ajustes(accion.clone(), window, cx)
                });
            }
        })
        .children(nombre.map(|n| icono(n, color, 14.0)))
        .child(etiqueta.to_string())
}
/// Botón de icono, sin etiqueta.
fn boton_icono(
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
            entidad.update(cx, |this, cx| this.accion_ajustes(accion.clone(), window, cx))
        })
        .child(icono(nombre, p.text_muted, 15.0))
}
/// Pestaña del diálogo, con contador opcional.
fn pestana_boton(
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
            p.primary,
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
            entidad.update(cx, |this, cx| this.accion_ajustes(Accion::Pestana(pestana), window, cx))
        })
        .child(icono(nombre, color, 14.0))
        .child(etiqueta.to_string())
        .when_some(contador, |v, n| v.child(chip(n.to_string(), color)))
}
/// Preajuste de modalidad, equivalente a `.preset-btn`.
fn preajuste(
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
            p.primary,
        )
    } else {
        (
            theme::hex(p.bg_surface_elevated),
            p.borde(),
            p.text_muted,
        )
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
            entidad.update(cx, |this, cx| this.accion_ajustes(accion.clone(), window, cx))
        })
        .child(icono(nombre, color, 15.0))
        .child(etiqueta.to_string())
}
/// Enlace de texto con acción, equivalente a `.advanced-toggle-btn`.
fn enlace_texto(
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
            entidad.update(cx, |this, cx| this.accion_ajustes(accion.clone(), window, cx))
        })
        .child(texto.to_string())
}

impl PrismaApp {
    pub fn abrir_ajustes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.abrir_ajustes_en(Pestana::Apariencia, window, cx);
    }
    pub fn abrir_config_motor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.abrir_ajustes_en(Pestana::Conexion, window, cx);
    }
    fn abrir_ajustes_en(&mut self, pestana: Pestana, window: &mut Window, cx: &mut Context<Self>) {
        self.ajustes.pestana = pestana;
        self.ajustes.borrador = self.preferencias.clone();
        self.ajustes.url.update(cx, |input, cx| {
            input.set_value(self.preferencias.servidor.clone(), window, cx)
        });
        self.ajustes.token.update(cx, |input, cx| {
            input.set_value(self.token.clone(), window, cx)
        });
        self.ajustes.plantilla_nombre.update(cx, |input, cx| {
            input.set_value(self.preferencias.plantilla_nombre.clone(), window, cx)
        });
        self.ajustes.abierto = true;
        self.ajustes.error = None;
        self.ajustes.aviso = None;
        self.ajustes.avanzado = false;
        self.modal_modelos = false;
        self.modal_acerca = false;
        self.ajustes.confirma_eliminacion = None;
        self.refrescar_ajustes(cx);
        self.focus_modal.focus(window, cx);
        cx.notify();
    }
    pub fn abrir_acerca(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modal_acerca = true;
        self.ajustes.abierto = false;
        self.modal_modelos = false;
        self.focus_modal.focus(window, cx);
        cx.notify();
    }
    fn cerrar_acerca(&mut self, cx: &mut Context<Self>) {
        self.modal_acerca = false;
        self.ajustes.licencias = false;
        cx.notify();
    }
    fn refrescar_ajustes(&mut self, cx: &mut Context<Self>) {
        match servicios::modelos(&self.ajustes.directorio()) {
            Ok(modelos) => self.ajustes.modelos = modelos,
            Err(error) => self.ajustes.error = Some(error),
        }
        let dir = self
            .preferencias
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor);
        self.motor_instalado =
            dir.join("realesrgan-ncnn-vulkan.exe").is_file() && dir.join("models").is_dir();
        match servicios::modelos(&dir) {
            Ok(modelos) => {
                self.archivos_modelo = modelos;
                if models::modelo_base(self.modelo.id.as_ref()).is_none()
                    && !self
                        .archivos_modelo
                        .iter()
                        .any(|m| m.id == self.modelo.id && m.listo)
                {
                    self.modelo = models::modelo_por_defecto();
                }
            }
            Err(error) => self.ajustes.error = Some(error),
        }
        cx.notify();
    }
    fn cerrar_ajustes(&mut self, cx: &mut Context<Self>) {
        self.ajustes.abierto = false;
        self.ajustes.confirma_eliminacion = None;
        theme::aplicar(self.preferencias.tokens(), cx);
        cx.notify();
    }
    fn tarea_ajustes(
        &mut self,
        titulo: &str,
        tarea: impl Future<Output = Result<String, String>> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.procesando || self.ajustes.ocupado.is_some() {
            return;
        }
        self.ajustes.ocupado = Some(titulo.into());
        self.ajustes.aviso = None;
        self.ajustes.error = None;
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let resultado = runtime.spawn(tarea).await;
            let _ = this.update(cx, |this, cx| {
                this.ajustes.ocupado = None;
                match resultado {
                    Ok(Ok(aviso)) => this.ajustes.aviso = Some(aviso),
                    Ok(Err(error)) => this.ajustes.error = Some(error),
                    Err(error) => {
                        this.ajustes.error = Some(format!("La operación se interrumpió: {error}"))
                    }
                }
                this.refrescar_ajustes(cx);
                if !this.ajustes.abierto {
                    if let Some(error) = &this.ajustes.error {
                        this.error = Some(error.clone());
                    }
                }
            });
        })
        .detach();
        cx.notify();
    }
    fn accion_ajustes(
        &mut self,
        accion: Accion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        match accion {
            Accion::Pestana(pestana) => {
                self.ajustes.pestana = pestana;
                self.ajustes.confirma_eliminacion = None;
            }
            Accion::Modo(modo) if !bloqueado => {
                self.ajustes.borrador.modo = modo;
                // El preajuste propone una dirección coherente con la modalidad,
                // como hacía la interfaz anterior.
                let actual = self.ajustes.url.read(cx).value().to_string();
                let destino = match modo {
                    Modo::Local => "http://localhost:8085".to_string(),
                    Modo::Remoto => {
                        if actual.starts_with("http://localhost") || actual.starts_with("http://127.0.0.1")
                        {
                            "http://192.168.1.100:8085".to_string()
                        } else {
                            actual
                        }
                    }
                };
                self.ajustes.url.update(cx, |input, cx| {
                    input.set_value(destino, window, cx)
                });
            }
            Accion::Tema(id) => {
                self.ajustes.borrador.tema = id.into();
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
            }
            Accion::ModoColor(modo_color) => {
                self.ajustes.borrador.modo_color = modo_color;
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
            }
            Accion::Efectos => {
                self.ajustes.borrador.efectos = !self.ajustes.borrador.efectos;
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
            }
            Accion::Avanzado => {
                self.ajustes.avanzado = !self.ajustes.avanzado;
            }
            Accion::ElegirMotor if !bloqueado => {
                match dialogo::elegir_carpeta("Directorio del motor NCNN Vulkan") {
                    Ok(Some(dir)) => {
                        self.ajustes.borrador.directorio_motor = Some(dir);
                        self.refrescar_ajustes(cx);
                    }
                    Ok(None) => {}
                    Err(error) => self.ajustes.error = Some(error),
                }
            }
            Accion::MotorPredeterminado if !bloqueado => {
                self.ajustes.borrador.directorio_motor = None;
                self.refrescar_ajustes(cx);
            }
            Accion::AbrirModelos => {
                if let Err(error) =
                    servicios::abrir_carpeta(&self.ajustes.directorio().join("models"))
                {
                    self.ajustes.error = Some(error);
                }
            }
            Accion::Refrescar => self.refrescar_ajustes(cx),
            Accion::InstalarMotor if !bloqueado => {
                let dir = self.ajustes.directorio();
                self.tarea_ajustes(
                    "Instalando el motor…",
                    async move { servicios::instalar_motor(&dir).await },
                    cx,
                );
            }
            Accion::Descargar(id) if !bloqueado => {
                let dir = self.ajustes.directorio();
                self.tarea_ajustes(
                    "Descargando el modelo…",
                    async move { servicios::descargar_modelo(&dir, &id).await },
                    cx,
                );
            }
            Accion::Importar if !bloqueado => {
                if let Some(archivo) = dialogo::elegir_archivo(
                    "Importar modelo NCNN",
                    Some(("Modelo NCNN (.param y .bin)", &["param", "bin"])),
                ) {
                    let dir = self.ajustes.directorio();
                    self.tarea_ajustes(
                        "Importando modelo…",
                        async move {
                            tokio::task::spawn_blocking(move || servicios::importar(&dir, &archivo))
                                .await
                                .map_err(|e| e.to_string())?
                                .map(|id| format!("Modelo «{id}» importado."))
                        },
                        cx,
                    );
                }
            }
            Accion::PedirEliminar(id) if !bloqueado => {
                self.ajustes.confirma_eliminacion = Some(id);
            }
            Accion::CancelarEliminar => self.ajustes.confirma_eliminacion = None,
            Accion::Eliminar(id) if !bloqueado => {
                if self.ajustes.confirma_eliminacion.as_deref() != Some(id.as_str()) {
                    return;
                }
                let dir = self.ajustes.directorio();
                self.ajustes.confirma_eliminacion = None;
                self.tarea_ajustes(
                    "Eliminando modelo…",
                    async move {
                        tokio::task::spawn_blocking(move || servicios::eliminar(&dir, &id))
                            .await
                            .map_err(|e| e.to_string())??;
                        Ok("Modelo eliminado del catálogo local.".into())
                    },
                    cx,
                );
            }
            Accion::Probar if !bloqueado => {
                let url = self.ajustes.url.read(cx).value().to_string();
                self.ajustes.error = None;
                self.ajustes.aviso = None;
                self.ajustes.salud = None;
                match config::normalizar_servidor(&url) {
                    Err(error) => self.ajustes.error = Some(error),
                    Ok(url) => {
                        self.ajustes.ocupado = Some("Comprobando el servidor…".into());
                        let runtime = self.runtime.clone();
                        cx.spawn(async move |this, cx| {
                            let destino = url.clone();
                            let resultado = runtime
                                .spawn(async move { servicios::comprobar_servidor(&destino).await })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.ajustes.ocupado = None;
                                match resultado {
                                    Ok(Ok(salud)) => this.ajustes.salud = Some((url, salud)),
                                    Ok(Err(error)) => this.ajustes.error = Some(error),
                                    Err(_) => {
                                        this.ajustes.error =
                                            Some("La comprobación se interrumpió.".into())
                                    }
                                }
                                if !this.ajustes.abierto {
                                    if let Some(error) = &this.ajustes.error {
                                        this.error = Some(error.clone());
                                    }
                                }
                                cx.notify();
                            });
                        })
                        .detach();
                    }
                }
            }
            Accion::RestablecerNombre if !bloqueado => {
                self.ajustes.plantilla_nombre.update(cx, |input, cx| {
                    input.set_value(config::PLANTILLA_NOMBRE_PREDETERMINADA, window, cx)
                });
            }
            Accion::Guardar if !bloqueado => {
                let mut opciones = self.ajustes.borrador.clone();
                opciones.servidor = self.ajustes.url.read(cx).value().to_string();
                opciones.plantilla_nombre = self.ajustes.plantilla_nombre.read(cx).value().to_string();
                let token = self.ajustes.token.read(cx).value().to_string();
                let resultado = opciones.validar().and_then(|_| {
                    config::guardar_token(&token)?;
                    if let Err(error) = config::guardar(&opciones) {
                        let _ = config::guardar_token(&self.token);
                        return Err(error);
                    }
                    Ok(())
                });
                match resultado {
                    Ok(()) => {
                        self.preferencias = opciones;
                        self.token = token;
                        self.refrescar_ajustes(cx);
                        self.cerrar_ajustes(cx);
                    }
                    Err(error) => self.ajustes.error = Some(error),
                }
            }
            Accion::Cerrar => self.cerrar_ajustes(cx),
            Accion::CerrarAcerca => self.cerrar_acerca(cx),
            Accion::Enlace(url) => cx.open_url(url),
            Accion::Licencias => self.ajustes.licencias = !self.ajustes.licencias,
            _ => {}
        }
        cx.notify();
    }

    /// Diálogo de ajustes, equivalente a `components/SettingsModal.tsx`.
    pub fn modal_ajustes(
        &mut self,
        entidad: &Entity<Self>,
        window: &mut Window,
        cx: &App,
    ) -> Stateful<Div> {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let fondo = entidad.clone();
        let escape = entidad.clone();
        let ancho = ancho_dialogo(window.viewport_size().width, 0.60, 720.0, 940.0);
        let cuerpo = match self.ajustes.pestana {
            Pestana::Conexion => self.ajustes_conexion(entidad),
            Pestana::Apariencia => self.ajustes_apariencia(entidad, cx),
            Pestana::Modelos => self.ajustes_modelos(entidad, ancho),
        };
        let total_modelos = models::MODELOS_BASE.len() + models::MODELOS_COMUNIDAD.len();
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::hexa(p.shadow, 0.78))
            .id("ajustes-fondo")
            .on_click(move |_, _, cx| fondo.update(cx, |this, cx| this.cerrar_ajustes(cx)))
            .child(
                div()
                    .id("ajustes-dialogo")
                    .flex()
                    .flex_col()
                    .w(ancho)
                    .max_h((window.viewport_size().height * 0.9).max(px(120.0)))
                    .rounded(px(theme::RADIUS_LG))
                    .border_1()
                    .border_color(p.borde())
                    .bg(theme::hex(p.bg_modal))
                    .shadow(p.sombra_modal())
                    .overflow_hidden()
                    .track_focus(&self.focus_modal)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(move |evento, _, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| this.cerrar_ajustes(cx));
                            cx.stop_propagation();
                        }
                    })
                    .child(acento_dialogo(p))
                    // Cabecera.
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_5()
                            .py_4()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_3()
                                    .child(burbuja(IconName::Cpu, p.primary, 34.0))
                                    .child(titulo(p, "Ajustes")),
                            )
                            .child(boton_icono(
                                p,
                                "ajustes-cerrar",
                                IconName::X,
                                "Cerrar",
                                Accion::Cerrar,
                                entidad,
                            )),
                    )
                    // Barra de pestañas.
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .px_5()
                            .pb_3()
                            .flex_shrink_0()
                            .children(PESTANAS.iter().map(|(pestana, etiqueta, nombre)| {
                                pestana_boton(
                                    p,
                                    *nombre,
                                    etiqueta,
                                    if *pestana == Pestana::Modelos {
                                        Some(total_modelos)
                                    } else {
                                        None
                                    },
                                    self.ajustes.pestana == *pestana,
                                    *pestana,
                                    entidad,
                                )
                            })),
                    )
                    // Contenido con desplazamiento propio.
                    .child(
                        div()
                            .id("ajustes-contenido")
                            .flex()
                            .flex_col()
                            .gap_4()
                            .flex_1()
                            .min_h_0()
                            .px_5()
                            .pb_5()
                            .overflow_y_scrollbar()
                            .children(self.ajustes.ocupado.iter().map(|aviso| {
                                alerta(p, IconName::Loader, aviso, p.info)
                            }))
                            .children(self.ajustes.error.iter().map(|error| {
                                alerta(p, IconName::TriangleAlert, error, p.accent_rose)
                            }))
                            .children(self.ajustes.aviso.iter().map(|aviso| {
                                alerta(p, IconName::CircleCheck, aviso, p.accent_emerald)
                            }))
                            .child(cuerpo),
                    )
                    // Pie con las acciones del diálogo.
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .gap_2()
                            .px_5()
                            .py_4()
                            .border_t_1()
                            .border_color(p.borde())
                            .flex_shrink_0()
                            .child(boton(
                                p,
                                "ajustes-cancelar",
                                "Cancelar",
                                None,
                                Estilo::Secundaria,
                                false,
                                Accion::Cerrar,
                                entidad,
                            ))
                            .child(boton(
                                p,
                                "ajustes-guardar",
                                "Guardar cambios",
                                None,
                                Estilo::Primaria,
                                bloqueado,
                                Accion::Guardar,
                                entidad,
                            )),
                    ),
            )
    }

    /// Pestaña de configuración: modalidad de operación y motor local.
    fn ajustes_conexion(&self, entidad: &Entity<Self>) -> Div {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let remoto = self.ajustes.borrador.modo == Modo::Remoto;
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(llamada(
                p,
                IconName::Sparkles,
                "Modos de Inferencia (GPU Local vs Servidor Dedicado)",
                "Prisma Upscaler procesa imágenes de forma 100% nativa en esta PC con aceleración GPU Vulkan, o puede delegar la inferencia a un servidor Linux / VPS dedicado.",
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(p, IconName::Server, "Modalidad de Operación"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(preajuste(
                                p,
                                "modo-local",
                                IconName::Monitor,
                                "Esta PC (GPU local)",
                                !remoto,
                                Accion::Modo(Modo::Local),
                                entidad,
                            ))
                            .child(preajuste(
                                p,
                                "modo-remoto",
                                IconName::Globe,
                                "Servidor Remoto / VPS",
                                remoto,
                                Accion::Modo(Modo::Remoto),
                                entidad,
                            )),
                    ),
            )
            .when_else(
                remoto,
                |vista| vista.child(self.tarjeta_remota(p, bloqueado, entidad)),
                |vista| vista.child(self.tarjeta_motor(p, bloqueado, entidad)),
            )
    }

    /// Tarjeta del motor local, equivalente a `.local-engine-card`.
    fn tarjeta_motor(&self, p: Tokens, bloqueado: bool, entidad: &Entity<Self>) -> Div {
        let dir = self.ajustes.directorio();
        let instalado =
            dir.join("realesrgan-ncnn-vulkan.exe").is_file() && dir.join("models").is_dir();
        let color = if instalado {
            p.accent_emerald
        } else {
            p.accent_amber
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .p_4()
            .rounded(px(theme::RADIUS_MD))
            .border_1()
            .border_color(theme::hexa(color, 0.32))
            .bg(theme::tinte(p.bg_surface, color, 0.05))
            .child(texto(
                p,
                "NIS y AMD FSR 1 están integrados y no requieren descargar modelos. Su disponibilidad depende de la GPU y del controlador.",
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(burbuja(IconName::Cpu, color, 32.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(sub_titulo(p, "Motor NCNN Vulkan Local"))
                                    .child(texto_dim(
                                        p,
                                        if instalado {
                                            "Listo para inferencia directa por GPU en esta PC"
                                        } else {
                                            "Opcional para modelos neuronales — descarga inicial (~25 MB)"
                                        },
                                    )),
                            ),
                    )
                    .child(chip_icono(
                        if instalado {
                            IconName::Check
                        } else {
                            IconName::TriangleAlert
                        },
                        if instalado { "Instalado" } else { "No instalado" },
                        color,
                    )),
            )
            .when(instalado, |vista| {
                vista.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(etiqueta(p, IconName::FolderOpen, "Directorio del Motor:"))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .rounded(px(5.0))
                                        .bg(theme::hex(p.bg_surface_elevated))
                                        .border_1()
                                        .border_color(p.borde())
                                        .px_2()
                                        .py_1()
                                        .font_family("Consolas".to_string())
                                        .text_size(px(11.0))
                                        .text_color(theme::hex(p.text_muted))
                                        .child(dir.to_string_lossy().into_owned()),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap_2()
                                        .child(chip("GPU Vulkan", p.info))
                                        .child(chip("Inferencia Nativa", p.accent_emerald))
                                        .child(chip(format!("v{VERSION_APP}"), p.text_dim)),
                                )
                                .child(boton(
                                    p,
                                    "motor-reinstalar",
                                    "Actualizar / Reinstalar",
                                    Some(IconName::RefreshCw),
                                    Estilo::Secundaria,
                                    bloqueado,
                                    Accion::InstalarMotor,
                                    entidad,
                                )),
                        ),
                )
            })
            .when(!instalado, |vista| {
                vista
                    .child(texto(
                        p,
                        "Descarga en 1 clic el motor oficial Real-ESRGAN NCNN Vulkan y sus modelos neuronales. No necesitas abrir terminales, compilar código ni ejecutar servidores manualmente.",
                    ))
                    .child(boton(
                        p,
                        "motor-instalar",
                        "Descargar e Instalar Motor Local (1 clic)",
                        Some(IconName::Download),
                        Estilo::Primaria,
                        bloqueado,
                        Accion::InstalarMotor,
                        entidad,
                    ))
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(enlace_texto(
                        p,
                        "motor-avanzado",
                        if self.ajustes.avanzado {
                            "▾ Ocultar opciones de daemon local"
                        } else {
                            "▸ Opciones de daemon local (puerto 8085)"
                        },
                        Accion::Avanzado,
                        entidad,
                    )),
            )
            .when(self.ajustes.avanzado, |vista| {
                vista.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .w_full()
                        .p_3()
                        .rounded(px(theme::RADIUS_SM))
                        .border_1()
                        .border_color(p.borde())
                        .bg(theme::hex(p.bg_base))
                        .child(etiqueta(p, IconName::Server, "Dirección del daemon local"))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap_2()
                                .child(
                                    Input::new(&self.ajustes.url)
                                        .disabled(bloqueado)
                                        .flex_1(),
                                )
                                .child(boton(
                                    p,
                                    "probar-local",
                                    "Probar",
                                    Some(IconName::RefreshCw),
                                    Estilo::Secundaria,
                                    bloqueado,
                                    Accion::Probar,
                                    entidad,
                                )),
                        ),
                )
            })
    }

    /// Tarjeta de conexión al servidor remoto.
    fn tarjeta_remota(&self, p: Tokens, bloqueado: bool, entidad: &Entity<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(
                        p,
                        IconName::Server,
                        "Dirección del Microservicio Axum",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(
                                Input::new(&self.ajustes.url)
                                    .disabled(bloqueado)
                                    .flex_1(),
                            )
                            .child(boton(
                                p,
                                "probar-remoto",
                                "Probar",
                                Some(IconName::RefreshCw),
                                Estilo::Secundaria,
                                bloqueado,
                                Accion::Probar,
                                entidad,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(p, IconName::Key, "Token de Autenticación (Bearer)"))
                    .child(
                        Input::new(&self.ajustes.token)
                            .mask_toggle()
                            .disabled(bloqueado)
                            .w_full(),
                    ),
            )
            .child(self.tarjeta_estado(p))
    }

    /// Estado de la conexión al servidor remoto.
    fn tarjeta_estado(&self, p: Tokens) -> Div {
        let salud = self.ajustes.salud.as_ref().map(|(_, salud)| salud);
        let listo = salud.is_some_and(|salud| salud.status == "ready");
        let color = if listo {
            p.accent_emerald
        } else {
            p.accent_amber
        };
        div()
            .flex()
            .flex_col()
            .gap_3()
            .w_full()
            .p_4()
            .rounded(px(theme::RADIUS_MD))
            .border_1()
            .border_color(theme::hexa(color, 0.30))
            .bg(theme::hex(p.bg_surface))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(10.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(theme::hex(color))
                            .shadow(p.resplandor(color, 0.45, 10.0)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(sub_titulo(
                                p,
                                if listo {
                                    "Servidor Remoto Conectado"
                                } else {
                                    "Servidor remoto no responde"
                                },
                            ))
                            .child(texto_dim(
                                p,
                                if listo {
                                    "Listo para inferencia acelerada"
                                } else {
                                    "Verifica la IP y el puerto 8085 en el firewall del servidor Linux o VPS."
                                },
                            )),
                    ),
            )
            .when(!listo, |vista| {
                vista.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(theme::RADIUS_SM))
                        .bg(theme::hexa(p.accent_amber, 0.10))
                        .border_1()
                        .border_color(theme::hexa(p.accent_amber, 0.26))
                        .child(icono(IconName::Lightbulb, p.accent_amber, 14.0))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(11.5))
                                .text_color(theme::hex(p.text_muted))
                                .child("Consulta la guía de despliegue remoto para configurar el daemon en tu servidor."),
                        ),
                )
            })
            .when_some(salud.cloned(), |vista, salud| {
                vista.child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(metrica(
                            p,
                            "Hardware",
                            match salud.gpu_id {
                                Some(gpu) => format!("GPU {gpu}"),
                                None => "Remoto".to_string(),
                            },
                            p.info,
                        ))
                        .child(metrica(
                            p,
                            "Motor NCNN",
                            if salud.engine_ready && salud.models_ready {
                                "Activo"
                            } else {
                                "No disponible"
                            },
                            if salud.engine_ready {
                                p.accent_emerald
                            } else {
                                p.text_dim
                            },
                        ))
                        .child(metrica(p, "Inferencia", "Remota", p.accent_emerald))
                        .child(metrica(p, "Versión", format!("v{}", salud.version), p.text_dim)),
                )
            })
    }

    fn ajustes_apariencia(&self, entidad: &Entity<Self>, cx: &App) -> Div {
        let p = self.ajustes.borrador.tokens();
        let familia_actual = theme::normalizar_familia(&self.ajustes.borrador.tema);
        let modo_actual = self.ajustes.borrador.modo_color;
        let usar_claro = matches!(modo_actual, theme::ModoColor::Claro)
            || (matches!(modo_actual, theme::ModoColor::Automatico) && !theme::sistema_oscuro());
        let efectos = self.ajustes.borrador.efectos;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(p, IconName::Palette, "Tema"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .children(theme::FAMILIAS.iter().map(|familia| {
                                let seleccionado = familia_actual == familia.id;
                                let variante = if usar_claro { familia.claro } else { familia.oscuro };
                                let colores = variante.tokens;
                                let entidad = entidad.clone();

                                div()
                                    .id(format!("preferencia-tema-{}", familia.id))
                                    .flex()
                                    .flex_col()
                                    .flex_grow(1.0)
                                    .flex_basis(px(230.0))
                                    .gap_2()
                                    .p_3()
                                    .rounded(px(theme::RADIUS_MD))
                                    .border_1()
                                    .border_color(if seleccionado {
                                        theme::hex(p.primary)
                                    } else {
                                        p.borde()
                                    })
                                    .bg(if seleccionado {
                                        theme::tinte(p.bg_surface, p.primary, 0.1)
                                    } else {
                                        theme::hex(p.bg_surface)
                                    })
                                    .cursor(CursorStyle::PointingHand)
                                    .hover(move |s| s.bg(theme::hex(p.bg_surface_hover)))
                                    .on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        entidad.update(cx, |this, cx| {
                                            this.accion_ajustes(Accion::Tema(familia.id), window, cx)
                                        });
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(sub_titulo(p, familia.nombre))
                                            .when(seleccionado, |fila| {
                                                fila.child(icono(IconName::Check, p.primary, 16.0))
                                            }),
                                    )
                                    .child(
                                        div().flex().gap_1().children(
                                            [
                                                colores.bg_base,
                                                colores.bg_surface_elevated,
                                                colores.primary,
                                                colores.accent_cyan,
                                                colores.accent_pink,
                                                colores.accent_emerald,
                                            ]
                                            .into_iter()
                                            .map(|tono| {
                                                div()
                                                    .size(px(16.0))
                                                    .rounded(px(4.0))
                                                    .border_1()
                                                    .border_color(p.borde())
                                                    .bg(theme::hex(tono))
                                            }),
                                        ),
                                    )
                            })),
                    ),
            )
            .child(
                grupo(p)
                    .p_3()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_grow(1.0)
                            .gap_2()
                            .child(etiqueta(p, IconName::SlidersHorizontal, "Modo de color"))
                            .child(
                                div().flex().flex_wrap().gap_2().children(
                                    [
                                        (theme::ModoColor::Automatico, "modo-auto", "Automático", IconName::Monitor),
                                        (theme::ModoColor::Claro, "modo-claro", "Claro", IconName::Sun),
                                        (theme::ModoColor::Oscuro, "modo-oscuro", "Oscuro", IconName::Moon),
                                    ]
                                    .into_iter()
                                    .map(|(modo, id, nombre, icono)| {
                                        boton(
                                            p,
                                            id,
                                            nombre,
                                            Some(icono),
                                            if modo_actual == modo {
                                                Estilo::Activo
                                            } else {
                                                Estilo::Secundaria
                                            },
                                            false,
                                            Accion::ModoColor(modo),
                                            entidad,
                                        )
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(etiqueta(p, IconName::Sparkles, "Efectos suaves"))
                            .child(boton(
                                p,
                                "efectos",
                                if efectos { "Activados" } else { "Desactivados" },
                                None,
                                if efectos { Estilo::Activo } else { Estilo::Secundaria },
                                false,
                                Accion::Efectos,
                                entidad,
                            )),
                    ),
            )
            .child(self.ajuste_nombre_archivos(p, entidad, cx))
    }

    fn ajuste_nombre_archivos(&self, p: Tokens, entidad: &Entity<Self>, cx: &App) -> Div {
        let plantilla = self.ajustes.plantilla_nombre.read(cx).value();
        let marcadores = plantilla.to_ascii_lowercase();
        let ejemplo = engine::nombre_salida(
            std::path::Path::new("foto.jpg"),
            self.modelo.id.as_ref(),
            self.escala,
            plantilla.as_ref(),
        );
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let altura_control = px(28.0);
        grupo(p)
            .p_3()
            .gap_2()
            .child(sub_titulo(p, "Nombre de los archivos reescalados"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Input::new(&self.ajustes.plantilla_nombre)
                            .disabled(bloqueado)
                            .h(altura_control)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(
                        boton(
                            p,
                            "restablecer-nombre",
                            "Restablecer",
                            None,
                            Estilo::Secundaria,
                            bloqueado || plantilla.as_ref() == config::PLANTILLA_NOMBRE_PREDETERMINADA,
                            Accion::RestablecerNombre,
                            entidad,
                        )
                        .h(altura_control)
                        .py_0(),
                    ),
            )
            .child(texto_dim(
                p,
                "{nombre} sin extensión · {escala} factor de escala · {modelo} modelo usado",
            ))
            .child(texto(p, format!("Ejemplo · {ejemplo}")).truncate())
            .when(
                !marcadores.trim().is_empty()
                    && (!marcadores.contains("{nombre}") || !marcadores.contains("{escala}")),
                |grupo| {
                    grupo.child(texto_dim(
                        p,
                        "Incluye {nombre} y {escala} para distinguir imágenes y escalas.",
                    ))
                },
            )
    }

    /// Pestaña de modelos: catálogo, descargas e importación.
    fn ajustes_modelos(&self, entidad: &Entity<Self>, ancho_dialogo: Pixels) -> Div {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let dir = self.ajustes.directorio();
        let mut tarjetas = Vec::new();

        // Motores y modelos base de la aplicación.
        for modelo in models::MODELOS_BASE.iter().filter(|m| m.motor.is_none()) {
            let listo = self
                .ajustes
                .modelos
                .iter()
                .any(|m| m.id == modelo.id && m.listo);
            let color = modelo.categoria.color(p);
            let mut tarjeta = modelo_tarjeta(p, modelo.nombre.as_ref(), modelo.id.as_ref(), modelo.descripcion.as_ref(), modelo.categoria.etiqueta(), color, modelo.categoria.icono());
            tarjeta = tarjeta.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(texto_dim(
                        p,
                        format!(
                            "{} · {}",
                            if listo {
                                "Instalado · NCNN Vulkan"
                            } else {
                                "No instalado"
                            },
                            modelo
                                .escalas
                                .iter()
                                .map(|e| format!("{e}x"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    ))
                    .child(if listo {
                        chip_icono(IconName::Check, "Instalado", p.accent_emerald)
                            .into_any_element()
                    } else if servicios::descargable(modelo.id.as_ref()) {
                        boton(
                            p,
                            format!("descargar-{}", modelo.id),
                            "Descargar",
                            Some(IconName::Download),
                            Estilo::Primaria,
                            bloqueado,
                            Accion::Descargar(modelo.id.to_string()),
                            entidad,
                        )
                        .into_any_element()
                    } else {
                        chip("Requiere importación", p.text_dim).into_any_element()
                    }),
            );
            tarjetas.push(tarjeta);
        }

        // Modelos opcionales de la comunidad.
        for modelo in models::MODELOS_COMUNIDAD {
            let presente = self.ajustes.modelos.iter().find(|m| m.id == modelo.id);
            let listo = presente.is_some_and(|m| m.listo);
            let color = modelo.categoria.color(p);
            let mut tarjeta = modelo_tarjeta(
                p,
                modelo.nombre,
                modelo.id,
                modelo.descripcion,
                modelo.origen,
                color,
                modelo.categoria.icono(),
            );
            tarjeta = tarjeta.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(boton(
                        p,
                        format!("origen-{}", modelo.id),
                        modelo.origen,
                        Some(IconName::ExternalLink),
                        Estilo::Fantasma,
                        false,
                        Accion::Enlace(if modelo.origen == "OpenModelDB" {
                            OPENMODELDB
                        } else {
                            HUGGINGFACE
                        }),
                        entidad,
                    ))
                    .child(if listo {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(chip_icono(
                                IconName::Check,
                                "Instalado",
                                p.accent_emerald,
                            ))
                            .child(self.control_eliminar(p, modelo.id, bloqueado, entidad))
                            .into_any_element()
                    } else if servicios::descargable(modelo.id) {
                        boton(
                            p,
                            format!("descargar-{}", modelo.id),
                            &format!("Descargar ({} MB)", modelo.tamano_mb),
                            Some(IconName::Download),
                            Estilo::Primaria,
                            bloqueado,
                            Accion::Descargar(modelo.id.into()),
                            entidad,
                        )
                        .into_any_element()
                    } else {
                        chip("Requiere importación", p.text_dim).into_any_element()
                    }),
            );
            tarjetas.push(tarjeta);
        }

        // Modelos importados por el usuario.
        for modelo in self
            .ajustes
            .modelos
            .iter()
            .filter(|m| !m.protegido && !models::MODELOS_COMUNIDAD.iter().any(|c| c.id == m.id))
        {
            tarjetas.push(
                modelo_tarjeta(
                    p,
                    &modelo.id,
                    &modelo.id,
                    "Modelo importado en el catálogo local.",
                    "Personalizado",
                    p.accent_purple,
                    IconName::Layers,
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(texto_dim(
                            p,
                            if modelo.listo {
                                "Modelo importado · NCNN Vulkan"
                            } else {
                                "Modelo incompleto: falta .param o .bin"
                            },
                        ))
                        .child(self.control_eliminar(p, &modelo.id, bloqueado, entidad)),
                ),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            // Herramientas de la carpeta de modelos.
            .child(
                grupo(p)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(etiqueta(
                                        p,
                                        IconName::FolderOpen,
                                        "Carpeta local de modelos neuronales:",
                                    ))
                                    .child(
                                        div()
                                            .font_family("Consolas".to_string())
                                            .text_size(px(11.0))
                                            .text_color(theme::hex(p.text_muted))
                                            .truncate()
                                            .child(dir.join("models").to_string_lossy().into_owned()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .child(boton(
                                        p,
                                        "modelos-carpeta",
                                        "Abrir carpeta",
                                        Some(IconName::FolderOpen),
                                        Estilo::Primaria,
                                        false,
                                        Accion::AbrirModelos,
                                        entidad,
                                    ))
                                    .child(boton(
                                        p,
                                        "modelos-importar",
                                        "Importar modelo…",
                                        Some(IconName::Upload),
                                        Estilo::Secundaria,
                                        bloqueado,
                                        Accion::Importar,
                                        entidad,
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                texto_dim(
                                    p,
                                    "NIS y AMD FSR 1 están integrados. Para importar un modelo NCNN, coloca juntos sus archivos .param y .bin.",
                                )
                                .flex_1()
                                .min_w_0(),
                            )
                            .child(
                                boton(
                                    p,
                                    "modelos-refrescar",
                                    "Actualizar catálogo",
                                    Some(IconName::RefreshCw),
                                    Estilo::Fantasma,
                                    bloqueado,
                                    Accion::Refrescar,
                                    entidad,
                                )
                                .flex_shrink_0(),
                            ),
                    ),
            )
            // Repositorios de la comunidad.
            .child(
                grupo(p)
                    .child(etiqueta(
                        p,
                        IconName::Globe,
                        "Descarga de Modelos de la Comunidad",
                    ))
                    .child(texto(
                        p,
                        "Puedes descargar nuevos modelos pre-entrenados y arrastrarlos o pegarlos directamente en la carpeta de modelos.",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(repositorio(
                                p,
                                IconName::Sparkles,
                                "OpenModelDB",
                                "Catálogo global (ESRGAN, Compact, DAT, Anime)",
                                p.accent_amber,
                                OPENMODELDB,
                                entidad,
                            ))
                            .child(repositorio(
                                p,
                                IconName::Layers,
                                "Hugging Face",
                                "Modelos y arquitecturas avanzadas",
                                p.primary,
                                HUGGINGFACE,
                                entidad,
                            )),
                    ),
            )
            // Catálogo.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(icono(IconName::Layers, p.primary, 15.0))
                            .child(sub_titulo(
                                p,
                                format!(
                                    "Motores y modelos base ({})",
                                    models::MODELOS_BASE.len() + models::MODELOS_COMUNIDAD.len()
                                ),
                            )),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(if ancho_dialogo >= px(620.0) { 2 } else { 1 })
                            .gap_3()
                            .children(tarjetas),
                    ),
            )
    }

    /// Diálogo flotante independiente «Acerca de».
    pub fn modal_acerca(&mut self, entidad: &Entity<Self>, window: &mut Window) -> Stateful<Div> {
        let p = self.tokens();
        let fondo = entidad.clone();
        let escape = entidad.clone();
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::hexa(p.shadow, 0.78))
            .id("acerca-fondo")
            .on_click(move |_, _, cx| fondo.update(cx, |this, cx| this.cerrar_acerca(cx)))
            .child(
                div()
                    .id("acerca-dialogo")
                    .flex()
                    .flex_col()
                    .w(ancho_dialogo(window.viewport_size().width, 0.50, 600.0, 720.0))
                    .max_h((window.viewport_size().height - px(48.0)).max(px(1.0)))
                    .rounded(px(theme::RADIUS_LG))
                    .border_1()
                    .border_color(p.borde())
                    .bg(theme::hex(p.bg_modal))
                    .shadow(p.sombra_modal())
                    .overflow_hidden()
                    .track_focus(&self.focus_modal)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(move |evento, _, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| this.cerrar_acerca(cx));
                            cx.stop_propagation();
                        }
                    })
                    .child(acento_dialogo(p))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_5()
                            .py_4()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .min_w_0()
                                    .gap_3()
                                    .child(burbuja(IconName::Info, p.primary, 34.0).flex_shrink_0())
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_1()
                                            .child(titulo(p, "Acerca de Prisma Upscaler"))
                                            .child(texto_dim(
                                                p,
                                                "Información del producto, licencia y canales oficiales",
                                            )),
                                    ),
                            )
                            .child(
                                boton_icono(
                                    p,
                                    "acerca-cerrar",
                                    IconName::X,
                                    "Cerrar",
                                    Accion::CerrarAcerca,
                                    entidad,
                                )
                                .flex_shrink_0(),
                            ),
                    )
                    .child(
                        div()
                            .id("acerca-contenido")
                            .flex()
                            .flex_col()
                            .gap_4()
                            .flex_1()
                            .min_h_0()
                            .px_5()
                            .pb_5()
                            .overflow_y_scrollbar()
                            .child(self.ajustes_acerca(entidad)),
                    ),
            )
    }

    /// Contenido de «Acerca de»: datos del producto y canales de apoyo.
    fn ajustes_acerca(&self, entidad: &Entity<Self>) -> Div {
        let p = self.tokens();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                grupo(p)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_4()
                            .child(
                                img("branding/prisma-upscaler.png")
                                    .size(px(52.0))
                                    .flex_shrink_0()
                                    .rounded(px(theme::RADIUS_MD)),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .gap_2()
                                    .child(titulo(p, "Prisma Upscaler Desktop"))
                                    .child(texto(
                                        p,
                                        "Escalado espacial y neuronal para arte digital, anime y fotografía con aceleración por GPU.",
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .gap_2()
                                            .child(chip(format!("v{VERSION_APP}"), p.primary))
                                            .child(chip("Windows 64-bit", p.info))
                                            .child(chip("Licencia MIT", p.accent_emerald))
                                            .child(chip("biglexj © 2026", p.text_dim)),
                                    ),
                            ),
                    ),
            )
            .child(
                grupo(p)
                    .child(etiqueta(
                        p,
                        IconName::Heart,
                        "Apoyo Oficial & Canales de la Comunidad",
                    ))
                    .child(texto(
                        p,
                        "Prisma Upscaler es un proyecto de código abierto desarrollado con dedicación por biglexj. Si la aplicación te resulta útil, puedes apoyar el desarrollo continuo.",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(apoyo(
                                p,
                                IconName::Heart,
                                "Donaciones Oficiales",
                                "Yape, Plin y transferencias directas",
                                p.accent_pink,
                                DONACIONES,
                                entidad,
                            ))
                            .child(apoyo(
                                p,
                                IconName::Coffee,
                                "Buy Me a Coffee",
                                "Apoyo para café y servidores",
                                p.accent_amber,
                                CAFE,
                                entidad,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(boton(
                                p,
                                "enlace-sitio",
                                "biglexj.com",
                                Some(IconName::Globe),
                                Estilo::Secundaria,
                                false,
                                Accion::Enlace(SITIO),
                                entidad,
                            ))
                            .child(boton(
                                p,
                                "enlace-github",
                                "@biglexj",
                                Some(IconName::Github),
                                Estilo::Secundaria,
                                false,
                                Accion::Enlace(GITHUB),
                                entidad,
                            ))
                            .child(boton(
                                p,
                                "enlace-repositorio",
                                "Repositorio",
                                Some(IconName::ExternalLink),
                                Estilo::Secundaria,
                                false,
                                Accion::Enlace(REPOSITORIO),
                                entidad,
                            ))
                            .child(boton(
                                p,
                                "enlace-guia",
                                "Guía de despliegue remoto",
                                Some(IconName::BookOpen),
                                Estilo::Fantasma,
                                false,
                                Accion::Enlace(GUIA_REMOTA),
                                entidad,
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(boton(
                        p,
                        "licencias",
                        if self.ajustes.licencias {
                            "Ocultar licencias de terceros"
                        } else {
                            "Licencias y componentes de terceros"
                        },
                        Some(IconName::ShieldCheck),
                        Estilo::Fantasma,
                        false,
                        Accion::Licencias,
                        entidad,
                    ))
                    .when(self.ajustes.licencias, |vista| {
                        vista.child(
                            div()
                                .w_full()
                                .p_3()
                                .rounded(px(theme::RADIUS_SM))
                                .border_1()
                                .border_color(p.borde())
                                .bg(theme::hex(p.bg_base))
                                .text_size(px(11.0))
                                .text_color(theme::hex(p.text_muted))
                                .child(include_str!("../../THIRD_PARTY_NOTICES.md")),
                        )
                    }),
            )
    }

    /// Confirmación de eliminación de un modelo local.
    fn control_eliminar(
        &self,
        p: Tokens,
        id: &str,
        bloqueado: bool,
        entidad: &Entity<Self>,
    ) -> AnyElement {
        if self.ajustes.confirma_eliminacion.as_deref() == Some(id) {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(texto(p, "¿Eliminar los archivos locales de este modelo?"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(boton(
                            p,
                            format!("cancelar-{id}"),
                            "Cancelar",
                            None,
                            Estilo::Fantasma,
                            bloqueado,
                            Accion::CancelarEliminar,
                            entidad,
                        ))
                        .child(boton(
                            p,
                            format!("confirmar-{id}"),
                            "Eliminar archivos",
                            Some(IconName::Trash),
                            Estilo::Secundaria,
                            bloqueado,
                            Accion::Eliminar(id.into()),
                            entidad,
                        )),
                )
                .into_any_element()
        } else {
            boton(
                p,
                format!("eliminar-{id}"),
                "Eliminar",
                Some(IconName::Trash),
                Estilo::Fantasma,
                bloqueado,
                Accion::PedirEliminar(id.into()),
                entidad,
            )
            .into_any_element()
        }
    }
}

/// Métrica del panel de estado del servidor remoto.
fn metrica(p: Tokens, etiqueta: &str, valor: impl Into<SharedString>, color: u32) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w(px(120.0))
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .bg(theme::hex(p.bg_surface_elevated))
        .border_1()
        .border_color(p.borde())
        .child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::hex(p.text_dim))
                .child(etiqueta.to_string()),
        )
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme::hex(color))
                .child(valor.into()),
        )
}
/// Tarjeta de un modelo del catálogo.
fn modelo_tarjeta(
    p: Tokens,
    nombre: &str,
    id: &str,
    descripcion: &str,
    categoria: &str,
    color: u32,
    icono_categoria: IconName,
) -> Stateful<Div> {
    div()
        .id(format!("modelo-ajustes-{id}"))
        .flex()
        .flex_col()
        .gap_2()
        .min_w_0()
        .p_3()
        .rounded(px(theme::RADIUS_MD))
        .border_1()
        .border_color(p.borde())
        .bg(theme::hex(p.bg_surface))
        .hover(move |estilo| {
            estilo
                .border_color(theme::hexa(p.primary, 0.40))
                .bg(theme::tinte(p.bg_surface, p.primary, 0.05))
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(burbuja(icono_categoria, color, 30.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .flex_1()
                        .min_w_0()
                        // El nombre se limita a dos líneas para que la
                        // rejilla mantenga tarjetas de la misma altura.
                        .child(sub_titulo(p, nombre.to_string()).line_clamp(2))
                        .child(chip(id.to_string(), p.text_dim).truncate()),
                ),
        )
        .child(chip(categoria.to_string(), color).self_start().flex_shrink_0())
        // La descripción crece para que el pie quede alineado en todas las
        // tarjetas de la fila.
        .child(texto_dim(p, descripcion.to_string()).flex_grow_1().flex_shrink_0())
}
/// Tarjeta de un repositorio de la comunidad.
fn repositorio(
    p: Tokens,
    nombre_icono: IconName,
    nombre: &str,
    descripcion: &str,
    color: u32,
    url: &'static str,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let id = format!("repo-{nombre}");
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .flex_1()
        .min_w(px(260.0))
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(theme::hexa(color, 0.30))
        .bg(theme::hexa(color, 0.08))
        .cursor(CursorStyle::PointingHand)
        .hover(move |estilo| estilo.bg(theme::hexa(color, 0.14)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| this.accion_ajustes(Accion::Enlace(url), window, cx))
        })
        .child(icono(nombre_icono, color, 16.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme::hex(p.text_main))
                        .child(nombre.to_string()),
                )
                .child(texto_dim(p, descripcion.to_string())),
        )
        .child(icono(IconName::ExternalLink, p.text_dim, 13.0))
}
/// Tarjeta de apoyo al proyecto.
fn apoyo(
    p: Tokens,
    nombre_icono: IconName,
    nombre: &str,
    descripcion: &str,
    color: u32,
    url: &'static str,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let id = format!("apoyo-{nombre}");
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap_3()
        .flex_basis(px(240.0))
        .flex_grow(1.0)
        .min_w_0()
        .px_3()
        .py_3()
        .rounded(px(theme::RADIUS_MD))
        .border_1()
        .border_color(theme::hexa(color, 0.32))
        .bg(theme::hexa(color, 0.08))
        .cursor(CursorStyle::PointingHand)
        .hover(move |estilo| estilo.bg(theme::hexa(color, 0.15)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| this.accion_ajustes(Accion::Enlace(url), window, cx))
        })
        .child(burbuja(nombre_icono, color, 34.0).flex_shrink_0())
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w_0()
                .child(sub_titulo(p, nombre.to_string()))
                .child(texto_dim(p, descripcion.to_string())),
        )
        .child(icono(IconName::ExternalLink, p.text_dim, 13.0))
}
/// Acceso compacto a «Acerca de» en la cabecera, flotante e independiente de Ajustes.
pub fn acceso_acerca(p: Tokens, entidad: &Entity<PrismaApp>) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id("abrir-acerca")
        .size(px(34.0))
        .flex()
        .items_center()
        .justify_center()
        .ml_2()
        .rounded(px(theme::RADIUS_MD))
        .bg(theme::hex(p.bg_surface_elevated))
        .text_color(theme::hex(p.text_muted))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| {
            s.bg(theme::hex(p.bg_surface_hover))
                .text_color(theme::hex(p.text_main))
        })
        .tooltip(|window, cx| Tooltip::new("Acerca de").build(window, cx))
        .on_click(move |_, window, cx| {
            entidad.update(cx, |this, cx| this.abrir_acerca(window, cx))
        })
        .child(IconName::Info)
}

/// Acceso compacto en la cabecera, con nombre accesible y tooltip conciso.
pub fn acceso(p: Tokens, entidad: &Entity<PrismaApp>) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id("abrir-ajustes")
        .size(px(34.0))
        .flex()
        .items_center()
        .justify_center()
        .ml_2()
        .rounded(px(theme::RADIUS_MD))
        .bg(theme::hex(p.bg_surface_elevated))
        .text_color(theme::hex(p.text_muted))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| {
            s.bg(theme::hex(p.bg_surface_hover))
                .text_color(theme::hex(p.text_main))
        })
        .tooltip(|window, cx| Tooltip::new("Ajustes").build(window, cx))
        .on_click(move |_, window, cx| {
            entidad.update(cx, |this, cx| this.abrir_ajustes(window, cx))
        })
        .child(IconName::Settings)
}
