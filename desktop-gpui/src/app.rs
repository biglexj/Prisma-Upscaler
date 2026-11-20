//! Interfaz de Prisma Upscaler en GPUI.
//!
//! Migración de las partes que constituyen el flujo principal de la GUI actual
//! (`desktop/src`): cabecera, panel de pasos, selección de imagen, elección de
//! motor y escala, ejecución real del motor y comparador antes/después.

use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, scroll::ScrollableElement};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit::{
    Context, Entity, ExternalPaths, FocusHandle, MouseButton, StatefulInteractiveElement,
};

use crate::dialogo;
use crate::engine;
use crate::models::{self, Modelo};
use crate::theme;
use crate::{ajustes::Ajustes, config, servicios};

pub const VERSION_APP: &str = env!("CARGO_PKG_VERSION");

/// Estado de la aplicación. Equivale al conjunto de `useState` de `App.tsx`.
pub struct PrismaApp {
    pub preferencias: config::Preferencias,
    pub token: String,
    pub ajustes: Ajustes,
    pub archivos_modelo: Vec<servicios::ArchivoModelo>,
    pub modo_lotes: bool,
    pub lote: crate::lotes::Lote,
    /// Imagen de origen seleccionada.
    pub imagen: Option<PathBuf>,
    /// Dimensiones naturales de la imagen de origen.
    pub dimensiones: Option<(u32, u32)>,
    /// Resultado de la última inferencia.
    pub resultado: Option<engine::Resultado>,
    /// Motor o modelo seleccionado.
    pub modelo: Modelo,
    /// Escala elegida.
    pub escala: u32,
    /// Carpeta de salida personalizada.
    pub carpeta: Option<PathBuf>,
    /// `true` mientras se ejecuta la inferencia.
    pub procesando: bool,
    /// Último error de la interfaz.
    pub error: Option<String>,
    /// Posición del comparador, de 0 a 1.
    pub slider: f32,
    /// `true` mientras se arrastra el divisor del comparador.
    pub arrastrando: bool,
    /// `true` con el selector de modelos abierto.
    pub modal_modelos: bool,
    /// `true` con el diálogo flotante «Acerca de» abierto.
    pub modal_acerca: bool,
    /// Adaptadores GPU detectados.
    pub adaptadores: Vec<String>,
    /// `true` si el motor NCNN está instalado.
    pub motor_instalado: bool,
    /// Runtime de Tokio para las inferencias en segundo plano.
    pub runtime: tokio::runtime::Handle,
    /// Foco del diálogo de modelos, para que reciba la tecla Escape.
    pub focus_modal: FocusHandle,
    /// `true` mientras se arrastra un archivo sobre la zona de selección.
    pub arrastrando_sobre: bool,
}

