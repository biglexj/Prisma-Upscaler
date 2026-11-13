//! Interfaz de Prisma Upscaler en GPUI.
//!
//! Migración de las partes que constituyen el flujo principal de la GUI actual
//! (`desktop/src`): cabecera, panel de pasos, selección de imagen, elección de
//! motor y escala, ejecución real del motor y comparador antes/después.

use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::*;
use gpui_kit::{Context, Entity, ExternalPaths, FocusHandle, MouseButton, StatefulInteractiveElement};

use crate::dialogo;
use crate::engine;
use crate::models::{self, Modelo, MODELOS_BASE};
use crate::theme;

const VERSION_APP: &str = "1.0.2";

/// Estado de la aplicación. Equivale al conjunto de `useState` de `App.tsx`.
pub struct PrismaApp {
    /// Imagen de origen seleccionada.
    pub imagen: Option<PathBuf>,
    /// Dimensiones naturales de la imagen de origen.
    pub dimensiones: Option<(u32, u32)>,
    /// Resultado de la última inferencia.
    pub resultado: Option<engine::Resultado>,
    /// Motor o modelo seleccionado.
    pub modelo: &'static Modelo,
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
    pub fn new(runtime: tokio::runtime::Handle, focus_modal: FocusHandle) -> Self {
        Self {
            imagen: None,
            dimensiones: None,
            resultado: None,
            modelo: models::modelo_por_defecto(),
            escala: 4,
            carpeta: None,
            procesando: false,
            error: None,
            slider: 0.5,
            arrastrando: false,
            modal_modelos: false,
            adaptadores: engine::adaptadores(),
            motor_instalado: engine::motor_instalado(),
            runtime,
            focus_modal,
            arrastrando_sobre: false,
        }
    }

