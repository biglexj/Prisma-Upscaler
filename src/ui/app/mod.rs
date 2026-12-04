//! Interfaz de Prisma Upscaler en GPUI.
use std::{collections::HashMap, path::PathBuf, sync::Arc};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit::{Context, FocusHandle, MouseButton};
use crate::{config, dialogo, engine, models::{self, Modelo}, servicios, theme, ui::{ajustes::Ajustes, visor::VistaImagen}};

mod barra_lateral;
mod helpers;
mod modales;
mod visor;
pub(in crate::ui) use helpers::*;

pub const VERSION_APP: &str = env!("CARGO_PKG_VERSION");


#[derive(Default)]
pub(in crate::ui) struct EstadoServidor {
    identidad: Option<String>,
    responde: Option<bool>,
    consultando: bool,
}

pub(in crate::ui) enum ArrastreVisor {
    Divisor,
    Imagen { boton: MouseButton, posicion: Point<Pixels> },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::ui) enum ModalObjetivo {
    Ajustes,
    Acerca,
    Modelos,
}

#[derive(Clone, Copy)]
pub(in crate::ui) enum AccionVisor {
    Alejar,
    Acercar,
    Restablecer,
    Ajustar,
    Copiar,
    Carpeta,
    Cambiar,
}

pub(in crate::ui) struct CargaImagen {
    nombre: SharedString,
    _tarea: Task<()>,
}

/// Estado de la aplicación. Equivale al conjunto de `useState` de `App.tsx`.
pub struct PrismaApp {
    pub preferencias: config::Preferencias,
    pub token: String,
    pub(in crate::ui) estado_servidores: HashMap<String, EstadoServidor>,
    pub ajustes: Ajustes,
    pub archivos_modelo: Vec<servicios::ArchivoModelo>,
    pub modo_lotes: bool,
    pub lote: crate::lotes::Lote,
    /// Imagen de origen seleccionada.
    pub imagen: Option<PathBuf>,
    pub(in crate::ui) previsualizacion: Option<Arc<RenderImage>>,
    pub(in crate::ui) previsualizacion_resultado: Option<Arc<RenderImage>>,
    pub(in crate::ui) carga_imagen: Option<CargaImagen>,
    pub(in crate::ui) tarea_detalle_origen: Option<Task<()>>,
    pub(in crate::ui) tarea_detalle_resultado: Option<Task<()>>,
    pub(in crate::ui) copiando_imagen: bool,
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
    pub(in crate::ui) limites_comparador: Bounds<Pixels>,
    pub(in crate::ui) vista_imagen: VistaImagen,
    pub(in crate::ui) arrastre_visor: Option<ArrastreVisor>,
    pub(in crate::ui) foco_visor: FocusHandle,
    /// `true` con el selector de modelos abierto.
    pub modal_modelos: bool,
    /// `true` con el diálogo flotante «Acerca de» abierto.
    pub modal_acerca: bool,
    /// Captura desenfocada del contenido de la ventana mientras hay un modal abierto.
    pub fondo_modal: Option<Arc<RenderImage>>,
    pub actualizacion: crate::actualizaciones::Actualizacion,
    /// Adaptadores GPU detectados.
    pub adaptadores: Vec<String>,
    /// `true` si el motor NCNN está instalado.
    pub motor_instalado: bool,
    /// Runtime de Tokio para las inferencias en segundo plano.
    pub runtime: tokio::runtime::Handle,
    /// Foco del diálogo de modelos, para que reciba la tecla Escape.
    pub focus_modal: FocusHandle,
    /// Ancho medido del botón selector de motor para igualar el ancho del menú desplegable.
    pub ancho_selector_motor: std::rc::Rc<std::cell::Cell<Pixels>>,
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
        let token = match preferencias.buscar_servidor(&preferencias.servidor)
            .filter(|_| preferencias.modo == config::Modo::Remoto)
            .map(config::ServidorRemoto::leer_token)
            .transpose() {
            Ok(token) => token.unwrap_or_default(),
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
        let mut ajustes = Ajustes::new(&preferencias, window, cx);
        ajustes.motor_borrador_instalado = motor_instalado;
        window.on_window_should_close(cx, |window, _| {
            config::guardar_estado_ventana(window);
            true
        });
        cx.observe(&ajustes.plantilla_nombre, |_, _, cx| cx.notify())
            .detach();
        cx.observe(&ajustes.url, |_, _, cx| cx.notify()).detach();
        Self {
            preferencias,
            token,
            estado_servidores: HashMap::new(),
            ajustes,
            archivos_modelo,
            modo_lotes: false,
            lote: crate::lotes::Lote::default(),
            imagen: None,
            previsualizacion: None,
            previsualizacion_resultado: None,
            carga_imagen: None,
            tarea_detalle_origen: None,
            tarea_detalle_resultado: None,
            copiando_imagen: false,
            dimensiones: None,
            resultado: None,
            modelo: models::modelo_por_defecto(),
            escala: 4,
            carpeta: None,
            procesando: false,
            error,
            slider: 0.5,
            limites_comparador: Bounds::default(),
            vista_imagen: VistaImagen::default(),
            arrastre_visor: None,
            foco_visor: cx.focus_handle(),
            modal_modelos: false,
            modal_acerca: false,
            fondo_modal: None,
            actualizacion: crate::actualizaciones::Actualizacion::default(),
            adaptadores: engine::adaptadores(),
            motor_instalado,
            runtime,
            focus_modal: cx.focus_handle(),
            ancho_selector_motor: std::rc::Rc::new(std::cell::Cell::new(px(248.0))),
        }
    }

