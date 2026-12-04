use super::*;
use crate::{
    actualizaciones::{Estado as EstadoActualizacion, MENSAJE_SIN_ACTUALIZACIONES},
    theme::{self, Tokens},
    ui::app::{PrismaApp, VERSION_APP},
};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use std::time::Duration;

fn icono_acerca(ruta: &'static str, color: u32, tamano: f32) -> gpui::Svg {
    gpui::svg()
        .path(ruta)
        .size(px(tamano))
        .text_color(theme::hex(color))
}

fn etiqueta_acerca(p: Tokens, ruta: &'static str, contenido: &'static str, tamano_icono: f32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(14.0))
        .font_weight(FontWeight::BOLD)
        .text_color(theme::hex(p.text_main))
        .child(icono_acerca(ruta, p.primary, tamano_icono).flex_shrink_0())
        .child(contenido)
}

fn tarjeta_acerca(p: Tokens) -> Div {
    div()
        .w_full()
        .rounded(px(theme::RADIUS_LG))
        .border_1()
        .border_color(p.borde())
        .bg(theme::hex(p.bg_surface))
        .p(px(16.0))
        .flex()
        .flex_col()
}

fn pildora_acerca(
    contenido: impl Into<SharedString>,
    fondo: Hsla,
    texto_color: Hsla,
    borde: Option<Hsla>,
    negrita: bool,
) -> Div {
    div()
        .rounded_full()
        .bg(fondo)
        .when_some(borde, |d, c| d.border_1().border_color(c))
        .px(px(10.0))
        .py(px(2.0))
        .text_size(px(12.0))
        .font_weight(if negrita {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(texto_color)
        .child(contenido.into())
}

fn enlace_acerca(
    p: Tokens,
    id: impl Into<ElementId>,
    etiqueta: &'static str,
    icono_el: AnyElement,
    url: &'static str,
    entidad: &Entity<PrismaApp>,
) -> Stateful<Div> {
    let entidad = entidad.clone();
    div()
        .id(id)
        .cursor(CursorStyle::PointingHand)
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(theme::RADIUS_SM))
        .bg(theme::hex(p.bg_surface_elevated))
        .border_1()
        .border_color(p.borde())
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme::hex(p.text_main))
        .hover(move |s| {
            s.bg(theme::hex(p.bg_surface_hover))
                .border_color(theme::hex(p.primary))
        })
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(Accion::Enlace(url), window, cx)
            });
        })
        .child(icono_el)
        .child(etiqueta)
}

