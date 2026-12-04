//! Ajustes nativos: conexión, apariencia, modelos y datos del producto.
use crate::{
    config::{self, Modo, Preferencias},
    dialogo, engine, models, servicios,
    theme::{self, Tokens},
    ui::app::{ModalObjetivo, PrismaApp},
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{input::InputState, tooltip::Tooltip};
use gpui_kit::*;
use std::{future::Future, path::PathBuf};

mod acerca;
mod apariencia;
mod conexion;
mod widgets;
use widgets::*;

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
    EditarServidor(String),
    AgregarServidor,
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
    Cerrar,
    CerrarAcerca,
    BuscarActualizacion,
    DescargarActualizacion,
    PausarActualizacion,
    VerActualizacion,
    OcultarActualizacion,
    InstalarActualizacion,
    Enlace(&'static str),
    Licencias,
}
pub struct Ajustes {
    pub abierto: bool,
    pub pestana: Pestana,
    pub borrador: Preferencias,
    pub url: Entity<InputState>,
    pub(super) daemon_url: Entity<InputState>,
    pub token: Entity<InputState>,
    pub(super) servidor_en_edicion: Option<String>,
    pub(super) token_inicial: String,
    pub plantilla_nombre: Entity<InputState>,
    pub ocupado: Option<String>,
    pub error: Option<String>,
    pub aviso: Option<String>,
    pub(super) salud: Option<(String, Result<servicios::Salud, String>)>,
    pub modelos: Vec<servicios::ArchivoModelo>,
    pub motor_borrador_instalado: bool,
    pub confirma_eliminacion: Option<String>,
    pub licencias: bool,
    pub(super) animar_acerca: bool,
    /// `true` con las opciones avanzadas del daemon local desplegadas.
    pub avanzado: bool,
}
impl Ajustes {
    pub fn new(
        preferencias: &Preferencias,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        Self {
            abierto: false,
            pestana: Pestana::Conexion,
            borrador: preferencias.clone(),
            url: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Ej. http://servidor:8085")
            }),
            daemon_url: cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(preferencias.daemon_local.clone())
            }),
            token: cx.new(|cx| {
                InputState::new(window, cx)
                    .masked(true)
                    .placeholder("Token del servidor")
            }),
            servidor_en_edicion: None,
            token_inicial: String::new(),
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
            motor_borrador_instalado: false,
            confirma_eliminacion: None,
            licencias: false,
            animar_acerca: false,
            avanzado: false,
        }
    }
    pub(super) fn directorio(&self) -> PathBuf {
        self.borrador
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor)
    }
}