    /// Fija el modelo seleccionado y ajusta la escala a las soportadas.
    pub(in crate::ui) fn elegir_modelo(&mut self, modelo: &Modelo) {
        if self.procesando {
            return;
        }
        self.modelo = modelo.clone();
        if !modelo.escalas.contains(&self.escala) {
            self.escala = modelo.escalas[0];
        }
    }

    pub(in crate::ui) fn hay_modal_abierto(&self) -> bool {
        self.ajustes.abierto || self.modal_acerca || self.modal_modelos
    }

    pub(in crate::ui) fn limpiar_fondo_modal(
        &mut self,
        window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        if let Some(imagen) = self.fondo_modal.take() {
            cx.drop_image(imagen, window);
        }
    }

    pub(in crate::ui) fn preparar_fondo_modal(
        &mut self,
        objetivo: ModalObjetivo,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ya_abierto = self.hay_modal_abierto();
        if !ya_abierto {
            self.limpiar_fondo_modal(Some(window), cx);
            if self.preferencias.efectos {
                self.fondo_modal = crate::modal_backdrop::capture(window);
            }
        }
        self.ajustes.abierto = matches!(objetivo, ModalObjetivo::Ajustes);
        self.modal_acerca = matches!(objetivo, ModalObjetivo::Acerca);
        self.modal_modelos = matches!(objetivo, ModalObjetivo::Modelos);
        self.focus_modal.focus(window, cx);
        cx.notify();
    }