impl PrismaApp {
    /// Diálogo flotante independiente «Acerca de».
    pub fn modal_acerca(&mut self, entidad: &Entity<Self>, window: &mut Window) -> Stateful<Div> {
        let p = self.tokens();
        let fondo = entidad.clone();
        let escape = entidad.clone();
        let viewport = window.viewport_size();
        let ancho = px(660.0).min((viewport.width - px(48.0)).max(px(1.0)));
        let compacto = ancho < px(480.0);
        let licencias = self.ajustes.licencias;
        let encabezado = match (licencias, compacto) {
            (true, _) => "Licencias de terceros",
            (false, true) => "Acerca de",
            (false, false) => "Acerca de Prisma Upscaler",
        };
        let icono_cabecera = if licencias {
            burbuja(IconName::ShieldCheck, p.primary, 34.0)
                .flex_shrink_0()
                .into_any_element()
        } else {
            icono_acerca("icons/acerca-info.svg", p.primary, 18.0)
                .flex_shrink_0()
                .into_any_element()
        };
        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(crate::ui::fondo_dialogo(self.fondo_modal.as_ref(), p))
            .id("acerca-fondo")
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                fondo.update(cx, |this, cx| this.cerrar_acerca(window, cx));
            })
            .child({
                let dialogo = div()
                    .id("acerca-dialogo")
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .p(px(24.0))
                    .w(ancho)
                    .max_h((viewport.height - px(40.0)).max(px(120.0)))
                    .rounded(px(theme::RADIUS_XL))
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
                            escape.update(cx, |this, cx| {
                                if this.ajustes.licencias {
                                    this.accion_ajustes(Accion::Licencias, window, cx);
                                } else {
                                    this.cerrar_acerca(window, cx);
                                }
                            });
                            cx.stop_propagation();
                        }
                    })
                    .child(
                        div()
                            .w_full()
                            .h(px(3.0))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(theme::hex(p.primary)),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .min_w_0()
                                            .gap(px(8.0))
                                            .child(icono_cabecera)
                                            .child(
                                                div()
                                                    .text_size(px(18.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(theme::hex(p.text_main))
                                                    .truncate()
                                                    .child(encabezado),
                                            ),
                                    )
                                    .when(!licencias, |cabecera| {
                                        cabecera.child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(theme::hex(p.text_muted))
                                                .child("Información del producto, licencia y canales oficiales"),
                                        )
                                    }),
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
                    .child(div().w_full().h(px(1.0)).flex_shrink_0().bg(p.borde()))
                    .child(
                        div()
                            .id(if licencias { "licencias-contenido" } else { "acerca-contenido" })
                            .w_full()
                            .min_w_0()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .child(if licencias {
                                contenido_licencias(p)
                            } else {
                                self.ajustes_acerca(entidad, compacto)
                            }),
                    )
                    .when(licencias, |dialogo| {
                        dialogo
                            .child(div().w_full().h(px(1.0)).flex_shrink_0().bg(p.borde()))
                            .child(
                                div()
                                    .flex()
                                    .justify_end()
                                    .flex_shrink_0()
                                    .child(boton(
                                        p,
                                        "licencias-volver",
                                        "Volver a Acerca de",
                                        None,
                                        Estilo::Secundaria,
                                        false,
                                        Accion::Licencias,
                                        entidad,
                                    )),
                            )
                    });
                if self.ajustes.animar_acerca {
                    dialogo
                        .with_animation(
                            "entrada-acerca",
                            Animation::new(Duration::from_millis(250))
                                .with_easing(|progreso| 1.0 - (1.0 - progreso).powi(3)),
                            |panel, progreso| {
                                panel
                                    .relative()
                                    .top(px(6.0 * (1.0 - progreso)))
                                    .opacity(progreso)
                            },
                        )
                        .into_any_element()
                } else {
                    dialogo.into_any_element()
                }
            })
    }

    pub(super) fn ocultar_actualizacion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.actualizacion.estado, EstadoActualizacion::Instalando) {
            self.actualizacion.panel = false;
            self.focus_modal.focus(window, cx);
            cx.notify();
        }
    }

    fn mensaje_actualizacion(&self) -> String {
        use EstadoActualizacion::*;
        let publicacion = self.actualizacion.publicacion.as_deref();
        let total = publicacion.map_or(0, |publicacion| publicacion.instalador.bytes);
        match &self.actualizacion.estado {
            Inicial => format!("Versión instalada · v{VERSION_APP}"),
            Buscando => "Buscando actualizaciones…".into(),
            SinActualizaciones => MENSAJE_SIN_ACTUALIZACIONES.into(),
            Posterior(version) => {
                if cfg!(debug_assertions) {
                    format!("Versión de desarrollo · publicada v{version}")
                } else {
                    format!("Estás en la última versión · v{VERSION_APP}")
                }
            }
            SinInstalador(version) => format!("v{version} publicada · Instalador sin verificar"),
            Disponible => publicacion.map_or_else(String::new, |publicacion| {
                format!("v{} disponible · {} · fuente oficial", publicacion.version, valor_bytes(total))
            }),
            Descargando(bytes) => format!("Descargando · {} de {}", valor_bytes(*bytes), valor_bytes(total)),
            Pausando(_) => "Pausando descarga…".into(),
            Pausada(bytes) => format!("En pausa · {} de {}", valor_bytes(*bytes), valor_bytes(total)),
            Verificando => "Verificando descarga…".into(),
            Lista => publicacion.map_or_else(|| "Lista para instalar".into(), |publicacion| {
                format!("v{} lista para instalar", publicacion.version)
            }),
            Instalando => "Abriendo el instalador de Windows…".into(),
            ErrorConsulta(error) | ErrorDescarga(error) | ErrorInstalacion(error) => error.clone(),
        }
    }

    fn tarjeta_actualizacion(&self, entidad: &Entity<Self>) -> Div {
        use EstadoActualizacion::*;
        let p = self.tokens();
        let (texto_boton, icono_boton, accion, primario) = match self.actualizacion.estado {
            Inicial | Buscando | SinActualizaciones | Posterior(_) | SinInstalador(_) => (
                "Buscar actualizaciones",
                Some(IconName::RefreshCw),
                Accion::BuscarActualizacion,
                false,
            ),
            ErrorConsulta(_) => (
                "Reintentar",
                Some(IconName::RefreshCw),
                Accion::BuscarActualizacion,
                false,
            ),
            Disponible => ("Actualizar", None, Accion::DescargarActualizacion, true),
            Pausada(_) => ("Reanudar", None, Accion::DescargarActualizacion, true),
            Lista => ("Instalar", None, Accion::VerActualizacion, true),
            Descargando(_) | Pausando(_) | Verificando | Instalando => {
                ("Ver progreso", None, Accion::VerActualizacion, false)
            }
            ErrorDescarga(_) | ErrorInstalacion(_) => {
                ("Reintentar", None, Accion::VerActualizacion, false)
            }
        };
        let notas = self
            .actualizacion
            .publicacion
            .as_ref()
            .and_then(|publicacion| publicacion.notas.as_deref());
        tarjeta_acerca(p)
            .gap(px(8.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.0))
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme::hex(p.text_main))
                                    .child(
                                        icono_acerca(
                                            "icons/acerca-actualizaciones.svg",
                                            p.primary,
                                            16.0,
                                        )
                                        .flex_shrink_0(),
                                    )
                                    .child("Actualizaciones"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::hex(p.text_muted))
                                    .child(self.mensaje_actualizacion()),
                            ),
                    )
                    .child(
                        boton(
                            p,
                            "actualizacion-accion",
                            texto_boton,
                            icono_boton,
                            if primario {
                                Estilo::Primaria
                            } else {
                                Estilo::Secundaria
                            },
                            matches!(self.actualizacion.estado, Buscando),
                            accion,
                            entidad,
                        )
                        .h(px(34.0))
                        .flex_shrink_0(),
                    ),
            )
            .when_some(notas.filter(|_| matches!(self.actualizacion.estado, Disponible)), |tarjeta, notas| {
                tarjeta.child(texto_dim(p, notas))
            })
    }

    pub fn panel_actualizacion(&self, entidad: &Entity<Self>, window: &Window) -> Stateful<Div> {
        use EstadoActualizacion::*;
        let p = self.tokens();
        let cerrar = entidad.clone();
        let (etiqueta_boton, accion, deshabilitado) = match self.actualizacion.estado {
            Descargando(_) => ("Pausar", Accion::PausarActualizacion, false),
            Pausando(_) => ("Pausando…", Accion::PausarActualizacion, true),
            Verificando => ("Verificando…", Accion::PausarActualizacion, true),
            Pausada(_) => ("Reanudar", Accion::DescargarActualizacion, false),
            Lista => ("Instalar y cerrar Prisma", Accion::InstalarActualizacion, self.procesando || self.ajustes.ocupado.is_some()),
            Instalando => ("Abriendo instalador…", Accion::InstalarActualizacion, true),
            ErrorDescarga(_) | ErrorInstalacion(_) => ("Reintentar", Accion::DescargarActualizacion, false),
            _ => ("Actualizar", Accion::DescargarActualizacion, false),
        };
        let total = self.actualizacion.publicacion.as_ref().map_or(0, |p| p.instalador.bytes);
        let progreso = match self.actualizacion.estado {
            Descargando(bytes) | Pausando(bytes) | Pausada(bytes) if total > 0 => Some(bytes as f32 / total as f32),
            Verificando | Lista | Instalando => Some(1.0),
            _ => None,
        };
        let ocupado = matches!(self.actualizacion.estado, Instalando);
        let etiqueta_cerrar = if matches!(self.actualizacion.estado, Descargando(_) | Pausando(_) | Verificando) {
            "Ocultar"
        } else {
            "Volver"
        };
        let fondo = entidad.clone();
        div().id("actualizacion-fondo").absolute().inset_0().occlude().flex().items_center().justify_center()
            .child(crate::ui::fondo_dialogo(self.fondo_modal.as_ref(), p))
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                fondo.update(cx, |this, cx| this.ocultar_actualizacion(window, cx));
            })
            .child(
                div().id("actualizacion-panel").occlude().track_focus(&self.focus_modal)
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .capture_key_down(move |evento, window, cx| {
                        if evento.keystroke.key == "escape" {
                            cerrar.update(cx, |this, cx| this.ocultar_actualizacion(window, cx));
                            cx.stop_propagation();
                        }
                    })
                    .w(ancho_dialogo(window.viewport_size().width, 0.45, 440.0, 520.0))
                    .max_h((window.viewport_size().height - px(48.0)).max(px(1.0)))
                    .flex().flex_col().rounded(px(theme::RADIUS_LG)).border_1()
                    .border_color(p.borde()).bg(theme::hex(p.bg_modal)).shadow(p.sombra_modal())
                    .overflow_hidden()
                    .child(acento_dialogo(p))
                    .child(div().id("actualizacion-contenido").flex().flex_col().gap_3().p_5().overflow_y_scrollbar()
                        .child(div().flex().items_center().justify_between().gap_3()
                            .child(etiqueta(p, IconName::RefreshCw, "Actualización de Prisma Upscaler"))
                            .when(!ocupado, |fila| fila.child(boton_icono(p, "actualizacion-cerrar",
                                IconName::X, etiqueta_cerrar, Accion::OcultarActualizacion, entidad))))
                        .when_some(self.actualizacion.publicacion.as_ref(), |panel, publicacion| {
                            panel.child(texto_dim(p, format!("Versión v{}", publicacion.version)))
                        })
                        .child(texto(p, self.mensaje_actualizacion()))
                        .when_some(progreso, |panel, avance| panel
                            .child(div().h(px(6.0)).w_full().rounded_full()
                                .overflow_hidden().bg(theme::hex(p.bg_surface_elevated))
                                .child(div().h_full().w(relative(avance.clamp(0.0, 1.0))).bg(theme::hex(p.primary))))
                            .child(texto_dim(p, format!("{:.0} %", avance * 100.0))))
                        .when(matches!(self.actualizacion.estado, Lista) && deshabilitado, |panel| {
                            panel.child(texto_dim(p, "Espera a que termine el trabajo en curso para instalar."))
                        })
                        .child(div().flex().flex_wrap().justify_end().gap_2()
                            .child(boton(p, "actualizacion-volver", etiqueta_cerrar, None, Estilo::Secundaria,
                                ocupado, Accion::OcultarActualizacion, entidad))
                            .child(boton(p, "actualizacion-panel-accion", etiqueta_boton, None, Estilo::Primaria,
                                deshabilitado, accion, entidad)))),
            )
    }

    /// Contenido de «Acerca de»: datos del producto y canales de apoyo.
    fn ajustes_acerca(&self, entidad: &Entity<Self>, compacto: bool) -> Div {
        let p = self.tokens();
        let tarjetas_apoyo = if compacto {
            div().w_full().flex().flex_col().gap(px(8.0))
        } else {
            div().w_full().flex().flex_row().gap(px(12.0))
        }
        .child(apoyo(
            p,
            "icons/acerca-corazon.svg",
            "Donaciones Oficiales",
            "Yape, Plin y transferencias directas",
            p.accent_pink,
            DONACIONES,
            entidad,
        ))
        .child(apoyo(
            p,
            "icons/acerca-cafe.svg",
            "Buy Me a Coffee",
            "Apoyo para café y servidores",
            p.accent_amber,
            CAFE,
            entidad,
        ));
        let licencias_entidad = entidad.clone();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                tarjeta_acerca(p).child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(16.0))
                        .child(
                            img("branding/prisma-upscaler.png")
                                .size(px(56.0))
                                .flex_shrink_0()
                                .rounded(px(theme::RADIUS_MD)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_size(px(18.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::hex(p.text_main))
                                        .truncate()
                                        .child("Prisma Upscaler"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(theme::hex(p.text_muted))
                                        .child("Amplía tus imágenes con aceleración por GPU."),
                                )
                                .child(
                                    div()
                                        .pt(px(4.0))
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(pildora_acerca(
                                            format!("v{VERSION_APP}"),
                                            theme::hexa(p.primary, 0.18),
                                            theme::hex(p.primary),
                                            None,
                                            true,
                                        ))
                                        .child(pildora_acerca(
                                            "Windows 64-bit",
                                            theme::hexa(p.info, 0.14),
                                            theme::hex(p.info),
                                            None,
                                            false,
                                        ))
                                        .child(pildora_acerca(
                                            "Licencia MIT",
                                            theme::hexa(p.accent_emerald, 0.15),
                                            theme::hex(p.accent_emerald),
                                            None,
                                            false,
                                        ))
                                        .child(pildora_acerca(
                                            "biglexj © 2026",
                                            theme::hex(p.bg_surface_elevated),
                                            theme::hex(p.text_muted),
                                            Some(p.borde()),
                                            false,
                                        )),
                                ),
                        ),
                ),
            )
            .child(self.tarjeta_actualizacion(entidad))
            .child(
                tarjeta_acerca(p)
                    .gap(px(12.0))
                    .child(etiqueta_acerca(
                        p,
                        "icons/acerca-corazon.svg",
                        "Apoyo y comunidad",
                        15.0,
                    ))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::hex(p.text_muted))
                            .child("Gracias por usar Prisma Upscaler. Puedes apoyar su desarrollo."),
                    )
                    .child(tarjetas_apoyo)
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(enlace_acerca(
                                p,
                                "enlace-sitio",
                                "biglexj.com",
                                gpui::svg()
                                    .path("icons/biglexj-symbol.svg")
                                    .size(px(13.0))
                                    .text_color(theme::hex(p.text_muted))
                                    .into_any_element(),
                                SITIO,
                                entidad,
                            ))
                            .child(enlace_acerca(
                                p,
                                "enlace-github",
                                "@biglexj",
                                icono(IconName::Github, p.text_muted, 14.0).into_any_element(),
                                GITHUB,
                                entidad,
                            ))
                            .child(enlace_acerca(
                                p,
                                "enlace-repo",
                                "Repositorio",
                                icono(IconName::ExternalLink, p.text_muted, 13.0)
                                    .into_any_element(),
                                REPOSITORIO,
                                entidad,
                            ))
                            .child(enlace_acerca(
                                p,
                                "enlace-reportes",
                                "Reportar un problema",
                                icono(IconName::Bug, p.text_muted, 13.0).into_any_element(),
                                "https://biglexj.com/feedback?origin=app&app=prisma-upscaler&platform=windows",
                                entidad,
                            )),
                    ),
            )
            .child(
                div().w_full().flex().flex_col().gap(px(8.0)).child(
                    div()
                        .id("licencias")
                        .cursor(CursorStyle::PointingHand)
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme::hex(p.text_main))
                        .hover(move |s| s.text_color(theme::hex(p.primary)))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            licencias_entidad.update(cx, |this, cx| {
                                this.accion_ajustes(Accion::Licencias, window, cx)
                            });
                        })
                        .child(icono(IconName::ChevronRight, p.text_muted, 14.0))
                        .child(icono(IconName::ShieldCheck, p.text_muted, 14.0))
                        .child("Licencias y componentes de terceros"),
                ),
            )
    }

    /// Confirmación de eliminación de un modelo local.
    pub(super) fn control_eliminar(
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

pub(super) fn repositorio(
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
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(Accion::Enlace(url), window, cx)
            })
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
    ruta_icono: &'static str,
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
        .cursor(CursorStyle::PointingHand)
        .flex_1()
        .min_w_0()
        .rounded(px(theme::RADIUS_MD))
        .bg(theme::hexa(color, 0.14))
        .border_1()
        .border_color(theme::hexa(color, 0.32))
        .px(px(12.0))
        .py(px(12.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .hover(move |estilo| estilo.bg(theme::hexa(color, 0.22)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            entidad.update(cx, |this, cx| {
                this.accion_ajustes(Accion::Enlace(url), window, cx)
            })
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .size(px(32.0))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(theme::hexa(color, 0.18))
                        .child(icono_acerca(ruta_icono, color, 16.0)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme::hex(p.text_main))
                                .truncate()
                                .child(nombre.to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(12.0))
                                .text_color(theme::hex(p.text_muted))
                                .truncate()
                                .child(descripcion.to_string()),
                        ),
                ),
        )
        .child(icono(IconName::ExternalLink, p.text_muted, 14.0))
}
