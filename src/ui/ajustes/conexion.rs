use super::*;
use crate::{
    config::{self, Modo},
    models,
    theme::{self, Tokens},
    ui::app::PrismaApp,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::{input::Input, scroll::ScrollableElement};
use gpui_kit::prelude::FluentBuilder;

impl PrismaApp {
    /// Diálogo de ajustes, equivalente a `components/SettingsModal.tsx`.
    pub fn modal_ajustes(
        &mut self,
        entidad: &Entity<Self>,
        window: &mut Window,
        cx: &App,
    ) -> Stateful<Div> {
        let p = self.ajustes.borrador.tokens();
        let fondo = entidad.clone();
        let escape = entidad.clone();
        let ancho = ancho_dialogo(window.viewport_size().width, 0.60, 720.0, 940.0);
        let cuerpo = match self.ajustes.pestana {
            Pestana::Conexion => self.ajustes_conexion(entidad, cx),
            Pestana::Apariencia => self.ajustes_apariencia(entidad, cx),
            Pestana::Modelos => self.ajustes_modelos(entidad, ancho),
        };
        let total_modelos = models::MODELOS_BASE.len() + models::MODELOS_COMUNIDAD.len();
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(crate::ui::fondo_dialogo(self.fondo_modal.as_ref(), p))
            .id("ajustes-fondo")
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                fondo.update(cx, |this, cx| this.cerrar_ajustes(window, cx));
            })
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
                    .occlude()
                    .track_focus(&self.focus_modal)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(move |evento, window, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| this.cerrar_ajustes(window, cx));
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
                            .children(
                                self.ajustes
                                    .ocupado
                                    .iter()
                                    .filter(|aviso| {
                                        self.ajustes.borrador.modo != Modo::Remoto
                                            || aviso.as_str() != COMPROBANDO_SERVIDOR
                                    })
                                    .map(|aviso| alerta(p, IconName::Loader, aviso, p.info)),
                            )
                            .children(self.ajustes.error.iter().map(|error| {
                                alerta(p, IconName::TriangleAlert, error, p.accent_rose)
                            }))
                            .children(self.ajustes.aviso.iter().map(|aviso| {
                                alerta(p, IconName::CircleCheck, aviso, p.accent_emerald)
                            }))
                            .child(cuerpo),
                    )
                    // Pie con el cierre del diálogo (los ajustes se guardan automáticamente).
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_end()
                            .px_5()
                            .py_4()
                            .border_t_1()
                            .border_color(p.borde())
                            .flex_shrink_0()
                            .child(boton(
                                p,
                                "ajustes-cerrar-pie",
                                "Cerrar",
                                None,
                                Estilo::Secundaria,
                                false,
                                Accion::Cerrar,
                                entidad,
                            )),
                    ),
            )
    }

    /// Pestaña de configuración: modalidad de operación y motor local.
    fn ajustes_conexion(&self, entidad: &Entity<Self>, cx: &App) -> Div {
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
                "Procesa imágenes con la GPU de esta PC o delega el reescalado a un servidor Linux.",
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
                |vista| vista.child(self.tarjeta_remota(p, bloqueado, entidad, cx)),
                |vista| vista.child(self.tarjeta_motor(p, bloqueado, entidad)),
            )
    }

    /// Tarjeta del motor local, equivalente a `.local-engine-card`.
    fn tarjeta_motor(&self, p: Tokens, bloqueado: bool, entidad: &Entity<Self>) -> Div {
        let dir = self.ajustes.directorio();
        let instalado = self.ajustes.motor_borrador_instalado;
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
                                    .child(sub_titulo(p, "Motor de IA · NCNN"))
                                    .child(texto_dim(
                                        p,
                                        if instalado {
                                            "Usa Vulkan para ejecutar los modelos neuronales."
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
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(etiqueta(p, IconName::Cpu, "GPU detectada"))
                    .child(chip(
                        self.gpu_detectada().unwrap_or("Sin adaptador detectado"),
                        p.info,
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
                                .child(etiqueta(p, IconName::FolderOpen, "Carpeta del motor"))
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
                                .justify_end()
                                .gap_2()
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
                                    Input::new(&self.ajustes.daemon_url)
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
    fn tarjeta_remota(&self, p: Tokens, bloqueado: bool, entidad: &Entity<Self>, cx: &App) -> Div {
        let direccion = self.ajustes.url.read(cx).value();
        let foco_direccion = self.ajustes.url.read(cx).focus_handle(cx);
        div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(sub_titulo(p, "Servidores remotos"))
                            .child(boton(
                                p, "servidor-agregar", "Agregar servidor", Some(IconName::Plus),
                                Estilo::Secundaria, bloqueado, Accion::AgregarServidor, entidad,
                            )),
                    )
                    .children(self.ajustes.borrador.servidores.iter().enumerate().map(|(indice, servidor)| {
                        let elegido = self.ajustes.servidor_en_edicion.as_ref() == Some(&servidor.direccion);
                        boton(
                            p,
                            ("servidor-guardado", indice),
                            &servidor.direccion,
                            Some(if elegido { IconName::Check } else { IconName::Globe }),
                            if elegido { Estilo::Activo } else { Estilo::Secundaria },
                            bloqueado,
                            Accion::EditarServidor(servidor.direccion.clone()),
                            entidad,
                        )
                        .justify_start()
                        .truncate()
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(
                        p,
                        IconName::Server,
                        "Dirección del servidor",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .items_start()
                            .child(
                                div()
                                    .id("campo-direccion-servidor")
                                    .flex_1()
                                    .min_w_0()
                                    .when(!bloqueado, |campo| {
                                        campo.cursor(CursorStyle::IBeam).on_click(move |_, window, cx| {
                                            if !foco_direccion.is_focused(window) {
                                                foco_direccion.focus(window, cx);
                                            }
                                        })
                                    })
                                    .child(Styled::h(
                                        Input::new(&self.ajustes.url).disabled(bloqueado).w_full(),
                                        px(35.0),
                                    )),
                            )
                            .child(boton(
                                p,
                                "probar-remoto",
                                "Probar",
                                Some(IconName::RefreshCw),
                                Estilo::Secundaria,
                                bloqueado || direccion.trim().is_empty(),
                                Accion::Probar,
                                entidad,
                            )),
                    )
                    .child(texto(p, "Usa la IP o el nombre del servidor y su puerto.")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(
                        p,
                        IconName::Key,
                        "Token de autenticación",
                    ))
                    .child(
                        Input::new(&self.ajustes.token)
                            .mask_toggle()
                            .disabled(bloqueado)
                            .w_full(),
                    ),
            )
            .child(self.tarjeta_estado(p, &direccion))
    }

    /// Estado de la conexión al servidor remoto.
    fn tarjeta_estado(&self, p: Tokens, direccion: &str) -> Div {
        let direccion = config::normalizar_servidor(direccion).ok();
        let resultado = self
            .ajustes
            .salud
            .as_ref()
            .filter(|(url, _)| direccion.as_ref() == Some(url))
            .map(|(_, resultado)| resultado);
        let (titulo, detalle, color) = match resultado {
            None if self.ajustes.ocupado.as_deref() == Some(COMPROBANDO_SERVIDOR) => (
                COMPROBANDO_SERVIDOR,
                "Esperando la respuesta del servidor.",
                p.info,
            ),
            Some(Ok(salud)) if salud.status == "ready" => (
                "Servidor conectado",
                "Listo para procesar imágenes.",
                p.accent_emerald,
            ),
            Some(Ok(_)) => (
                "Servidor conectado",
                "El motor o los modelos aún no están listos.",
                p.accent_amber,
            ),
            Some(Err(error)) => (
                "No se pudo comprobar la conexión",
                error.as_str(),
                p.accent_amber,
            ),
            None => (
                "Conexión sin comprobar",
                "Pulsa Probar para verificar la dirección.",
                p.info,
            ),
        };
        let salud = resultado.and_then(|resultado| resultado.as_ref().ok());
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
                            .bg(theme::hex(color)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(sub_titulo(p, titulo))
                            .child(texto(p, detalle)),
                    ),
            )
            .when_some(salud, |vista, salud| {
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