    pub(in crate::ui) fn preparar_imagen(&mut self, rutas: Vec<PathBuf>, cx: &mut Context<Self>) {
        let Some(primera) = rutas.first() else {
            return;
        };
        let nombre = primera
            .file_name()
            .map(|nombre| nombre.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.tarea_detalle_origen = None;
        self.tarea_detalle_resultado = None;
        let runtime = self.runtime.clone();
        let tarea = cx.spawn(async move |this, cx| {
            let runtime_detalle = runtime.clone();
            let cargada = runtime
                .spawn_blocking(move || {
                    for ruta in rutas {
                        if let Ok((imagen, dimensiones)) =
                            cargar_vista_imagen_limite(&ruta, LADO_PREVIA_RAPIDA, true)
                        {
                            return Some((ruta, imagen, dimensiones));
                        }
                    }
                    None
                })
                .await
                .ok()
                .flatten();
            let _ = this.update(cx, |this, cx| {
                if let Some((ruta, imagen, dimensiones)) = cargada {
                    this.limpiar_imagen(None, cx);
                    this.imagen = Some(ruta.clone());
                    this.dimensiones = Some(dimensiones);
                    this.previsualizacion = Some(imagen);
                    if dimensiones.0 > LADO_PREVIA_RAPIDA || dimensiones.1 > LADO_PREVIA_RAPIDA {
                        let ruta_esperada = ruta.clone();
                        let ruta_detalle = ruta;
                        this.tarea_detalle_origen = Some(cx.spawn(async move |this, cx| {
                            let nitida = runtime_detalle
                                .spawn_blocking(move || {
                                    cargar_vista_imagen_limite(&ruta_detalle, MAX_LADO_VISOR, false)
                                        .ok()
                                        .map(|(img, _)| img)
                                })
                                .await
                                .ok()
                                .flatten();
                            let _ = this.update(cx, |this, cx| {
                                this.tarea_detalle_origen = None;
                                let Some(vista_nitida) = nitida else {
                                    return;
                                };
                                if this.imagen.as_ref() == Some(&ruta_esperada) {
                                    if let Some(anterior) = this.previsualizacion.replace(vista_nitida) {
                                        cx.drop_image(anterior, None);
                                    }
                                    cx.notify();
                                } else {
                                    cx.drop_image(vista_nitida, None);
                                }
                            });
                        }));
                    }
                } else {
                    this.carga_imagen = None;
                    this.error = Some("No se pudo abrir la imagen.".into());
                }
                cx.notify();
            });
        });
        self.error = None;
        self.carga_imagen = Some(CargaImagen {
            nombre: nombre.into(),
            _tarea: tarea,
        });
        cx.notify();
    }

    pub(crate) fn cancelar_carga_imagen(&mut self) {
        self.carga_imagen = None;
        self.tarea_detalle_origen = None;
    }

    pub(in crate::ui) fn limpiar_imagen(
        &mut self,
        mut window: Option<&mut Window>,
        cx: &mut Context<Self>,
    ) {
        self.cancelar_carga_imagen();
        self.tarea_detalle_resultado = None;
        self.imagen = None;
        if let Some(imagen) = self.previsualizacion.take() {
            cx.drop_image(imagen, window.as_mut().map(|w| &mut **w));
        }
        if let Some(imagen) = self.previsualizacion_resultado.take() {
            cx.drop_image(imagen, window);
        }
        self.dimensiones = None;
        self.resultado = None;
        self.error = None;
        self.slider = 0.5;
        self.vista_imagen = VistaImagen::default();
        self.arrastre_visor = None;
        self.limites_comparador = Bounds::default();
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
            self.preparar_imagen(vec![ruta], cx);
        }
    }