    /// Fija el modelo seleccionado y ajusta la escala a las soportadas.
    fn elegir_modelo(&mut self, modelo: &'static Modelo) {
        self.modelo = modelo;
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
    fn seleccionar_imagen(&mut self, cx: &mut Context<Self>) {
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
        if self.procesando {
            return;
        }
        let Some(entrada) = self.imagen.clone() else {
            self.error = Some("Selecciona una imagen antes de ejecutar el escalado.".into());
            return;
        };

        self.procesando = true;
        self.error = None;

        let modelo = self.modelo;
        let escala = self.escala;
        let carpeta = self.carpeta.clone();
        let runtime = self.runtime.clone();

        cx.spawn(async move |this, cx| {
            let salida = runtime
                .spawn(async move {
                    engine::escalar(&entrada, carpeta.as_deref(), modelo, escala).await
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
                    Err(error) => this.error = Some(format!("La inferencia se interrumpió: {error}")),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

// --- Utilidades de estilo ----------------------------------------------------

/// Tarjeta del panel lateral, equivalente a `.step-card`.
fn tarjeta() -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
        .items_start()
        .rounded(px(12.0))
        .border_1()
        .border_color(theme::borde())
        .bg(theme::hex(theme::BG_SURFACE_ELEVATED))
}

/// Etiqueta de paso, equivalente a `.step-badge`.
fn badge_paso(texto: &str) -> gpui::Div {
    div()
        .flex_shrink_0()
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .rounded(px(4.0))
        .px_2()
        .py(px(3.0))
        .bg(theme::hexa(0xffffff, 0.08))
        .text_color(theme::hex(theme::TEXT_MUTED))
        .child(texto.to_uppercase())
}

/// Encabezado de paso, equivalente a `.step-header`: insignia y título en la
/// misma fila, con 8 px de separación.
fn encabezado_paso(numero: &str, titulo: &str) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_2()
        .w_full()
        .child(badge_paso(numero))
        .child(titulo_paso(titulo))
}

/// Título de paso, equivalente a `.step-title`.
fn titulo_paso(texto: &str) -> gpui::Div {
    div()
        .text_size(px(13.0))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_color(theme::hex(theme::TEXT_MAIN))
        .child(texto.to_string())
}

/// Texto secundario, equivalente a `.sub-text`.
fn texto_secundario(texto: &str) -> gpui::Div {
    div()
        .text_size(px(11.0))
        .text_color(theme::hex(theme::TEXT_DIM))
        .child(texto.to_string())
}

/// Píldora de estado, equivalente a `.status-chip`.
fn chip(texto: &str, color: u32) -> gpui::Div {
    div()
        .text_size(px(11.0))
        .rounded(px(4.0))
        .px_2()
        .py(px(2.0))
        .bg(theme::hexa(color, 0.15))
        .text_color(theme::hex(color))
        .child(texto.to_string())
}

/// Etiqueta sobre la vista previa, equivalente a `.comparativa-tag`.
fn tag_comparativa(texto: &str) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(2.5))
        .rounded(px(5.0))
        .bg(theme::hexa(0x0f172a, 0.85))
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(0xffffff))
        .child(texto.to_string())
}

/// Vista previa de la comparativa de un modelo, equivalente a
/// `.model-card-comparativa-wrapper`. Sin imagen, no se muestra nada.
fn vista_previa(modelo: &Modelo) -> Vec<gpui::AnyElement> {
    let Some(archivo) = modelo.previa else {
        return Vec::new();
    };
    let Some(ruta) = engine::ruta_previa(archivo) else {
        return Vec::new();
    };
    let escala = modelo.escalas.last().copied().unwrap_or(4);

    vec![div()
        .relative()
        .w_full()
        .h(px(150.0))
        .mt_1()
        .rounded(px(12.0))
        .overflow_hidden()
        .border_1()
        .border_color(theme::hexa(0xffffff, 0.1))
        .bg(theme::hexa(0x000000, 0.4))
        .child(img(ruta).w_full().h_full())
        // Etiquetas de la comparativa.
        .child(
            div()
                .absolute()
                .bottom(px(8.0))
                .left(px(8.0))
                .child(tag_comparativa("Antes (Original)")),
        )
        .child(
            div()
                .absolute()
                .bottom(px(8.0))
                .right(px(8.0))
                .child(tag_comparativa(&format!(
                    "Después (Super-Resolución {escala}x)"
                ))),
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
                        .bg(theme::hexa(0x0f172a, 0.88))
                        .border_1()
                        .border_color(theme::hexa(theme::PRIMARY, 0.65))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(12.0))
                        .text_color(rgb(0xffffff))
                        .child("⚡"),
                ),
        )
        .into_any_element()]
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
fn distintivo_pill(texto: &str, destacado: bool) -> gpui::Div {
    div()
        .px_3()
        .py(px(5.0))
        .rounded(px(8.0))
        .bg(theme::hexa(0x0f172a, 0.85))
        .border_1()
        .border_color(if destacado {
            theme::hexa(0x38bdf8, 0.6)
        } else {
            theme::hexa(0xffffff, 0.18)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(rgb(0xffffff))
        .child(texto.to_string())
}

/// Píldora con icono, como las que llevan icono en la interfaz original.
fn chip_con_icon(icon: IconName, texto: &str, color: u32) -> gpui::Div {
    div()
        .flex()
        .flex_row()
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
        let entidad = cx.entity();
        let tamano = window.viewport_size();

        let contenido = div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme::hex(theme::BG_BASE))
            .text_color(theme::hex(theme::TEXT_MAIN))
            .child(self.cabecera())
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.barra_lateral(&entidad))
                    .child(self.area_principal(&entidad, tamano)),
            );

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
    fn cabecera(&self) -> impl IntoElement {
        let gpu = self
            .adaptadores
            .first()
            .cloned()
            .unwrap_or_else(|| "Sin GPU".to_string());
        let corto = gpu
            .split(" (")
            .next()
            .unwrap_or(&gpu)
            .to_string();

        div()
            .flex()
            .flex_row()
            .items_center()
            .h(px(theme::ALTO_CABECERA))
            .px_5()
            .flex_shrink_0()
            .border_b_1()
            .border_color(theme::borde())
            .bg(theme::hex(theme::BG_SURFACE))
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
                            .text_color(theme::hex(theme::TEXT_MAIN))
                            .child("PRISMA"),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::hex(theme::ACCENT_CYAN))
                            .child("UPSCALER"),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::EXTRA_BOLD)
                            .rounded(px(4.0))
                            .px_2()
                            .py(px(2.0))
                            .bg(theme::hexa(theme::ACCENT_AMBER, 0.25))
                            .text_color(theme::hex(theme::ACCENT_AMBER))
                            .child("DEV"),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .rounded_full()
                            .px_2()
                            .py(px(2.0))
                            .bg(theme::hex(theme::BG_SURFACE_ELEVATED))
                            .text_color(theme::hex(theme::TEXT_MUTED))
                            .child(format!("v{VERSION_APP}")),
                    ),
            )
            .child(
                // Subtítulo
                div()
                    .text_size(px(11.0))
                    .text_color(theme::hex(theme::TEXT_DIM))
                    .child("Escalado espacial y neuronal"),
            )
            .child(div().flex_1())
            // Estado del motor
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .rounded_full()
                    .px_3()
                    .py_1()
                    .bg(theme::hex(theme::BG_SURFACE_ELEVATED))
                    .child(
                        div()
                            .size(px(7.0))
                            .rounded_full()
                            .bg(theme::hex(if self.motor_instalado {
                                theme::ACCENT_EMERALD
                            } else {
                                theme::ACCENT_ROSE
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(theme::hex(theme::TEXT_MAIN))
                            .child(if self.motor_instalado {
                                "Motor Local"
                            } else {
                                "Sin Motor"
                            }),
                    )
                    .child(chip_con_icon(IconName::Cpu, &corto, theme::ACCENT_CYAN)),
            )
    }
}

