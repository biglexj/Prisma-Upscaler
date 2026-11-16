//! Ajustes nativos: conexión, apariencia, modelos y datos del producto.
use crate::{
    app::{PrismaApp, VERSION_APP},
    config::{self, Modo, Preferencias},
    dialogo, engine, models, servicios,
    theme::{self, Tokens},
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{
    input::{Input, InputState},
    scroll::ScrollableElement,
    tooltip::Tooltip,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::{future::Future, path::PathBuf};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pestana {
    Conexion,
    Apariencia,
    Modelos,
    Acerca,
}
#[derive(Clone)]
pub enum Accion {
    Pestana(Pestana),
    Modo(Modo),
    Tema(&'static str),
    Efectos,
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
    Enlace(&'static str),
    Licencias,
}
pub struct Ajustes {
    pub abierto: bool,
    pub pestana: Pestana,
    pub borrador: Preferencias,
    pub url: Entity<InputState>,
    pub token: Entity<InputState>,
    pub ocupado: Option<String>,
    pub error: Option<String>,
    pub aviso: Option<String>,
    pub salud: Option<(String, servicios::Salud)>,
    pub modelos: Vec<servicios::ArchivoModelo>,
    pub confirma_eliminacion: Option<String>,
    pub licencias: bool,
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
            ocupado: None,
            error: None,
            aviso: None,
            salud: None,
            modelos: vec![],
            confirma_eliminacion: None,
            licencias: false,
        }
    }
    fn directorio(&self) -> PathBuf {
        self.borrador
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor)
    }
}

fn texto(p: Tokens, contenido: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(12.0))
        .text_color(theme::hex(p.text_muted))
        .child(contenido.into())
}
fn titulo(p: Tokens, contenido: &str) -> Div {
    div()
        .text_size(px(15.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::hex(p.text_main))
        .child(contenido.to_string())
}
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
fn boton(
    p: Tokens,
    id: impl Into<ElementId>,
    etiqueta: &str,
    activo: bool,
    deshabilitado: bool,
    accion: Accion,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(if activo {
            theme::hex(p.primary)
        } else {
            p.borde()
        })
        .bg(if activo {
            theme::hex(p.primary)
        } else {
            theme::hex(p.bg_surface_elevated)
        })
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::hex(if deshabilitado {
            p.text_dim
        } else if activo {
            p.on_accent
        } else {
            p.text_main
        }))
        .cursor(if deshabilitado {
            CursorStyle::Arrow
        } else {
            CursorStyle::PointingHand
        })
        .when(!deshabilitado, |b| {
            b.hover(move |s| {
                s.bg(theme::hex(if activo {
                    p.primary_hover
                } else {
                    p.bg_surface_hover
                }))
            })
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            if !deshabilitado {
                entidad.update(cx, |this, cx| {
                    this.accion_ajustes(accion.clone(), window, cx)
                });
            }
        })
        .child(etiqueta.to_string())
}