    /// Lanza la inferencia real en segundo plano.
    pub(in crate::ui) fn ejecutar(&mut self, cx: &mut Context<Self>) {
        if self.modo_lotes {
            self.ejecutar_lote(cx);
            return;
        }
        if self.procesando || self.carga_imagen.is_some() || self.ajustes.ocupado.is_some() {
            return;
        }
        let Some(entrada) = self.imagen.clone() else {
            return;
        };

        self.procesando = true;
        self.error = None;
        self.tarea_detalle_resultado = None;

        let modelo = self.modelo.clone();
        let escala = self.escala;
        let carpeta = self.carpeta.clone();
        let runtime = self.runtime.clone();
        let runtime_detalle = runtime.clone();
        let preferencias = self.preferencias.clone();
        let token = self.token.clone();

        cx.spawn(async move |this, cx| {
            let salida = runtime
                .spawn(async move {
                    let resultado = engine::escalar(
                        &entrada,
                        carpeta.as_deref(),
                        &modelo,
                        escala,
                        &preferencias,
                        &token,
                    )
                    .await?;
                    let ruta_vista = resultado.ruta_salida.clone();
                    let vista = tokio::task::spawn_blocking(move || {
                        cargar_vista_imagen_limite(&ruta_vista, LADO_PREVIA_RAPIDA, true).ok()
                    })
                    .await
                    .ok()
                    .flatten();
                    Ok::<_, String>((resultado, vista))
                })
                .await;

            this.update(cx, |this, cx| {
                this.procesando = false;
                match salida {
                    Ok(Ok((resultado, vista))) => {
                        let (vista_rapida, dims_salida) = match vista {
                            Some((img, dims)) => (Some(img), Some(dims)),
                            None => (None, None),
                        };
                        if let Some(anterior) = this.previsualizacion_resultado.take() {
                            cx.drop_image(anterior, None);
                        }
                        this.previsualizacion_resultado = vista_rapida;
                        let ruta_resultado = resultado.ruta_salida.clone();
                        this.resultado = Some(resultado);
                        this.error = None;

                        if dims_salida.is_some_and(|(w, h)| {
                            w > LADO_PREVIA_RAPIDA || h > LADO_PREVIA_RAPIDA
                        }) {
                            let ruta_esperada = ruta_resultado.clone();
                            this.tarea_detalle_resultado =
                                Some(cx.spawn(async move |this, cx| {
                                    let nitida = runtime_detalle
                                        .spawn_blocking(move || {
                                            cargar_vista_imagen_limite(
                                                &ruta_resultado,
                                                MAX_LADO_VISOR,
                                                false,
                                            )
                                            .ok()
                                            .map(|(img, _)| img)
                                        })
                                        .await
                                        .ok()
                                        .flatten();
                                    let _ = this.update(cx, |this, cx| {
                                        this.tarea_detalle_resultado = None;
                                        let Some(vista_nitida) = nitida else {
                                            return;
                                        };
                                        if !this.procesando
                                            && this.resultado.as_ref().map(|r| &r.ruta_salida)
                                                == Some(&ruta_esperada)
                                        {
                                            if let Some(anterior) =
                                                this.previsualizacion_resultado.replace(vista_nitida)
                                            {
                                                cx.drop_image(anterior, None);
                                            }
                                            cx.notify();
                                        } else {
                                            cx.drop_image(vista_nitida, None);
                                        }
                                    });
                                }));
                        }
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


impl Render for PrismaApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paleta = self.tokens();
        let entidad = cx.entity();
        let hay_modal = self.hay_modal_abierto();
        let ocultar_contenido = hay_modal && self.fondo_modal.is_some();
        let animar = !cx.reduce_motion() && !hay_modal;

        let contenido = (!ocultar_contenido).then(|| {
            div()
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
                        .child(self.barra_lateral(&entidad, animar))
                        .child(self.area_principal(&entidad, animar)),
                )
        });

        if self.ajustes.abierto {
            return div()
                .relative()
                .size_full()
                .when_some(contenido, |vista, contenido| vista.child(contenido))
                .child(self.modal_ajustes(&entidad, window, cx));
        }
        if self.modal_acerca {
            let panel = if self.actualizacion.panel {
                self.panel_actualizacion(&entidad, window).into_any_element()
            } else {
                self.modal_acerca(&entidad, window).into_any_element()
            };
            return div()
                .relative()
                .size_full()
                .when_some(contenido, |vista, contenido| vista.child(contenido))
                .child(panel);
        }
        if self.modal_modelos {
            return div()
                .relative()
                .size_full()
                .when_some(contenido, |vista, contenido| vista.child(contenido))
                .child(self.modal(&entidad));
        }

        contenido.unwrap_or_else(|| div().size_full())
    }
}