// --- Panel lateral -----------------------------------------------------------

impl PrismaApp {
    /// Panel de pasos, equivalente a `components/Sidebar.tsx`.
    fn barra_lateral(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paso1 = {
            let entidad = entidad.clone();
            let nombre = self
                .imagen
                .as_ref()
                .and_then(|ruta| ruta.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Seleccionar imagen".to_string());

            tarjeta()
                .child(encabezado_paso("Paso 1", "Seleccionar imagen"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .min_h(px(50.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme::borde())
                        .bg(theme::hex(theme::BG_SURFACE))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso1-seleccionar")
                        .on_click(move |_, _, cx| {
                            entidad.update(cx, |this, cx| {
                                this.seleccionar_imagen(cx);
                            });
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme::hex(theme::TEXT_MAIN))
                                .child(IconName::FileImage)
                                .child(nombre),
                        )
                        .child(texto_secundario("PNG, JPG, WEBP compatible")),
                )
        };

        let paso2 = {
            let entidad_modelo = entidad.clone();
            let modelo = self.modelo;

            tarjeta()
                .child(encabezado_paso("Paso 2", "Motor de procesamiento"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .min_h(px(52.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme::borde())
                        .bg(theme::hex(theme::BG_SURFACE))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso2-motor")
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
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .w_full()
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(theme::hex(theme::TEXT_MAIN))
                                        .child(modelo.nombre),
                                )
                                // Chevron, como en el selector de la interfaz original.
                                .child(
                                    div()
                                        .flex()
                                        .flex_1()
                                        .justify_end()
                                        .text_color(theme::hex(theme::TEXT_DIM))
                                        .child(IconName::ChevronRight),
                                ),
                        )
                        .child(texto_secundario(modelo.descripcion)),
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
                                .text_color(theme::hex(theme::TEXT_MUTED))
                                .child(IconName::Maximize2)
                                .child("Escala de imagen:"),
                        )
                        .child(chip(&format!("{}x", self.escala), theme::PRIMARY)),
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

            tarjeta()
                .child(encabezado_paso("Paso 3", "Carpeta de salida"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .min_h(px(44.0))
                        .w_full()
                        .px_3()
                        .py_2()
                        .rounded(px(8.0))
                        .border_1()
                        .border_color(theme::borde())
                        .bg(theme::hex(theme::BG_SURFACE))
                        .cursor(gpui_kit::CursorStyle::PointingHand)
                        .id("paso3-salida")
                        .on_click(move |_, _, cx| {
                            let elegida = dialogo::elegir_carpeta("Carpeta de salida");
                            if let Some(elegida) = elegida {
                                entidad.update(cx, |this, cx| {
                                    this.carpeta = Some(elegida);
                                    cx.notify();
                                });
                            }
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .text_size(px(11.5))
                                .text_color(theme::hex(theme::TEXT_MAIN))
                                .child(IconName::FolderOpen)
                                .child(carpeta),
                        ),
                )
        };

        let paso4 = {
            let entidad = entidad.clone();
            let (w, h) = self.dimensiones.unwrap_or((0, 0));
            let escala = self.escala;
            let habilitado = self.imagen.is_some() && !self.procesando;
            let procesando = self.procesando;

            tarjeta()
                .child(encabezado_paso("Paso 4", "Ejecutar escalado"))
                .child(
                    // Dimensiones: rótulo arriba y comparación debajo, como en
                    // el original; en una sola fila el texto se salía del panel.
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .rounded(px(8.0))
                        .px_3()
                        .py_2()
                        .bg(theme::hex(theme::BG_SURFACE))
                        .child(
                            div()
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(theme::hex(theme::TEXT_DIM))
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
                                        .text_color(theme::hex(theme::TEXT_MAIN))
                                        .child(format!("{w}×{h}")),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme::hex(0x38bdf8))
                                        .child("➔"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(theme::hex(0x38bdf8))
                                        .child(format!("{}×{}", w * escala, h * escala)),
                                ),
                        ),
                )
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
                        .bg(if habilitado {
                            theme::hex(theme::PRIMARY)
                        } else {
                            theme::hexa(theme::PRIMARY, 0.35)
                        })
                        .cursor(if habilitado {
                            gpui_kit::CursorStyle::PointingHand
                        } else {
                            gpui_kit::CursorStyle::Arrow
                        })
                        .id("paso4-ejecutar")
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
                                .text_color(rgb(0xffffff))
                                .children(if procesando {
                                    vec![
                                        IconName::Sparkles.into_any_element(),
                                        "Inferencia en GPU...".to_string().into_any_element(),
                                    ]
                                } else {
                                    vec![format!("Upscayl! 🚀 ({escala}x)").into_any_element()]
                                }),
                        ),
                )
        };

        div()
            .flex()
            .flex_col()
            .w(px(theme::ANCHO_BARRA))
            .flex_shrink_0()
            .gap_3()
            .p(px(12.0))
            .border_r_1()
            .border_color(theme::borde())
            .bg(theme::hex(theme::BG_SURFACE))
            .overflow_y_scrollbar()
            .child(paso1)
            .child(paso2)
            .child(paso3)
            .child(paso4)
    }

    /// Selector de escala, equivalente a `.scale-btn`.
    fn selector_escala(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let escalas = self.modelo.escalas;

        div()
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
                    .items_center()
                    .justify_center()
                    .min_h(px(36.0))
                    .px_2()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(if activo {
                        theme::hex(theme::PRIMARY)
                    } else {
                        theme::borde()
                    })
                    .bg(if activo {
                        theme::hexa(theme::PRIMARY, 0.18)
                    } else {
                        theme::hex(theme::BG_SURFACE)
                    })
                    .cursor(gpui_kit::CursorStyle::PointingHand)
                    .id(format!("escala-{escala}"))
                    .on_click(move |_, _, cx| {
                        entidad.update(cx, |this, cx| {
                            this.escala = escala;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if activo {
                                theme::hex(theme::TEXT_MAIN)
                            } else {
                                theme::hex(theme::TEXT_MUTED)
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

        if self.imagen.is_none() {
            return area.child(self.zona_seleccion(entidad));
        }

        area.child(self.aviso_error()).child(self.comparador(entidad, tamano))
    }

    /// Aviso de error de la última inferencia.
    fn aviso_error(&self) -> impl IntoElement {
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
            .border_color(theme::hexa(theme::ACCENT_ROSE, 0.5))
            .bg(theme::hexa(theme::ACCENT_ROSE, 0.12))
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(theme::hex(theme::ACCENT_ROSE))
                    .child(format!("Error durante el escalado: {error}")),
            )
    }

    /// Zona de selección inicial, equivalente a `components/DropZone.tsx`.
    ///
    /// Acepta el arrastre de archivos desde el explorador y el botón
    /// "Explorar archivos"; el borde punteado se enciende al pasar el ratón
    /// o al soltar un archivo encima.
    fn zona_seleccion(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let explorar = entidad.clone();
        let soltar = entidad.clone();
        let arrastrando = entidad.clone();
        let arrastrando_salida = entidad.clone();

        let encima = self.arrastrando_sobre;
        let borde = if encima {
            theme::hex(theme::PRIMARY)
        } else {
            theme::hexa(0xffffff, 0.12)
        };
        let fondo = if encima {
            theme::hexa(theme::PRIMARY, 0.04)
        } else {
            theme::hexa(0xffffff, 0.01)
        };

        div()
            .group("dropzone")
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("dropzone")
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
                    // Al pasar el ratón por encima, el borde se enciende.
                    .group_hover("dropzone", |style| {
                        style
                            .border_color(theme::hex(theme::PRIMARY))
                            .bg(theme::hexa(theme::PRIMARY, 0.04))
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
                        let imagen = rutas
                            .0
                            .iter()
                            .find(|ruta| es_imagen(ruta))
                            .cloned();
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
                            .bg(theme::hexa(theme::PRIMARY, 0.1))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(32.0))
                            .text_color(theme::hex(theme::PRIMARY))
                            .child(IconName::Upload),
                    )
                    .child(
                        div()
                            .text_size(px(20.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme::hex(theme::TEXT_MAIN))
                            .child("Selecciona una imagen"),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(theme::hex(theme::TEXT_MUTED))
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
                                theme::TEXT_MUTED,
                            ))
                            .child(chip_con_icon(
                                IconName::Image,
                                "Hasta 100 MB",
                                theme::TEXT_MUTED,
                            ))
                            .child(chip_con_icon(
                                IconName::Zap,
                                "GPU Vulkan Local",
                                theme::ACCENT_CYAN,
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
                            .border_color(theme::borde())
                            .bg(theme::hex(theme::BG_SURFACE_ELEVATED))
                            .text_size(px(13.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme::hex(theme::TEXT_MAIN))
                            .cursor(gpui_kit::CursorStyle::PointingHand)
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

        // Capa base: el original a tamaño completo.
        let base = div()
            .absolute()
            .inset_0()
            .child(img(original).w_full().h_full());

        // Capa recortada: la versión mejorada, revelada hasta el divisor.
        let mut recortada = div()
            .absolute()
            .left_0()
            .top_0()
            .bottom_0()
            .w(ancho_cortado)
            .overflow_hidden();
        if let Some(ruta) = mejorada {
            recortada = recortada.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .child(img(ruta).w(ancho).h(alto)),
            );
        }

        let divisor = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(ancho_cortado)
            .w(px(3.0))
            .bg(rgb(0xffffff));

        // El asa se centra sobre el divisor: se descuadra media unidad para
        // compensar el radio del círculo.
        let asa = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(ancho_cortado - px(19.0))
            .w(px(38.0))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(38.0))
                    .rounded_full()
                    .bg(theme::hex(theme::PRIMARY))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(div().size(px(12.0)).rounded_full().bg(rgb(0xffffff))),
            );

        // Zona interactiva: arrastrar el divisor.
        let zona = div()
            .absolute()
            .inset_0()
            .cursor(gpui_kit::CursorStyle::ResizeLeftRight)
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
            });

        let escala = self.escala;

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .gap_2()
            .child(self.barra_comparador())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(theme::hex(0x06080d))
                    // Marco de la imagen, con el margen reservado.
                    .child(
                        div()
                            .absolute()
                            .left(offset_x)
                            .top(offset_y)
                            .w(ancho)
                            .h(alto)
                            .overflow_hidden()
                            .child(base)
                            .child(recortada)
                            .child(divisor)
                            .child(asa)
                            .child(zona),
                    )
                    // Distintivos: original arriba a la izquierda y resultado
                    // abajo a la derecha, sin ocupar la misma franja.
                    .child(
                        div()
                            .absolute()
                            .top(px(16.0))
                            .left(px(16.0))
                            .child(distintivo_pill("ORIGINAL", false)),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom(px(16.0))
                            .right(px(16.0))
                            .child(distintivo_pill(&format!("{escala}X ULTRA HD"), true)),
                    ),
            )
    }

    /// Barra de herramientas del comparador.
    fn barra_comparador(&self) -> impl IntoElement {
        let (w, h) = self.dimensiones.unwrap_or((0, 0));
        let escala = self.escala;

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
            .border_color(theme::borde())
            .bg(theme::hex(theme::BG_SURFACE))
            .overflow_hidden()
            .child(chip_con_icon(
                IconName::Maximize2,
                &format!("{w}×{h} px"),
                theme::TEXT_MUTED,
            ))
            .child(chip(
                &format!("{escala}x • {}", self.modelo.nombre),
                theme::ACCENT_EMERALD,
            ))
            .child(match &self.resultado {
                Some(resultado) => chip_con_icon(
                    IconName::Clock,
                    &format!("{:.2}s en GPU", resultado.duracion_seg),
                    theme::ACCENT_CYAN,
                ),
                None => chip(
                    &format!("Destino: {}×{} ({escala}x)", w * escala, h * escala),
                    theme::TEXT_DIM,
                ),
            })
            .child(div().flex_1())
            .child(
                // La ruta se recorta: en la interfaz original cabía en 500 px con
                // tipografía monoespaciada y se truncaba en el borde.
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .max_w(px(500.0))
                    .text_size(px(11.0))
                    .text_color(theme::hex(theme::TEXT_MUTED))
                    .truncate()
                    .child(match &self.resultado {
                        Some(resultado) => {
                            format!("Guardado en: {}", resultado.ruta_salida.display())
                        }
                        None => "💡 Listo para procesar: selecciona tu modelo y escala en el panel izquierdo y pulsa Upscayl! 🚀".to_string(),
                    }),
            )
    }

    /// Selector de modelos, equivalente a `components/ModelSelectModal.tsx`.
    fn modal(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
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
            .bg(theme::hexa(0x000000, 0.75))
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
                    .border_color(theme::borde())
                    .bg(theme::hex(0x101524))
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
                            .text_color(theme::hex(theme::TEXT_MAIN))
                            .child("Seleccionar motor o modelo"),
                    )
                    .child(
                        // La lista de modelos tiene su propio desplazamiento:
                        // el diálogo no crece más allá de su altura máxima.
                        div()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .children(MODELOS_BASE.iter().map(|modelo| {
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
                                theme::hex(theme::PRIMARY)
                            } else {
                                theme::borde()
                            })
                            .bg(if seleccionado {
                                theme::hexa(theme::PRIMARY, 0.10)
                            } else {
                                theme::hex(theme::BG_SURFACE)
                            })
                            .cursor(gpui_kit::CursorStyle::PointingHand)
                            .id(format!("modelo-{}", modelo.id))
                            .on_click(move |_, _, cx| {
                                entidad.update(cx, |this, cx| {
                                    this.elegir_modelo(modelo);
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
                                                    .text_color(theme::hex(theme::TEXT_MAIN))
                                                    .child(modelo.nombre),
                                            )
                                            .child(chip(
                                                modelo.categoria.etiqueta(),
                                                modelo.categoria.color(),
                                            ))
                                            .child(chip(
                                                &modelo
                                                    .escalas
                                                    .iter()
                                                    .map(|e| format!("{e}x"))
                                                    .collect::<Vec<_>>()
                                                    .join(", "),
                                                theme::TEXT_DIM,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::hex(theme::TEXT_MUTED))
                                            .child(modelo.descripcion),
                                    )
                                    // Vista previa de la comparativa, cuando el
                                    // modelo la tiene.
                                    .children(vista_previa(modelo)),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(theme::hex(theme::TEXT_MUTED))
                                    .child(modelo.arquitectura),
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
                                        theme::hex(theme::PRIMARY)
                                    } else {
                                        theme::hexa(theme::TEXT_MAIN, 0.0)
                                    })
                                    .children(if seleccionado {
                                        vec![
                                            IconName::Check.into_any_element(),
                                            "Seleccionado".to_string().into_any_element(),
                                        ]
                                    } else {
                                        vec![]
                                    }),
                            )
                    })),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .text_color(theme::hex(theme::TEXT_MUTED))
                            .child("Las escalas disponibles dependen del motor seleccionado."),
                    ),
            )
    }
}