impl PrismaApp {
    pub fn abrir_ajustes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ajustes.borrador = self.preferencias.clone();
        self.ajustes.url.update(cx, |input, cx| {
            input.set_value(self.preferencias.servidor.clone(), window, cx)
        });
        self.ajustes.token.update(cx, |input, cx| {
            input.set_value(self.token.clone(), window, cx)
        });
        self.ajustes.abierto = true;
        self.ajustes.error = None;
        self.ajustes.aviso = None;
        self.modal_modelos = false;
        self.ajustes.confirma_eliminacion = None;
        self.refrescar_ajustes(cx);
        self.focus_modal.focus(window, cx);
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
    fn accion_ajustes(&mut self, accion: Accion, _window: &mut Window, cx: &mut Context<Self>) {
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        match accion {
            Accion::Pestana(pestana) => {
                self.ajustes.pestana = pestana;
                self.ajustes.confirma_eliminacion = None;
            }
            Accion::Modo(modo) if !bloqueado => {
                self.ajustes.borrador.modo = modo;
            }
            Accion::Tema(id) => {
                self.ajustes.borrador.tema = id.into();
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
            }
            Accion::Efectos => {
                self.ajustes.borrador.efectos = !self.ajustes.borrador.efectos;
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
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
            Accion::Guardar if !bloqueado => {
                let mut opciones = self.ajustes.borrador.clone();
                opciones.servidor = self.ajustes.url.read(cx).value().to_string();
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
            Accion::Enlace(url) => cx.open_url(url),
            Accion::Licencias => self.ajustes.licencias = !self.ajustes.licencias,
            _ => {}
        }
        cx.notify();
    }
    pub fn modal_ajustes(&mut self, entidad: &Entity<Self>, window: &Window) -> Stateful<Div> {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let fondo = entidad.clone();
        let escape = entidad.clone();
        let cuerpo = match self.ajustes.pestana {
            Pestana::Conexion => self.ajustes_conexion(entidad),
            Pestana::Apariencia => self.ajustes_apariencia(entidad),
            Pestana::Modelos => self.ajustes_modelos(entidad),
            Pestana::Acerca => self.ajustes_acerca(entidad),
        };
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme::hexa(p.shadow, 0.72))
            .id("ajustes-fondo")
            .on_click(move |_, _, cx| fondo.update(cx, |this, cx| this.cerrar_ajustes(cx)))
            .child(
                div()
                    .id("ajustes-dialogo")
                    .flex()
                    .flex_col()
                    .w((window.viewport_size().width - px(48.0)).min(px(780.0)))
                    .max_h((window.viewport_size().height - px(48.0)).max(px(120.0)))
                    .rounded(px(theme::RADIUS_LG))
                    .border_1()
                    .border_color(p.borde())
                    .bg(theme::hex(p.bg_modal))
                    .shadow(p.sombra_modal())
                    .track_focus(&self.focus_modal)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(move |evento, _, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| this.cerrar_ajustes(cx));
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .p_4()
                            .flex_shrink_0()
                            .child(titulo(p, "Ajustes"))
                            .child(boton(
                                p,
                                "ajustes-cerrar",
                                "Cerrar",
                                false,
                                false,
                                Accion::Cerrar,
                                entidad,
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .px_4()
                            .pb_3()
                            .flex_shrink_0()
                            .children(
                                [
                                    (Pestana::Conexion, "Conexión"),
                                    (Pestana::Apariencia, "Apariencia"),
                                    (Pestana::Modelos, "Modelos"),
                                    (Pestana::Acerca, "Acerca de"),
                                ]
                                .into_iter()
                                .map(|(pestana, etiqueta)| {
                                    boton(
                                        p,
                                        format!("ajustes-pestana-{etiqueta}"),
                                        etiqueta,
                                        self.ajustes.pestana == pestana,
                                        false,
                                        Accion::Pestana(pestana),
                                        entidad,
                                    )
                                }),
                            ),
                    )
                    .child(
                        div()
                            .id("ajustes-contenido")
                            .flex()
                            .flex_col()
                            .gap_4()
                            .min_h_0()
                            .px_4()
                            .pb_4()
                            .overflow_y_scrollbar()
                            .child(cuerpo),
                    )
                    .children(
                        self.ajustes
                            .ocupado
                            .iter()
                            .map(|aviso| texto(p, aviso.clone()).px_4().py_2()),
                    )
                    .children(self.ajustes.error.iter().map(|error| {
                        texto(p, error.clone())
                            .text_color(theme::hex(p.accent_rose))
                            .px_4()
                            .py_2()
                    }))
                    .children(self.ajustes.aviso.iter().map(|aviso| {
                        texto(p, aviso.clone())
                            .text_color(theme::hex(p.accent_emerald))
                            .px_4()
                            .py_2()
                    }))
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap_2()
                            .p_4()
                            .border_t_1()
                            .border_color(p.borde())
                            .flex_shrink_0()
                            .child(boton(
                                p,
                                "ajustes-cancelar",
                                "Cancelar",
                                false,
                                false,
                                Accion::Cerrar,
                                entidad,
                            ))
                            .child(boton(
                                p,
                                "ajustes-guardar",
                                "Guardar cambios",
                                true,
                                bloqueado,
                                Accion::Guardar,
                                entidad,
                            )),
                    ),
            )
    }
    fn ajustes_conexion(&self, entidad: &Entity<Self>) -> Div {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let remoto = self.ajustes.borrador.modo == Modo::Remoto;
        let dir = self.ajustes.directorio();
        let instalado =
            dir.join("realesrgan-ncnn-vulkan.exe").is_file() && dir.join("models").is_dir();
        div().flex().flex_col().gap_4()
            .child(texto(p, "Elige dónde procesar tus imágenes."))
            .child(div().flex().gap_2()
                .child(boton(p, "modo-local", "Esta PC", !remoto, bloqueado, Accion::Modo(Modo::Local), entidad).flex_1())
                .child(boton(p, "modo-remoto", "Servidor remoto", remoto, bloqueado, Accion::Modo(Modo::Remoto), entidad).flex_1()))
            .when_else(remoto, |vista| vista.child(grupo(p).child(titulo(p, "Servidor remoto"))
                .child(texto(p, "Dirección del servidor"))
                .child(Input::new(&self.ajustes.url).disabled(bloqueado).w_full())
                .child(texto(p, "Token de acceso"))
                .child(Input::new(&self.ajustes.token).mask_toggle().disabled(bloqueado).w_full())
                .child(div().flex().justify_end().child(boton(p, "probar-servidor", "Probar conexión", false, bloqueado, Accion::Probar, entidad)))
                .children(self.ajustes.salud.iter().map(|(url, salud)| {
                    texto(p, format!("{} · v{} · {}{}",
                        url, salud.version, if salud.status == "ready" { "Disponible" } else { "Servicio limitado" },
                        if salud.engine_ready && salud.models_ready { " · NCNN preparado" } else { "" }))
                        .text_color(theme::hex(if salud.status == "ready" { p.accent_emerald } else { p.accent_amber }))
                }))),
            |vista| vista.child(grupo(p).child(titulo(p, "Procesamiento local"))
                .child(texto(p, "NIS y AMD FSR 1 están integrados y no requieren descargar modelos."))
                .children(self.adaptadores.iter().map(|gpu| texto(p, gpu.clone())))
                .child(texto(p, if instalado { "NCNN Vulkan: instalado." } else { "NCNN Vulkan: no instalado." }))
                .child(texto(p, dir.to_string_lossy().into_owned()))
                .child(div().flex().flex_wrap().gap_2()
                    .child(boton(p, "motor-elegir", "Elegir directorio", false, bloqueado, Accion::ElegirMotor, entidad))
                    .child(boton(p, "motor-default", "Usar predeterminado", false, bloqueado, Accion::MotorPredeterminado, entidad))
                    .child(boton(p, "motor-instalar", if instalado { "Reinstalar motor" } else { "Instalar motor" }, true, bloqueado, Accion::InstalarMotor, entidad)))))
    }
    fn ajustes_apariencia(&self, entidad: &Entity<Self>) -> Div {
        let p = self.ajustes.borrador.tokens();
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(texto(
                p,
                "El tema se aplica también a los ajustes. Guarda los cambios para conservarlo.",
            ))
            .children(theme::TEMAS.iter().map(|tema| {
                let seleccionado = self.ajustes.borrador.tema == tema.id;
                let mut vista = grupo(p)
                    .child(titulo(p, tema.nombre))
                    .child(texto(p, tema.descripcion));
                vista = vista.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .children(
                            [
                                tema.tokens.bg_base,
                                tema.tokens.bg_surface_elevated,
                                tema.tokens.primary,
                                tema.tokens.accent_cyan,
                                tema.tokens.accent_pink,
                            ]
                            .into_iter()
                            .map(|color| {
                                div()
                                    .size(px(24.0))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(p.borde())
                                    .bg(theme::hex(color))
                            }),
                        )
                        .child(div().flex_1())
                        .child(boton(
                            p,
                            format!("tema-{}", tema.id),
                            if seleccionado {
                                "Seleccionado"
                            } else {
                                "Seleccionar"
                            },
                            seleccionado,
                            false,
                            Accion::Tema(tema.id),
                            entidad,
                        )),
                );
                vista
            }))
            .child(
                grupo(p).child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(titulo(p, "Efectos suaves"))
                                .child(texto(p, "Sombras y resplandores de apoyo.")),
                        )
                        .child(boton(
                            p,
                            "efectos",
                            if self.ajustes.borrador.efectos {
                                "Activados"
                            } else {
                                "Desactivados"
                            },
                            self.ajustes.borrador.efectos,
                            false,
                            Accion::Efectos,
                            entidad,
                        )),
                ),
            )
    }
    fn ajustes_modelos(&self, entidad: &Entity<Self>) -> Div {
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let mut filas = Vec::new();
        for modelo in models::MODELOS_BASE.iter().filter(|m| m.motor.is_none()) {
            let listo = self
                .ajustes
                .modelos
                .iter()
                .any(|m| m.id == modelo.id && m.listo);
            let mut fila = grupo(p).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(titulo(p, modelo.nombre.as_ref()))
                    .child(
                        texto(p, if listo { "Instalado" } else { "No instalado" }).text_color(
                            theme::hex(if listo { p.accent_emerald } else { p.text_dim }),
                        ),
                    ),
            );
            if !listo && servicios::descargable(modelo.id.as_ref()) {
                fila = fila.child(boton(
                    p,
                    format!("descargar-{}", modelo.id),
                    "Descargar",
                    false,
                    bloqueado,
                    Accion::Descargar(modelo.id.to_string()),
                    entidad,
                ));
            }
            filas.push(fila);
        }
        for modelo in models::MODELOS_COMUNIDAD {
            let presente = self.ajustes.modelos.iter().find(|m| m.id == modelo.id);
            let listo = presente.is_some_and(|m| m.listo);
            let mut fila = grupo(p)
                .child(titulo(p, modelo.nombre))
                .child(texto(p, modelo.descripcion))
                .child(texto(
                    p,
                    if listo {
                        "Instalado"
                    } else if presente.is_some() {
                        "Archivos incompletos"
                    } else {
                        "No instalado"
                    },
                ));
            if !listo && servicios::descargable(modelo.id) {
                fila = fila.child(boton(
                    p,
                    format!("descargar-{}", modelo.id),
                    "Descargar",
                    false,
                    bloqueado,
                    Accion::Descargar(modelo.id.into()),
                    entidad,
                ));
            } else if !listo {
                fila = fila.child(texto(
                    p,
                    "Disponible mediante importación de su pareja NCNN .param y .bin.",
                ));
            }
            if presente.is_some() {
                fila = fila.child(self.control_eliminar(p, &modelo.id, bloqueado, entidad));
            }
            filas.push(fila);
        }
        for modelo in self
            .ajustes
            .modelos
            .iter()
            .filter(|m| !m.protegido && !models::MODELOS_COMUNIDAD.iter().any(|c| c.id == m.id))
        {
            filas.push(
                grupo(p)
                    .child(titulo(p, &modelo.id))
                    .child(texto(
                        p,
                        if modelo.listo {
                            "Modelo importado · NCNN Vulkan"
                        } else {
                            "Modelo incompleto: falta .param o .bin"
                        },
                    ))
                    .child(self.control_eliminar(p, &modelo.id, bloqueado, entidad)),
            );
        }
        div().flex().flex_col().gap_3()
            .child(texto(p, "NIS y AMD FSR 1 están integrados. Para importar un modelo NCNN, coloca juntos sus archivos .param y .bin."))
            .child(div().flex().flex_wrap().gap_2()
                .child(boton(p, "modelos-importar", "Importar modelo", false, bloqueado, Accion::Importar, entidad))
                .child(boton(p, "modelos-carpeta", "Abrir carpeta", false, false, Accion::AbrirModelos, entidad))
                .child(boton(p, "modelos-refrescar", "Actualizar catálogo", false, bloqueado, Accion::Refrescar, entidad)))
            .children(filas)
    }
    fn control_eliminar(
        &self,
        p: Tokens,
        id: &str,
        bloqueado: bool,
        entidad: &Entity<Self>,
    ) -> Div {
        if self.ajustes.confirma_eliminacion.as_deref() == Some(id) {
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(texto(p, "¿Eliminar los archivos locales de este modelo?"))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(boton(
                            p,
                            format!("cancelar-{id}"),
                            "Cancelar",
                            false,
                            bloqueado,
                            Accion::CancelarEliminar,
                            entidad,
                        ))
                        .child(boton(
                            p,
                            format!("confirmar-{id}"),
                            "Eliminar archivos",
                            false,
                            bloqueado,
                            Accion::Eliminar(id.into()),
                            entidad,
                        )),
                )
        } else {
            div().child(boton(
                p,
                format!("eliminar-{id}"),
                "Eliminar",
                false,
                bloqueado,
                Accion::PedirEliminar(id.into()),
                entidad,
            ))
        }
    }
    fn ajustes_acerca(&self, entidad: &Entity<Self>) -> Div {
        let p = self.ajustes.borrador.tokens();
        div().flex().flex_col().gap_4()
            .child(grupo(p).child(titulo(p, &format!("Prisma Upscaler {VERSION_APP}")))
                .child(texto(p, "Escalado espacial y superresolución de imágenes."))
                .child(texto(p, "Desarrollado por Biglex J · Licencia MIT"))
                .child(div().flex().flex_wrap().gap_2().children([
                    ("Sitio oficial", "https://www.biglexj.com/"),
                    ("Código fuente", "https://github.com/biglexj/prisma-upscaler"),
                    ("Documentación", "https://github.com/biglexj/prisma-upscaler/blob/main/docs/DEPLOYMENT_GUIDE.md"),
                ].into_iter().map(|(etiqueta, url)| boton(p, format!("enlace-{etiqueta}"), etiqueta, false, false, Accion::Enlace(url), entidad)))))
            .child(grupo(p).child(titulo(p, "Apoyar el proyecto"))
                .child(div().flex().gap_2()
                    .child(boton(p, "apoyar-donaciones", "Donaciones", false, false, Accion::Enlace("https://www.biglexj.com/donaciones"), entidad))
                    .child(boton(p, "apoyar-cafe", "Buy Me a Coffee", false, false, Accion::Enlace("https://buymeacoffee.com/biglexj"), entidad))))
            .child(boton(p, "licencias", if self.ajustes.licencias { "Ocultar licencias" } else { "Licencias de terceros" },
                false, false, Accion::Licencias, entidad))
            .when(self.ajustes.licencias, |vista| vista.child(texto(p, include_str!("../../THIRD_PARTY_NOTICES.md")).text_size(px(11.0))))
    }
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