impl PrismaApp {
    pub fn tokens(&self) -> theme::Tokens {
        if self.ajustes.abierto {
            self.ajustes.borrador.tokens()
        } else {
            self.preferencias.tokens()
        }
    }
    pub fn new(
        runtime: tokio::runtime::Handle,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (preferencias, mut error) = match config::cargar() {
            Ok(preferencias) => (preferencias, None),
            Err(error) => (config::Preferencias::default(), Some(error)),
        };
        let token = match config::leer_token() {
            Ok(token) => token,
            Err(fallo) => {
                error = Some(fallo);
                String::new()
            }
        };
        theme::aplicar(preferencias.tokens(), cx);
        let dir = preferencias
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor);
        let motor_instalado =
            dir.join("realesrgan-ncnn-vulkan.exe").is_file() && dir.join("models").is_dir();
        let archivos_modelo = match servicios::modelos(&dir) {
            Ok(modelos) => modelos,
            Err(fallo) => {
                error = Some(fallo);
                vec![]
            }
        };
        let ajustes = Ajustes::new(&preferencias, &token, window, cx);
        cx.observe(&ajustes.plantilla_nombre, |_, _, cx| cx.notify())
            .detach();
        Self {
            preferencias,
            token,
            ajustes,
            archivos_modelo,
            modo_lotes: false,
            lote: crate::lotes::Lote::default(),
            imagen: None,
            dimensiones: None,
            resultado: None,
            modelo: models::modelo_por_defecto(),
            escala: 4,
            carpeta: None,
            procesando: false,
            error,
            slider: 0.5,
            arrastrando: false,
            modal_modelos: false,
            modal_acerca: false,
            adaptadores: engine::adaptadores(),
            motor_instalado,
            runtime,
            focus_modal: cx.focus_handle(),
            arrastrando_sobre: false,
        }
    }

    /// Fija el modelo seleccionado y ajusta la escala a las soportadas.
    fn elegir_modelo(&mut self, modelo: &Modelo) {
        if self.procesando {
            return;
        }
        self.modelo = modelo.clone();
        if !modelo.escalas.contains(&self.escala) {
            self.escala = modelo.escalas[0];
        }
    }

    /// Carga la imagen elegida y descarta el resultado anterior.
    fn cargar_imagen(&mut self, ruta: PathBuf) {
        self.imagen = Some(ruta);
        self.resultado = None;
        self.error = None;
        self.slider = 0.5;
        self.arrastrando_sobre = false;
        self.dimensiones = self
            .imagen
            .as_ref()
            .and_then(|ruta| image::image_dimensions(ruta).ok());
    }

    /// Abre el diálogo nativo y carga la imagen elegida.
    pub fn seleccionar_imagen(&mut self, cx: &mut Context<Self>) {
        if self.procesando {
            return;
        }
        if self.modo_lotes {
            match dialogo::elegir_carpeta("Seleccionar carpeta de imágenes") {
                Ok(Some(carpeta)) => self.cargar_lote(&carpeta, cx),
                Ok(None) => {}
                Err(error) => {
                    self.error = Some(error);
                    cx.notify();
                }
            }
            return;
        }
        let ruta = dialogo::elegir_archivo(
            "Seleccionar imagen",
            Some(("Imágenes", &["png", "jpg", "jpeg", "webp"])),
        );
        if let Some(ruta) = ruta {
            self.cargar_imagen(ruta);
            cx.notify();
        }
    }

    /// Lanza la inferencia real en segundo plano.
    fn ejecutar(&mut self, cx: &mut Context<Self>) {
        if self.modo_lotes {
            self.ejecutar_lote(cx);
            return;
        }
        if self.procesando || self.ajustes.ocupado.is_some() {
            return;
        }
        let Some(entrada) = self.imagen.clone() else {
            self.error = Some("Selecciona una imagen antes de ejecutar el escalado.".into());
            return;
        };

        self.procesando = true;
        self.error = None;

        let modelo = self.modelo.clone();
        let escala = self.escala;
        let carpeta = self.carpeta.clone();
        let runtime = self.runtime.clone();
        let preferencias = self.preferencias.clone();
        let token = self.token.clone();

        cx.spawn(async move |this, cx| {
            let salida = runtime
                .spawn(async move {
                    engine::escalar(
                        &entrada,
                        carpeta.as_deref(),
                        &modelo,
                        escala,
                        &preferencias,
                        &token,
                    )
                    .await
                })
                .await;

            this.update(cx, |this, cx| {
                this.procesando = false;
                match salida {
                    Ok(Ok(resultado)) => {
                        this.resultado = Some(resultado);
                        this.error = None;
                    }
                    Ok(Err(error)) => this.error = Some(error),
                    Err(error) => {
                        this.error = Some(format!("La inferencia se interrumpió: {error}"))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

// --- Utilidades de estilo ----------------------------------------------------

/// Respuesta compartida de los selectores y botones secundarios.
fn resaltar_control(paleta: theme::Tokens) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |estilo| {
        estilo
            .bg(theme::hex(paleta.bg_surface_hover))
            .border_color(theme::hexa(paleta.primary, 0.4))
            .shadow(paleta.resplandor(paleta.primary, 0.15, 14.0))
    }
}

fn presionar_control(paleta: theme::Tokens) -> impl FnOnce(StyleRefinement) -> StyleRefinement {
    move |estilo| {
        estilo
            .bg(theme::hex(paleta.bg_surface_active))
            .shadow(paleta.sombra_control())
    }
}

/// Tarjeta del panel lateral, equivalente a `.step-card`.
fn tarjeta(paleta: theme::Tokens) -> gpui::Div {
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
fn badge_paso(paleta: theme::Tokens, texto: &str) -> gpui::Div {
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
fn encabezado_paso(paleta: theme::Tokens, numero: &str, titulo: &str) -> gpui::Div {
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
fn titulo_paso(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .text_size(px(13.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::hex(paleta.text_main))
        .child(texto.to_string())
}

/// Texto secundario, equivalente a `.sub-text`.
fn texto_secundario(paleta: theme::Tokens, texto: &str) -> gpui::Div {
    div()
        .text_size(px(11.0))
        .text_color(theme::hex(paleta.text_dim))
        .child(texto.to_string())
}

/// Píldora de estado, equivalente a `.status-chip`.
fn chip(texto: &str, color: u32) -> gpui::Div {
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
fn tag_comparativa(paleta: theme::Tokens, texto: &str) -> gpui::Div {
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
fn vista_previa(paleta: theme::Tokens, modelo: &Modelo) -> Vec<gpui::AnyElement> {
    let Some(archivo) = modelo.previa else {
        return Vec::new();
    };
    let Some(ruta) = engine::ruta_previa(archivo) else {
        return Vec::new();
    };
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
            .child(img(ruta).w_full().h_full())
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
fn es_imagen(ruta: &std::path::Path) -> bool {
    matches!(
        ruta.extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "bmp")
    )
}

/// Distintivo flotante del comparador, equivalente a `.comparison-badge`.
fn distintivo_pill(paleta: theme::Tokens, texto: &str, destacado: bool) -> gpui::Div {
    div()
        .px_3()
        .py(px(5.0))
        .rounded(px(8.0))
        .bg(theme::hexa(paleta.bg_overlay, 0.85))
        .border_1()
        .border_color(if destacado {
            theme::hexa(paleta.info, 0.6)
        } else {
            theme::hexa(paleta.on_overlay, 0.18)
        })
        .shadow(paleta.sombra_suave())
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(rgb(paleta.on_overlay))
        .child(texto.to_string())
}

/// Píldora con icono, como las que llevan icono en la interfaz original.
fn chip_con_icon(icon: IconName, texto: &str, color: u32) -> gpui::Div {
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

impl Render for PrismaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paleta = self.tokens();
        let entidad = cx.entity();
        let tamano = window.viewport_size();

        let contenido = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::hex(paleta.bg_base))
            .text_color(theme::hex(paleta.text_main))
            .child(self.cabecera(&entidad))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.barra_lateral(&entidad))
                    .child(self.area_principal(&entidad, tamano)),
            );

        if self.ajustes.abierto {
            return div()
                .relative()
                .size_full()
                .child(contenido)
                .child(self.modal_ajustes(&entidad, window, cx));
        }
        if self.modal_acerca {
            return div()
                .relative()
                .size_full()
                .child(contenido)
                .child(self.modal_acerca(&entidad, window));
        }
        if self.modal_modelos {
            return div()
                .relative()
                .size_full()
                .child(contenido)
                .child(self.modal(&entidad));
        }

        contenido
    }
}

// --- Cabecera ----------------------------------------------------------------

impl PrismaApp {
    /// Cabecera de la aplicación, equivalente a `components/Header.tsx`.
    fn cabecera(&self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let remoto = self.preferencias.modo == config::Modo::Remoto;
        let color_estado = if remoto {
            paleta.info
        } else if self.motor_instalado || !self.adaptadores.is_empty() {
            paleta.accent_emerald
        } else {
            paleta.accent_rose
        };
        let gpu = self
            .adaptadores
            .first()
            .cloned()
            .unwrap_or_else(|| "Sin GPU".to_string());
        let corto = gpu.split(" (").next().unwrap_or(&gpu).to_string();

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(theme::ALTO_CABECERA))
            .px_5()
            .flex_shrink_0()
            .border_b_1()
            .border_color(paleta.borde())
            .bg(theme::hex(paleta.bg_surface))
            .child(
                // Marca
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::EXTRA_BOLD)
                            .text_color(theme::hex(paleta.text_main))
                            .child("PRISMA"),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::hex(paleta.accent_cyan))
                            .child("UPSCALER"),
                    )
                    .when(cfg!(debug_assertions), |marca| {
                        marca.child(
                            div()
                                .text_size(px(10.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .rounded(px(4.0))
                                .px_2()
                                .py(px(2.0))
                                .bg(theme::degradado(
                                    paleta.accent_rose,
                                    paleta.accent_amber,
                                    0.20,
                                ))
                                .border_1()
                                .border_color(theme::hexa(paleta.accent_amber, 0.40))
                                .shadow(paleta.resplandor(paleta.accent_amber, 0.15, 10.0))
                                .text_color(theme::hex(paleta.accent_amber))
                                .child("DEV"),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .rounded_full()
                            .px_2()
                            .py(px(2.0))
                            .bg(theme::hex(paleta.bg_surface_elevated))
                            .text_color(theme::hex(paleta.text_muted))
                            .child(format!("v{VERSION_APP}")),
                    ),
            )
            .child(
                // Subtítulo
                div()
                    .text_size(px(11.0))
                    .text_color(theme::hex(paleta.text_dim))
                    .child("Escalado espacial y neuronal"),
            )
            .child(div().flex_1())
            // Estado del motor (abre directamente Configuración de motores / Modalidad)
            .child({
                let abrir_motor = entidad.clone();
                div()
                    .id("estado-motor")
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .rounded_full()
                    .px_3()
                    .py_1()
                    .border_1()
                    .border_color(theme::hexa(color_estado, 0.25))
                    .bg(theme::hexa(color_estado, 0.08))
                    .cursor(gpui_kit::CursorStyle::PointingHand)
                    .hover(move |s| {
                        s.bg(theme::hexa(color_estado, 0.16))
                            .border_color(theme::hexa(color_estado, 0.45))
                    })
                    .on_click(move |_, window, cx| {
                        abrir_motor.update(cx, |this, cx| this.abrir_config_motor(window, cx));
                    })
                    .child(
                        div()
                            .size(px(7.0))
                            .rounded_full()
                            .bg(theme::hex(color_estado))
                            .shadow(paleta.resplandor(color_estado, 0.45, 8.0)),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme::hex(paleta.text_main))
                            .child(if remoto {
                                "Servidor remoto"
                            } else if self.motor_instalado || !self.adaptadores.is_empty() {
                                "Motor local"
                            } else {
                                "Sin Motor"
                            }),
                    )
                    .child(chip_con_icon(
                        IconName::Cpu,
                        if remoto {
                            &self.preferencias.servidor
                        } else {
                            &corto
                        },
                        paleta.accent_cyan,
                    ))
            })
            .child(crate::ajustes::acceso_acerca(paleta, entidad))
            .child(crate::ajustes::acceso(paleta, entidad))
    }
}

// --- Panel lateral -----------------------------------------------------------

impl PrismaApp {
    /// Panel de pasos, equivalente a `components/Sidebar.tsx`.
    fn barra_lateral(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let paso1 = {
            let entidad = entidad.clone();
            let seleccion = if self.modo_lotes {
                "Seleccionar carpeta"
            } else {
                "Seleccionar imagen"
            };
            let nombre = self
                .imagen
                .as_ref()
                .and_then(|ruta| ruta.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| seleccion.to_string());
            let nombre = if self.modo_lotes {
                self.lote
                    .carpeta
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| seleccion.to_string())
            } else {
                nombre
            };
            let seleccionado = if self.modo_lotes {
                self.lote.carpeta.is_some()
            } else {
                self.imagen.is_some()
            };
            let icono = if self.modo_lotes {
                IconName::FolderOpen
            } else {
                IconName::Image
            };
            let detalle = if self.modo_lotes {
                format!("{} imágenes detectadas", self.lote.elementos.len())
            } else {
                "PNG, JPG, WEBP compatible".to_string()
            };

            div().flex().flex_col().gap_2()
                .child(encabezado_paso(paleta, "Paso 1", seleccion))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_h(px(50.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(if seleccionado {
                            theme::hex(paleta.primary)
                        } else {
                            paleta.borde()
                        })
                        .bg(if seleccionado {
                            theme::tinte(paleta.bg_surface_elevated, paleta.primary, 0.08)
                        } else {
                            theme::hex(paleta.bg_surface_elevated)
                        })
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso1-seleccionar")
                        .shadow(paleta.sombra_control())
                        .hover(resaltar_control(paleta))
                        .active(presionar_control(paleta))
                        .on_click(move |_, _, cx| {
                            entidad.update(cx, |this, cx| {
                                this.seleccionar_imagen(cx);
                            });
                        })
                        .child(div().flex_none().child(Icon::new(icono).size(px(18.0))))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(theme::hex(paleta.text_main))
                                        .child(nombre),
                                )
                                .when(seleccionado, |texto| {
                                    texto.child(texto_secundario(paleta, &detalle).truncate())
                                }),
                        )
                )
        };

        let paso2 = {
            let entidad_modelo = entidad.clone();
            let modelo = self.modelo.clone();

            div().flex().flex_col().gap_2()
                .child(encabezado_paso(paleta, "Paso 2", "Motor de procesamiento"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_h(px(52.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(paleta.borde())
                        .bg(theme::hex(paleta.bg_surface_elevated))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso2-motor")
                        .shadow(paleta.sombra_control())
                        .hover(resaltar_control(paleta))
                        .active(presionar_control(paleta))
                        .on_click(move |_, window, cx| {
                            entidad_modelo.update(cx, |this, cx| {
                                this.modal_modelos = true;
                                cx.notify();
                            });
                            // El diálogo recibe el foco para que Escape lo cierre.
                            let foco = { entidad_modelo.read(cx).focus_modal.clone() };
                            foco.focus(window, cx);
                        })
                        .child(
                            div()
                                .flex_none()
                                .size(px(34.0))
                                .rounded(px(12.0))
                                .bg(theme::hexa(paleta.primary, 0.12))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    Icon::new(modelo.categoria.icono())
                                        .size(px(18.0))
                                        .text_color(theme::hex(paleta.primary)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .truncate()
                                        .text_color(theme::hex(paleta.text_main))
                                        .child(modelo.nombre.to_string()),
                                )
                                .child(
                                    texto_secundario(paleta, modelo.descripcion.as_ref()).truncate(),
                                ),
                        )
                        .child(
                            div().flex_none().child(
                                Icon::new(IconName::ChevronRight)
                                    .size(px(16.0))
                                    .text_color(theme::hex(paleta.text_dim)),
                            ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme::hex(paleta.text_muted))
                                .child(IconName::Maximize2)
                                .child("Escala de imagen:"),
                        )
                        .child(chip(&format!("{}x", self.escala), paleta.primary)),
                )
                .child(self.selector_escala(&entidad))
        };

        let paso3 = {
            let entidad = entidad.clone();
            let carpeta = self
                .carpeta
                .as_ref()
                .map(|c| {
                    c.file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| c.to_string_lossy().into_owned())
                })
                .unwrap_or_else(|| "Misma carpeta (Predeterminada)".to_string());

            div().flex().flex_col().gap_2()
                .child(encabezado_paso(paleta, "Paso 3", "Carpeta de salida"))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_h(px(44.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(paleta.borde())
                        .bg(theme::hex(paleta.bg_surface_elevated))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso3-salida")
                        .shadow(paleta.sombra_control())
                        .hover(resaltar_control(paleta))
                        .active(presionar_control(paleta))
                        .on_click(move |_, _, cx| {
                            if entidad.read(cx).procesando {
                                return;
                            }
                            let elegida = dialogo::elegir_carpeta("Carpeta de salida");
                            entidad.update(cx, |this, cx| {
                                match elegida {
                                    Ok(Some(elegida)) => this.carpeta = Some(elegida),
                                    Ok(None) => {}
                                    Err(error) => this.error = Some(error),
                                }
                                cx.notify();
                            });
                        })
                        .child(div().flex_none().child(Icon::new(IconName::FolderInput).size(px(16.0))))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(11.5))
                                .text_color(theme::hex(paleta.text_main))
                                .child(carpeta),
                        ),
                )
        };

        let paso4 = {
            let entidad = entidad.clone();
            let (w, h) = self.dimensiones.unwrap_or((0, 0));
            let escala = self.escala;
            let habilitado = (if self.modo_lotes {
                self.lote.hay_pendientes()
            } else {
                self.imagen.is_some()
            }) && !self.procesando
                && self.ajustes.ocupado.is_none();
            let procesando = self.procesando;
            let modo_lotes = self.modo_lotes;

            tarjeta(paleta)
                .child(encabezado_paso(paleta, "Paso 4", "Ejecutar escalado"))
                .when(self.dimensiones.is_some() && !self.modo_lotes, |tarjeta| {
                    tarjeta.child(
                        // Dimensiones: rótulo arriba y comparación debajo, como en
                        // el original; en una sola fila el texto se salía del panel.
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .rounded(px(8.0))
                            .px_3()
                            .py_2()
                            .border_1()
                            .border_color(theme::hexa(paleta.primary, 0.20))
                            .bg(theme::hexa(paleta.primary, 0.08))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme::hex(paleta.text_dim))
                                    .child("AUMENTAR DESDE:"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme::hex(paleta.text_main))
                                            .child(format!("{w}×{h}")),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::hex(paleta.info))
                                            .child("➔"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(theme::hex(paleta.info))
                                            .child(format!("{}×{}", w * escala, h * escala)),
                                    ),
                            ),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .min_h(px(48.0))
                        .w_full()
                        .rounded(px(12.0))
                        .px_4()
                        .bg(if procesando {
                            theme::degradado(paleta.accent_cyan, paleta.primary, 0.65)
                        } else {
                            theme::degradado(
                                paleta.primary,
                                paleta.primary_end,
                                if habilitado { 1.0 } else { 0.35 },
                            )
                        })
                        .cursor(if habilitado {
                            gpui_kit::CursorStyle::PointingHand
                        } else {
                            gpui_kit::CursorStyle::Arrow
                        })
                        .id("paso4-ejecutar")
                        .when(habilitado, |boton| {
                            boton
                                .shadow(paleta.sombra_accion(false))
                                .hover(|estilo| {
                                    estilo
                                        .bg(theme::degradado(
                                            paleta.primary_hover,
                                            paleta.primary_end_hover,
                                            1.0,
                                        ))
                                        .shadow(paleta.sombra_accion(true))
                                })
                                .active(|estilo| {
                                    estilo
                                        .bg(theme::degradado(
                                            paleta.primary_pressed,
                                            paleta.primary_end_pressed,
                                            1.0,
                                        ))
                                        .shadow(paleta.sombra_control())
                                })
                        })
                        .on_click(move |_, _, cx| {
                            entidad.update(cx, |this, cx| {
                                this.ejecutar(cx);
                                cx.notify();
                            });
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .text_size(px(14.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(paleta.on_overlay))
                                .children(if procesando {
                                    vec![
                                        IconName::Sparkles.into_any_element(),
                                        (if modo_lotes {
                                            "Procesando lote…"
                                        } else {
                                            "Inferencia en GPU…"
                                        })
                                        .to_string()
                                        .into_any_element(),
                                    ]
                                } else {
                                    vec![
                                        (if modo_lotes {
                                            format!("Procesar lote ({escala}x)")
                                        } else {
                                            format!("Upscayl! 🚀 ({escala}x)")
                                        })
                                        .into_any_element(),
                                    ]
                                }),
                        ),
                )
        };

        div()
            .flex()
            .flex_col()
            .w(px(theme::ANCHO_BARRA))
            .flex_shrink_0()
            .min_h_0()
            .border_r_1()
            .border_color(paleta.borde())
            .bg(theme::hex(paleta.bg_surface))
            .child(self.interruptor_lotes(entidad))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .p_3()
                    .overflow_y_scrollbar()
                    .child(paso1)
                    .child(paso2)
                    .child(paso3),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .p_3()
                    .border_t_1()
                    .border_color(paleta.borde())
                    .child(paso4),
            )
    }

    /// Selector de escala, equivalente a `.scale-btn`.
    fn selector_escala(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let escalas = self.modelo.escalas;

        div()
            .w_full()
            .flex()
            .flex_row()
            .gap_2()
            .children(escalas.iter().map(|escala| {
                let entidad = entidad.clone();
                let escala = *escala;
                let activo = escala == self.escala;
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .justify_center()
                    .min_h(px(36.0))
                    .px_2()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if activo {
                        theme::hex(paleta.primary)
                    } else {
                        paleta.borde()
                    })
                    .bg(if activo {
                        theme::hex(paleta.primary)
                    } else {
                        theme::hex(paleta.bg_surface)
                    })
                    .cursor(gpui_kit::CursorStyle::PointingHand)
                    .id(format!("escala-{escala}"))
                    .when_else(
                        activo,
                        |boton| boton.shadow(paleta.resplandor(paleta.primary, 0.30, 12.0)),
                        |boton| boton.hover(resaltar_control(paleta)),
                    )
                    .active(presionar_control(paleta))
                    .on_click(move |_, _, cx| {
                        entidad.update(cx, |this, cx| {
                            if this.procesando {
                                return;
                            }
                            this.escala = escala;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if activo {
                                theme::hex(paleta.text_main)
                            } else {
                                theme::hex(paleta.text_muted)
                            })
                            .child(format!("{escala}x")),
                    )
            }))
    }
}

// --- Área principal ----------------------------------------------------------

impl PrismaApp {
    /// Área de trabajo: zona de selección o comparador.
    fn area_principal(
        &mut self,
        entidad: &Entity<PrismaApp>,
        tamano: gpui_kit::Size<gpui_kit::Pixels>,
    ) -> impl IntoElement {
        let area = div()
            .flex_1()
            .min_w_0()
            .p(px(theme::RELLENO))
            .flex()
            .flex_col();

        if self.modo_lotes {
            return area
                .child(self.aviso_error())
                .child(self.vista_lote(entidad));
        }
        if self.imagen.is_none() {
            return area
                .child(self.aviso_error())
                .child(self.zona_seleccion(entidad));
        }

        area.child(self.aviso_error())
            .child(self.comparador(entidad, tamano))
    }

    /// Aviso de error de la última inferencia.
    fn aviso_error(&self) -> impl IntoElement {
        let paleta = self.tokens();
        let Some(error) = &self.error else {
            return div();
        };

        div()
            .flex()
            .flex_row()
            .items_start()
            .gap_2()
            .mb_2()
            .p_3()
            .rounded(px(8.0))
            .border_1()
            .border_color(theme::hexa(paleta.accent_rose, 0.5))
            .bg(theme::hexa(paleta.accent_rose, 0.12))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(theme::hex(paleta.accent_rose))
                    .child(error.clone()),
            )
    }

    /// Zona de selección inicial, equivalente a `components/DropZone.tsx`.
    ///
    /// Acepta el arrastre de archivos desde el explorador y el botón
    /// "Explorar archivos"; el borde punteado se enciende al pasar el ratón
    /// o al soltar un archivo encima.
    fn zona_seleccion(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let explorar = entidad.clone();
        let soltar = entidad.clone();
        let arrastrando = entidad.clone();
        let arrastrando_salida = entidad.clone();

        let encima = self.arrastrando_sobre;
        let borde = if encima {
            theme::hex(paleta.primary)
        } else {
            theme::hexa(paleta.on_overlay, 0.12)
        };
        let fondo = if encima {
            theme::tinte(paleta.bg_base, paleta.primary, 0.04)
        } else {
            theme::hexa(paleta.on_overlay, 0.01)
        };

        div().flex_1().flex().items_center().justify_center().child(
            div()
                .id("dropzone")
                .group("dropzone")
                .w_full()
                .max_w(px(520.0))
                .rounded(px(24.0))
                .border_2()
                .border_dashed()
                .border_color(borde)
                .px_8()
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .bg(fondo)
                .when(encima, |zona| {
                    zona.shadow(paleta.resplandor(paleta.primary, 0.15, 36.0))
                })
                // Al pasar el ratón por encima, el borde se enciende.
                .hover(|style| {
                    style
                        .border_color(theme::hex(paleta.primary))
                        .bg(theme::tinte(paleta.bg_base, paleta.primary, 0.04))
                        .shadow(paleta.resplandor(paleta.primary, 0.15, 36.0))
                })
                // Arrastre de archivos desde el explorador.
                .on_drag_move::<ExternalPaths>(move |_, _, cx| {
                    arrastrando.update(cx, |this, cx| {
                        if !this.arrastrando_sobre {
                            this.arrastrando_sobre = true;
                            cx.notify();
                        }
                    });
                })
                .on_mouse_exit({
                    let arrastrando = arrastrando_salida.clone();
                    move |_, _, cx| {
                        arrastrando.update(cx, |this, cx| {
                            if this.arrastrando_sobre {
                                this.arrastrando_sobre = false;
                                cx.notify();
                            }
                        });
                    }
                })
                .on_drop::<ExternalPaths>(move |rutas, _, cx| {
                    let imagen = rutas.0.iter().find(|ruta| es_imagen(ruta)).cloned();
                    if let Some(ruta) = imagen {
                        soltar.update(cx, |this, cx| {
                            this.cargar_imagen(ruta);
                            cx.notify();
                        });
                    }
                })
                // Burbuja con el icono de subida, como en la zona original.
                .child(
                    div()
                        .size(px(80.0))
                        .rounded_full()
                        .bg(theme::tinte(paleta.bg_base, paleta.primary, 0.1))
                        .when(encima, |icono| {
                            icono.shadow(paleta.resplandor(paleta.primary, 0.18, 24.0))
                        })
                        .group_hover("dropzone", |estilo| {
                            estilo
                                .bg(theme::tinte(paleta.bg_base, paleta.primary, 0.16))
                                .shadow(paleta.resplandor(paleta.primary, 0.18, 24.0))
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(32.0))
                        .text_color(theme::hex(paleta.primary))
                        .child(IconName::Upload),
                )
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::hex(paleta.text_main))
                        .child("Selecciona una imagen"),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(theme::hex(paleta.text_muted))
                        .child("Selecciona o arrastra y suelta una imagen PNG, JPG, JPEG o WEBP."),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(chip_con_icon(
                            IconName::Clipboard,
                            "Presiona Ctrl+V para pegar",
                            paleta.text_muted,
                        ))
                        .child(chip_con_icon(
                            IconName::Image,
                            "Hasta 100 MB",
                            paleta.text_muted,
                        ))
                        .child(chip_con_icon(
                            IconName::Zap,
                            "GPU Vulkan Local",
                            paleta.accent_cyan,
                        )),
                )
                // Botón para abrir el explorador de archivos.
                .child(
                    div()
                        .id("dropzone-explorar")
                        .mt_1()
                        .px_6()
                        .py(px(10.0))
                        .rounded(px(12.0))
                        .border_1()
                        .border_color(paleta.borde())
                        .bg(theme::hex(paleta.bg_surface_elevated))
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(theme::hex(paleta.text_main))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .shadow(paleta.sombra_control())
                        .hover(resaltar_control(paleta))
                        .active(presionar_control(paleta))
                        .on_click(move |_, _, cx| {
                            explorar.update(cx, |this, cx| {
                                this.seleccionar_imagen(cx);
                            });
                        })
                        .child("Explorar archivos"),
                ),
        )
    }

    /// Comparador antes/después, equivalente a `components/ImageComparator.tsx`.
    fn comparador(
        &mut self,
        entidad: &Entity<PrismaApp>,
        tamano: gpui_kit::Size<gpui_kit::Pixels>,
    ) -> impl IntoElement {
        let paleta = self.tokens();
        let original = self.imagen.clone().unwrap();
        let mejorada = self.resultado.as_ref().map(|r| r.ruta_salida.clone());

        // Geometría del visor. El área útil se descuenta de la ventana: barra
        // de título de la ventana, cabecera de la aplicación, rellenos, barra
        // de herramientas y hueco entre ellas.
        const ALTO_BARRA_TITULO: f32 = 34.0;
        const ALTO_BARRA_HERRAMIENTAS: f32 = 48.0;
        const HUECO: f32 = 8.0;
        /// Margen reservado dentro del visor: la imagen nunca lo toca.
        const MARGEN: f32 = 12.0;

        let vp_w = (tamano.width - px(theme::ANCHO_BARRA + theme::RELLENO * 2.0)).max(px(1.0));
        let vp_h = (tamano.height
            - px(ALTO_BARRA_TITULO
                + theme::ALTO_CABECERA
                + theme::RELLENO * 2.0
                + ALTO_BARRA_HERRAMIENTAS
                + HUECO))
        .max(px(1.0));

        let area_w = (vp_w - px(MARGEN * 2.0)).max(px(1.0));
        let area_h = (vp_h - px(MARGEN * 2.0)).max(px(1.0));

        // La imagen se muestra completa (object-fit: contain) y el contenedor
        // adopts su proporción, de modo que el divisor cae siempre sobre la
        // imagen y no sobre el fondo.
        let (ancho_natural, alto_natural) = self.dimensiones.unwrap_or((1, 1));
        let factor = (area_w / px(ancho_natural as f32)).min(area_h / px(alto_natural as f32));
        let ancho = px(ancho_natural as f32) * factor;
        let alto = px(alto_natural as f32) * factor;

        // Desplazamiento del marco de la imagen dentro del visor.
        let offset_x = px(MARGEN) + (area_w - ancho) / 2.0;
        let offset_y = px(MARGEN) + (area_h - alto) / 2.0;

        // Origen de la imagen en coordenadas de ventana, para traducir el ratón.
        let x_imagen = px(theme::ANCHO_BARRA + theme::RELLENO) + offset_x;

        let porcentaje = self.slider.clamp(0.0, 1.0);
        let ancho_cortado = ancho * porcentaje;
        let hay_resultado = mejorada.is_some();

        // Capa base: el original a tamaño completo.
        let base = div()
            .absolute()
            .inset_0()
            .child(img(original).w_full().h_full());

        // La versión mejorada se revela a la derecha del divisor.
        let mut recortada = div()
            .absolute()
            .left(ancho_cortado)
            .top_0()
            .bottom_0()
            .right_0()
            .overflow_hidden();
        if let Some(ruta) = mejorada {
            recortada = recortada.child(
                div()
                    .absolute()
                    .left(-ancho_cortado)
                    .top_0()
                    .child(img(ruta).w(ancho).h(alto)),
            );
        }

        const GRUPO_DIVISOR: &str = "comparador-divisor";
        let lado_asa = px(40.0);
        let margen_asa = px(4.0);
        let izquierda_asa = (offset_x + ancho_cortado - lado_asa / 2.0)
            .min(vp_w - lado_asa - margen_asa)
            .max(margen_asa)
            - offset_x;
        let izquierda_divisor = (ancho_cortado - px(1.5))
            .max(px(0.0))
            .min((ancho - px(3.0)).max(px(0.0)));
        let color_activo = theme::hex(paleta.accent_cyan);
        let divisor = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(izquierda_divisor - izquierda_asa)
            .w(px(3.0))
            .bg(theme::hexa(paleta.shadow, 0.72))
            .child(
                div()
                    .h_full()
                    .ml(px(1.0))
                    .w(px(1.0))
                    .bg(if self.arrastrando {
                        color_activo
                    } else {
                        theme::hexa(paleta.on_overlay, 0.9)
                    })
                    .group_hover(GRUPO_DIVISOR, move |s| s.bg(color_activo)),
            );

        // El tirador queda fuera del recorte de la imagen para que se pueda
        // agarrar entero incluso con el divisor en los extremos.
        let fondo_asa_activo = theme::hex(paleta.primary_hover);
        let asa = div()
            .absolute()
            .top((alto - lado_asa) / 2.0)
            .left_0()
            .size(lado_asa)
            .rounded(px(12.0))
            .bg(if self.arrastrando {
                fondo_asa_activo
            } else {
                theme::hex(paleta.primary)
            })
            .border_1()
            .border_color(theme::hexa(paleta.on_overlay, 0.45))
            .shadow(paleta.sombra_control())
            .group_hover(GRUPO_DIVISOR, move |s| {
                s.bg(fondo_asa_activo)
                    .border_color(color_activo)
                    .shadow(paleta.resplandor(paleta.accent_cyan, 0.35, 14.0))
            })
            .flex()
            .items_center()
            .justify_center()
            .child(
                svg()
                    .path("icons/prisma-comparar.svg")
                    .size(px(22.0))
                    .text_color(theme::hex(paleta.on_accent)),
            );

        let control = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(izquierda_asa + lado_asa / 2.0)
            .w(lado_asa)
            .group(GRUPO_DIVISOR)
            .child(divisor)
            .child(asa);

        // Zona interactiva: arrastrar el divisor.
        let zona = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(-lado_asa / 2.0)
            .right(-lado_asa / 2.0)
            .cursor(gpui_kit::CursorStyle::ResizeLeftRight)
            .child(control)
            .on_mouse_down(MouseButton::Left, {
                let entidad = entidad.clone();
                move |evento, _, cx| {
                    let x = evento.position.x;
                    entidad.update(cx, |this, cx| {
                        this.arrastrando = true;
                        this.slider = ((x - x_imagen) / ancho).clamp(0.0, 1.0);
                        cx.notify();
                    });
                }
            })
            .on_mouse_move({
                let entidad = entidad.clone();
                move |evento, _, cx| {
                    let x = evento.position.x;
                    entidad.update(cx, |this, cx| {
                        if this.arrastrando {
                            this.slider = ((x - x_imagen) / ancho).clamp(0.0, 1.0);
                            cx.notify();
                        }
                    });
                }
            })
            .on_mouse_up(MouseButton::Left, {
                let entidad = entidad.clone();
                move |_, _, cx| {
                    entidad.update(cx, |this, cx| {
                        this.arrastrando = false;
                        cx.notify();
                    });
                }
            })
            .on_mouse_up_out(MouseButton::Left, {
                let entidad = entidad.clone();
                move |_, _, cx| {
                    entidad.update(cx, |this, cx| {
                        if this.arrastrando {
                            this.arrastrando = false;
                            cx.notify();
                        }
                    });
                }
            });

        let escala = self.escala;

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .gap_2()
            .child(self.barra_comparador(entidad))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(theme::hex(paleta.bg_viewer))
                    // Marco de la imagen, con el margen reservado.
                    .child(
                        div()
                            .absolute()
                            .left(offset_x)
                            .top(offset_y)
                            .w(ancho)
                            .h(alto)
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .rounded(px(theme::RADIUS_MD))
                                    .shadow(paleta.sombra_elevada())
                                    .overflow_hidden()
                                    .child(base)
                                    .when(hay_resultado, |imagen| imagen.child(recortada)),
                            )
                            .when(hay_resultado, |marco| marco.child(zona)),
                    )
                    // Distintivos: original arriba a la izquierda y resultado
                    // abajo a la derecha, sin ocupar la misma franja.
                    .child(
                        div()
                            .absolute()
                            .top(px(16.0))
                            .left(px(16.0))
                            .child(distintivo_pill(paleta, "ORIGINAL", false)),
                    )
                    .child(div().absolute().bottom(px(16.0)).right(px(16.0)).child(
                        distintivo_pill(paleta, &format!("{escala}X ULTRA HD"), true),
                    )),
            )
    }

    /// Barra de herramientas del comparador.
    fn barra_comparador(&self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let (w, h) = self.dimensiones.unwrap_or((0, 0));
        let escala = self.escala;
        let cambiar = entidad.clone();

        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .h(px(48.0))
            .flex_shrink_0()
            .px_4()
            .rounded(px(12.0))
            .border_1()
            .border_color(paleta.borde())
            .bg(theme::hex(paleta.bg_surface))
            .shadow(paleta.sombra_control())
            .overflow_hidden()
            .child(chip_con_icon(
                IconName::Maximize2,
                &format!("{w}×{h} px"),
                paleta.text_muted,
            ))
            .child(match &self.resultado {
                Some(resultado) => chip_con_icon(
                    IconName::Clock,
                    &format!("{:.2}s en GPU", resultado.duracion_seg),
                    paleta.accent_cyan,
                ),
                None => chip(
                    &format!("Destino: {}×{} ({escala}x)", w * escala, h * escala),
                    paleta.text_dim,
                ),
            })
            .child(div().flex_1())
            .when_some(self.resultado.as_ref(), |barra, resultado| {
                barra.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .min_w_0()
                        .max_w(px(500.0))
                        .text_size(px(11.0))
                        .text_color(theme::hex(paleta.text_muted))
                        .truncate()
                        .child(format!("Guardado en: {}", resultado.ruta_salida.display())),
                )
            })
            .when(self.resultado.is_none(), |barra| {
                barra.child(
                    div()
                        .id("cambiar-imagen")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .px_3()
                        .py(px(6.0))
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(paleta.borde())
                        .bg(theme::hex(paleta.bg_surface_elevated))
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::hex(paleta.text_main))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .hover(resaltar_control(paleta))
                        .active(presionar_control(paleta))
                        .on_click(move |_, _, cx| {
                            cambiar.update(cx, |this, cx| this.seleccionar_imagen(cx));
                        })
                        .child(IconName::FolderOpen)
                        .child("Cambiar imagen"),
                )
            })
    }

    /// Selector de modelos, equivalente a `components/ModelSelectModal.tsx`.
    fn modal(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        // Clic en el fondo: cierra el diálogo.
        let fondo = entidad.clone();
        // Escape: cierra el diálogo.
        let escape = entidad.clone();

        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::hexa(paleta.shadow, 0.75))
            .id("modal-fondo")
            .on_click(move |_, _, cx| {
                fondo.update(cx, |this, cx| {
                    this.modal_modelos = false;
                    cx.notify();
                });
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .w(px(680.0))
                    .max_h(px(620.0))
                    .p_5()
                    .rounded(px(16.0))
                    .border_1()
                    .border_color(paleta.borde())
                    .bg(theme::hex(paleta.bg_modal))
                    .shadow(paleta.sombra_modal())
                    .track_focus(&self.focus_modal)
                    .on_key_down(move |evento, _, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| {
                                this.modal_modelos = false;
                                cx.notify();
                            });
                        }
                    })
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::hex(paleta.text_main))
                            .child("Seleccionar motor o modelo"),
                    )
                    .child(
                        // La lista de modelos tiene su propio desplazamiento:
                        // el diálogo no crece más allá de su altura máxima.
                        div()
                            .flex_1()
                            .min_h_0()
                            .p_3()
                            .overflow_y_scrollbar()
                            .children(models::catalogo(&self.archivos_modelo).into_iter().map(
                                |modelo| {
                                    let elegido = modelo.clone();
                                    let entidad = entidad.clone();
                                    let seleccionado = modelo.id == self.modelo.id;
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .p_3()
                                        .rounded(px(12.0))
                                        .border_1()
                                        .border_color(if seleccionado {
                                            theme::hex(paleta.primary)
                                        } else {
                                            paleta.borde()
                                        })
                                        .bg(if seleccionado {
                                            theme::tinte(paleta.bg_surface, paleta.primary, 0.10)
                                        } else {
                                            theme::hex(paleta.bg_surface)
                                        })
                                        .cursor(gpui_kit::CursorStyle::PointingHand)
                                        .id(format!("modelo-{}", modelo.id))
                                        .mb_3()
                                        .when_else(
                                            seleccionado,
                                            |tarjeta| {
                                                tarjeta
                                                    .shadow(paleta.resplandor(
                                                        paleta.primary,
                                                        0.20,
                                                        24.0,
                                                    ))
                                                    .hover(|estilo| {
                                                        estilo.bg(theme::tinte(
                                                            paleta.bg_surface,
                                                            paleta.primary,
                                                            0.14,
                                                        ))
                                                    })
                                            },
                                            |tarjeta| tarjeta.hover(resaltar_control(paleta)),
                                        )
                                        .active(presionar_control(paleta))
                                        .on_click(move |_, _, cx| {
                                            entidad.update(cx, |this, cx| {
                                                this.elegir_modelo(&elegido);
                                                this.modal_modelos = false;
                                                cx.notify();
                                            });
                                        })
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .flex_1()
                                                .gap_1()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap_2()
                                                        .child(
                                                            div()
                                                                .text_size(px(14.0))
                                                                .font_weight(gpui::FontWeight::BOLD)
                                                                .text_color(theme::hex(
                                                                    paleta.text_main,
                                                                ))
                                                                .child(modelo.nombre.to_string()),
                                                        )
                                                        .child(chip(
                                                            modelo.categoria.etiqueta(),
                                                            modelo.categoria.color(paleta),
                                                        ))
                                                        .child(chip(
                                                            &modelo
                                                                .escalas
                                                                .iter()
                                                                .map(|e| format!("{e}x"))
                                                                .collect::<Vec<_>>()
                                                                .join(", "),
                                                            paleta.text_dim,
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .text_color(theme::hex(paleta.text_muted))
                                                        .child(modelo.descripcion.to_string()),
                                                )
                                                // Vista previa de la comparativa, cuando el
                                                // modelo la tiene.
                                                .children(vista_previa(paleta, &modelo)),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(theme::hex(paleta.text_muted))
                                                .child(modelo.arquitectura.to_string()),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1()
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(if seleccionado {
                                                    theme::hex(paleta.primary)
                                                } else {
                                                    theme::hexa(paleta.text_main, 0.0)
                                                })
                                                .children(if seleccionado {
                                                    vec![
                                                        IconName::Check.into_any_element(),
                                                        "Seleccionado"
                                                            .to_string()
                                                            .into_any_element(),
                                                    ]
                                                } else {
                                                    vec![]
                                                }),
                                        )
                                },
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(theme::hex(paleta.text_muted))
                            .child("Las escalas disponibles dependen del motor seleccionado."),
                    ),
            )
    }
}