impl PrismaApp {
    pub fn abrir_ajustes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.abrir_ajustes_en(Pestana::Apariencia, window, cx);
    }
    pub fn abrir_config_motor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.abrir_ajustes_en(Pestana::Conexion, window, cx);
    }
    pub(super) fn abrir_ajustes_en(&mut self, pestana: Pestana, window: &mut Window, cx: &mut Context<Self>) {
        self.ajustes.pestana = pestana;
        self.ajustes.borrador = self.preferencias.clone();
        self.ajustes.error = None;
        self.ajustes.daemon_url.update(cx, |input, cx| {
            input.set_value(self.preferencias.daemon_local.clone(), window, cx)
        });
        let servidor_guardado = self.preferencias.buscar_servidor(&self.preferencias.servidor)
            .map(|servidor| servidor.direccion.clone());
        self.editar_servidor(servidor_guardado, window, cx);
        self.ajustes.plantilla_nombre.update(cx, |input, cx| {
            input.set_value(self.preferencias.plantilla_nombre.clone(), window, cx)
        });
        self.ajustes.aviso = None;
        self.ajustes.avanzado = false;
        self.modal_modelos = false;
        self.modal_acerca = false;
        let dir_prefs = self
            .preferencias
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor);
        if self.ajustes.directorio() == dir_prefs {
            self.ajustes.modelos = self.archivos_modelo.clone();
            self.ajustes.motor_borrador_instalado = self.motor_instalado;
        }
        self.ajustes.confirma_eliminacion = None;
        self.refrescar_ajustes(cx);
        self.preparar_fondo_modal(ModalObjetivo::Ajustes, window, cx);
    }

    pub(super) fn editar_servidor(&mut self, direccion: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let token = direccion.as_deref()
            .and_then(|direccion| self.ajustes.borrador.buscar_servidor(direccion))
            .map(config::ServidorRemoto::leer_token)
            .transpose();
        match token {
            Ok(token) => {
                let token = token.unwrap_or_default();
                self.ajustes.servidor_en_edicion = direccion.clone();
                self.ajustes.token_inicial = token.clone();
                self.ajustes.salud = None;
                self.ajustes.url.update(cx, |input, cx| {
                    input.set_value(direccion.unwrap_or_default(), window, cx)
                });
                self.ajustes.token.update(cx, |input, cx| input.set_value(token, window, cx));
            }
            Err(error) => self.ajustes.error = Some(error),
        }
    }

    pub(super) fn guardar_borrador(&self, cx: &App) -> Result<(Preferencias, String), String> {
        let mut opciones = self.ajustes.borrador.clone();
        opciones.plantilla_nombre = self.ajustes.plantilla_nombre.read(cx).value().to_string();
        opciones.daemon_local = self.ajustes.daemon_url.read(cx).value().to_string();
        if opciones.daemon_local.trim().is_empty() {
            opciones.daemon_local = config::SERVIDOR_LOCAL.into();
        }
        if opciones.modo == Modo::Local {
            opciones.validar()?;
            config::guardar(&opciones)?;
            return Ok((opciones, String::new()));
        }

        let direccion = config::normalizar_servidor(&self.ajustes.url.read(cx).value())?;
        let anterior = self.ajustes.servidor_en_edicion.as_deref();
        let cambio_direccion = anterior != Some(direccion.as_str());
        if cambio_direccion && opciones.buscar_servidor(&direccion).is_some() {
            return Err("Esta dirección ya está guardada. Elige el servidor en la lista.".into());
        }
        if cambio_direccion {
            opciones.servidores.retain(|servidor| Some(servidor.direccion.as_str()) != anterior);
        }
        opciones.servidor = direccion;
        opciones.validar()?;
        let servidor = opciones.buscar_servidor(&opciones.servidor)
            .ok_or("No se encontró el perfil del servidor remoto.")?;
        let token_guardado = servidor.leer_token()?;
        let mut token = self.ajustes.token.read(cx).value().to_string();
        if cambio_direccion && token == self.ajustes.token_inicial {
            token.clear();
        }
        if token != token_guardado {
            servidor.guardar_token(&token)?;
            if let Err(error) = config::guardar(&opciones) {
                if let Err(restauracion) = servidor.guardar_token(&token_guardado) {
                    return Err(format!("{error} {restauracion}"));
                }
                return Err(error);
            }
        } else {
            config::guardar(&opciones)?;
        }
        Ok((opciones, token))
    }
    pub fn abrir_acerca(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.ajustes.licencias = false;
        self.ajustes.animar_acerca =
            self.preferencias.efectos && !cx.reduce_motion() && animaciones_del_sistema();
        self.ajustes.abierto = false;
        self.modal_modelos = false;
        self.preparar_fondo_modal(ModalObjetivo::Acerca, window, cx);
    }
    pub(super) fn cerrar_acerca(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.modal_acerca = false;
        self.actualizacion.panel = false;
        self.ajustes.licencias = false;
        self.limpiar_fondo_modal(Some(window), cx);
        cx.notify();
    }
    pub(super) fn refrescar_ajustes(&mut self, cx: &mut Context<Self>) {
        let dir_ajustes = self.ajustes.directorio();
        let dir_prefs = self
            .preferencias
            .directorio_motor
            .clone()
            .unwrap_or_else(engine::directorio_motor);
        let runtime = self.runtime.clone();
        cx.spawn(async move |this, cx| {
            let dir_ajustes_consulta = dir_ajustes.clone();
            let consulta = runtime
                .spawn_blocking(move || {
                    let comprobar = |dir: &std::path::Path| {
                        let instalado = dir.join("realesrgan-ncnn-vulkan.exe").is_file()
                            && dir.join("models").is_dir();
                        let modelos = servicios::modelos(dir);
                        (instalado, modelos)
                    };
                    let (instalado_prefs, modelos_prefs) = comprobar(&dir_prefs);
                    let (instalado_ajustes, modelos_ajustes) = if dir_ajustes_consulta == dir_prefs {
                        (instalado_prefs, modelos_prefs.clone())
                    } else {
                        comprobar(&dir_ajustes_consulta)
                    };
                    (
                        instalado_prefs,
                        modelos_prefs,
                        instalado_ajustes,
                        modelos_ajustes,
                    )
                })
                .await;

            let Ok((instalado_prefs, modelos_prefs, instalado_ajustes, modelos_ajustes)) =
                consulta
            else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if this.ajustes.directorio() == dir_ajustes {
                    this.ajustes.motor_borrador_instalado = instalado_ajustes;
                    match modelos_ajustes {
                        Ok(modelos) => this.ajustes.modelos = modelos,
                        Err(error) => this.ajustes.error = Some(error),
                    }
                }
                this.motor_instalado = instalado_prefs;
                match modelos_prefs {
                    Ok(modelos) => {
                        this.archivos_modelo = modelos;
                        if models::modelo_base(this.modelo.id.as_ref()).is_none()
                            && !this
                                .archivos_modelo
                                .iter()
                                .any(|m| m.id == this.modelo.id && m.listo)
                        {
                            this.modelo = models::modelo_por_defecto();
                        }
                    }
                    Err(error) => this.ajustes.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
    }
    fn auto_guardar_ajustes(&mut self, cx: &App) {
        if self.procesando || self.ajustes.ocupado.is_some() {
            return;
        }
        match self.guardar_borrador(cx) {
            Ok((opciones, token)) => {
                self.preferencias = opciones;
                self.token = token;
                self.ajustes.error = None;
            }
            Err(error) => {
                if !(self.ajustes.borrador.modo == Modo::Remoto
                    && self.ajustes.url.read(cx).value().trim().is_empty())
                {
                    self.ajustes.error = Some(error);
                }
            }
        }
    }

    pub(super) fn cerrar_ajustes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.procesando && self.ajustes.ocupado.is_none() {
            if let Ok((opciones, token)) = self.guardar_borrador(cx) {
                let cambio_conexion = opciones.modo != self.preferencias.modo
                    || opciones.servidor != self.preferencias.servidor
                    || opciones.directorio_motor != self.preferencias.directorio_motor;
                self.preferencias = opciones;
                self.token = token;
                if cambio_conexion {
                    self.refrescar_ajustes(cx);
                    self.refrescar_servidores_remotos(cx);
                }
            }
        }
        self.ajustes.abierto = false;
        self.ajustes.confirma_eliminacion = None;
        self.limpiar_fondo_modal(Some(window), cx);
        theme::aplicar(self.preferencias.tokens(), cx);
        cx.notify();
    }
    pub(super) fn tarea_ajustes(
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
    pub(super) fn accion_ajustes(&mut self, accion: Accion, window: &mut Window, cx: &mut Context<Self>) {
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        match accion {
            Accion::Pestana(pestana) => {
                self.ajustes.pestana = pestana;
                self.ajustes.confirma_eliminacion = None;
            }
            Accion::Modo(modo) if !bloqueado && modo != self.ajustes.borrador.modo => {
                self.ajustes.borrador.modo = modo;
                self.auto_guardar_ajustes(cx);
                if modo == Modo::Remoto {
                    self.refrescar_servidores_remotos(cx);
                }
            }
            Accion::EditarServidor(direccion) if !bloqueado => {
                self.ajustes.error = None;
                self.editar_servidor(Some(direccion), window, cx);
                if self.ajustes.borrador.modo == Modo::Remoto {
                    self.auto_guardar_ajustes(cx);
                    self.refrescar_servidores_remotos(cx);
                }
            }
            Accion::AgregarServidor if !bloqueado => {
                self.ajustes.error = None;
                self.editar_servidor(None, window, cx);
                self.ajustes.url.read(cx).focus_handle(cx).focus(window, cx);
            }
            Accion::Tema(id) => {
                self.ajustes.borrador.tema = id.into();
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
                self.auto_guardar_ajustes(cx);
            }
            Accion::ModoColor(modo_color) => {
                self.ajustes.borrador.modo_color = modo_color;
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
                self.auto_guardar_ajustes(cx);
            }
            Accion::Efectos => {
                self.ajustes.borrador.efectos = !self.ajustes.borrador.efectos;
                theme::aplicar(self.ajustes.borrador.tokens(), cx);
                self.auto_guardar_ajustes(cx);
            }
            Accion::Avanzado => {
                self.ajustes.avanzado = !self.ajustes.avanzado;
            }
            Accion::ElegirMotor if !bloqueado => {
                match dialogo::elegir_carpeta("Directorio del motor NCNN Vulkan") {
                    Ok(Some(dir)) => {
                        self.ajustes.borrador.directorio_motor = Some(dir);
                        self.auto_guardar_ajustes(cx);
                        self.refrescar_ajustes(cx);
                    }
                    Ok(None) => {}
                    Err(error) => self.ajustes.error = Some(error),
                }
            }
            Accion::MotorPredeterminado if !bloqueado => {
                self.ajustes.borrador.directorio_motor = None;
                self.auto_guardar_ajustes(cx);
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
                let input = if self.ajustes.borrador.modo == Modo::Local {
                    &self.ajustes.daemon_url
                } else {
                    &self.ajustes.url
                };
                let url = input.read(cx).value();
                self.ajustes.error = None;
                self.ajustes.aviso = None;
                self.ajustes.salud = None;
                match config::normalizar_servidor(&url) {
                    Err(error) => self.ajustes.error = Some(error),
                    Ok(url) => {
                        self.ajustes.ocupado = Some(COMPROBANDO_SERVIDOR.into());
                        let runtime = self.runtime.clone();
                        cx.spawn(async move |this, cx| {
                            let destino = url.clone();
                            let resultado = runtime
                                .spawn(async move { servicios::comprobar_servidor(&destino).await })
                                .await;
                            let _ = this.update(cx, |this, cx| {
                                this.ajustes.ocupado = None;
                                let resultado = resultado.unwrap_or_else(|_| {
                                    Err("La comprobación se interrumpió.".into())
                                });
                                if let Err(error) = &resultado {
                                    if !this.ajustes.abierto {
                                        this.error = Some(error.clone());
                                    } else if this.ajustes.borrador.modo == Modo::Local {
                                        this.ajustes.error = Some(error.clone());
                                    }
                                }
                                if this.ajustes.borrador.modo == Modo::Remoto {
                                    this.registrar_salud_servidor(&url, resultado.as_ref().ok());
                                }
                                this.ajustes.salud = Some((url, resultado));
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
                self.auto_guardar_ajustes(cx);
            }
            Accion::Cerrar => self.cerrar_ajustes(window, cx),
            Accion::CerrarAcerca => self.cerrar_acerca(window, cx),
            Accion::BuscarActualizacion => self.buscar_actualizacion(true, cx),
            Accion::DescargarActualizacion => self.descargar_actualizacion(cx),
            Accion::PausarActualizacion => self.pausar_actualizacion(cx),
            Accion::VerActualizacion => {
                self.actualizacion.panel = true;
                self.focus_modal.focus(window, cx);
                cx.notify();
            }
            Accion::OcultarActualizacion => self.ocultar_actualizacion(window, cx),
            Accion::InstalarActualizacion => self.instalar_actualizacion(cx),
            Accion::Enlace(url) => cx.open_url(url),
            Accion::Licencias => {
                self.ajustes.licencias = !self.ajustes.licencias;
                self.focus_modal.focus(window, cx);
            }
            _ => {}
        }
        cx.notify();
    }
}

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
        .on_click(move |_, window, cx| entidad.update(cx, |this, cx| this.abrir_acerca(window, cx)))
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
