use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Icon, Side,
    button::{Button, ButtonVariants},
    menu::{DropdownMenu, PopupMenuItem},
    scroll::ScrollableElement,
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{Context, Entity, StatefulInteractiveElement};
use crate::{config, dialogo, servicios, theme};
use super::*;

// --- Cabecera ----------------------------------------------------------------

impl PrismaApp {
    pub(crate) fn gpu_detectada(&self) -> Option<&str> {
        let adaptador = self.adaptadores.first()?.as_str();
        Some(adaptador.rsplit_once(" (").map_or(adaptador, |(nombre, _)| nombre))
    }

    fn seleccionar_motor(&mut self, direccion: Option<&str>, cx: &mut Context<Self>) {
        if self.procesando || self.ajustes.ocupado.is_some() {
            return;
        }
        let mut preferencias = self.preferencias.clone();
        let resultado = if let Some(direccion) = direccion {
            preferencias.buscar_servidor(direccion)
                .ok_or_else(|| "No se encontró el servidor guardado.".to_string())
                .and_then(config::ServidorRemoto::leer_token)
                .map(|token| {
                    preferencias.modo = config::Modo::Remoto;
                    preferencias.servidor = direccion.to_string();
                    token
                })
        } else {
            preferencias.modo = config::Modo::Local;
            Ok(String::new())
        };
        match resultado.and_then(|token| config::guardar(&preferencias).map(|_| token)) {
            Ok(token) => {
                self.preferencias = preferencias;
                self.token = token;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    pub(crate) fn registrar_salud_servidor(
        &mut self,
        direccion: &str,
        salud: Option<&servicios::Salud>,
    ) {
        let estado = self.estado_servidores.entry(direccion.into()).or_default();
        estado.responde = Some(salud.is_some());
        if let Some(salud) = salud {
            estado.identidad = salud.identidad(direccion);
        }
    }

    pub(crate) fn refrescar_servidores_remotos(&mut self, cx: &mut Context<Self>) {
        for servidor in &self.preferencias.servidores {
            let direccion = servidor.direccion.clone();
            let estado = self.estado_servidores.entry(direccion.clone()).or_default();
            if estado.consultando {
                continue;
            }
            estado.consultando = true;
            let runtime = self.runtime.clone();
            cx.spawn(async move |this, cx| {
                let url = direccion.clone();
                let salud = runtime.spawn(async move { servicios::comprobar_servidor(&url).await })
                    .await.ok().and_then(Result::ok);
                let _ = this.update(cx, |this, cx| {
                    this.registrar_salud_servidor(&direccion, salud.as_ref());
                    if let Some(estado) = this.estado_servidores.get_mut(&direccion) {
                        estado.consultando = false;
                    }
                    cx.notify();
                });
            }).detach();
        }
    }

    fn menu_motores(&self, indicador: Stateful<Div>, entidad: &Entity<Self>, local: bool) -> AnyElement {
        let servidores = self.preferencias.servidores.clone();
        if servidores.len() + usize::from(local) < 2 {
            let entidad = entidad.clone();
            return indicador.on_click(move |_, window, cx| {
                entidad.update(cx, |this, cx| this.abrir_config_motor(window, cx));
            }).into_any_element();
        }

        let al_abrir = entidad.clone();
        let entidad = entidad.clone();
        let ancho_medido = self.ancho_selector_motor.clone();
        let ancho_menu = self.ancho_selector_motor.clone();
        let remoto = self.preferencias.modo == config::Modo::Remoto;
        let activo = self.preferencias.servidor.clone();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let total_items = usize::from(local) + servidores.len() + 1;
        let indicador_con_medida = indicador
            .relative()
            .child(Icon::new(IconName::ChevronDown).size(px(12.0)))
            .child(
                canvas(
                    move |limites, _, _| {
                        ancho_medido.set(limites.size.width);
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        Button::new("selector-motor")
            .text()
            .compact()
            .rounded(px(theme::RADIUS_MD))
            .child(indicador_con_medida)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, window, cx| {
                let altura = altura_menu_motores(total_items, true, window.rem_size());
                let ancho = ancho_menu.get().max(px(248.0));
                menu = menu.min_w(ancho).max_w(ancho.max(px(420.0))).max_h(altura)
                    .scrollable(total_items > MAX_MOTORES_VISIBLES).check_side(Side::Right);
                if local {
                    let entidad = entidad.clone();
                    menu = menu.item(PopupMenuItem::new("Motor local · Windows")
                        .icon(IconName::Monitor)
                        .checked(!remoto)
                        .disabled(bloqueado)
                        .on_click(move |_, _, cx| {
                            entidad.update(cx, |this, cx| this.seleccionar_motor(None, cx))
                        }));
                }
                for servidor in &servidores {
                    let direccion = servidor.direccion.clone();
                    let etiqueta = entidad.read(cx).etiqueta_servidor(&direccion);
                    let entidad = entidad.clone();
                    menu = menu.item(PopupMenuItem::new(etiqueta)
                        .icon(IconName::Globe)
                        .checked(remoto && direccion == activo)
                        .disabled(bloqueado)
                        .on_click(move |_, _, cx| {
                            entidad.update(cx, |this, cx| this.seleccionar_motor(Some(&direccion), cx))
                        }));
                }
                let entidad = entidad.clone();
                menu.separator().item(PopupMenuItem::new("Ajustes de Motor")
                    .icon(IconName::Cpu)
                    .on_click(move |_, window, cx| {
                        entidad.update(cx, |this, cx| this.abrir_config_motor(window, cx))
                    }))
            })
            .on_open_change(move |abierto, _, cx| {
                if *abierto {
                    al_abrir.update(cx, |this, cx| this.refrescar_servidores_remotos(cx));
                }
            })
            .into_any_element()
    }

    fn etiqueta_servidor(&self, direccion: &str) -> String {
        let estado = self.estado_servidores.get(direccion);
        let mut etiqueta = estado
            .and_then(|estado| estado.identidad.clone())
            .unwrap_or_else(|| format!("Remoto · {direccion}"));
        if estado.is_some_and(|estado| estado.responde == Some(false)) {
            etiqueta.push_str(" · Sin conexión");
        }
        etiqueta
    }

    /// Cabecera de la aplicación, equivalente a `components/Header.tsx`.
    pub(super) fn cabecera(&self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let remoto = self.preferencias.modo == config::Modo::Remoto;
        let local = self.motor_instalado || !self.adaptadores.is_empty();
        let estado_remoto = self.estado_servidores.get(&self.preferencias.servidor);
        let sin_conexion = remoto && estado_remoto.is_some_and(|estado| estado.responde == Some(false));
        let color_estado = if remoto {
            if sin_conexion { paleta.accent_amber } else { paleta.info }
        } else if local {
            paleta.accent_emerald
        } else {
            paleta.accent_rose
        };
        let corto = self.gpu_detectada().unwrap_or("Sin GPU").to_string();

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
                                .bg(theme::hexa(paleta.accent_amber, 0.12))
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
            .child({
                let indicador = div()
                    .id("estado-motor")
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(34.0))
                    .gap_2()
                    .rounded(px(theme::RADIUS_MD))
                    .px_3()
                    .border_1()
                    .border_color(theme::hexa(color_estado, 0.25))
                    .bg(theme::hexa(color_estado, 0.08))
                    .cursor(gpui_kit::CursorStyle::PointingHand)
                    .hover(move |s| {
                        s.bg(theme::hexa(color_estado, 0.16))
                            .border_color(theme::hexa(color_estado, 0.45))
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
                            .child(if sin_conexion {
                                "Sin conexión"
                            } else if remoto {
                                "Servidor remoto"
                            } else if local {
                                "Motor local"
                            } else {
                                "Sin Motor"
                            }),
                    )
                    .child(chip_con_icon(
                        IconName::Cpu,
                        if remoto {
                            estado_remoto.and_then(|estado| estado.identidad.as_deref())
                                .unwrap_or(&self.preferencias.servidor)
                        } else {
                            &corto
                        },
                        paleta.accent_cyan,
                    ));
                self.menu_motores(indicador, entidad, local)
            })
            .child(crate::ajustes::acceso_acerca(paleta, entidad))
            .child(crate::ajustes::acceso(paleta, entidad))
    }
}

// --- Panel lateral -----------------------------------------------------------

impl PrismaApp {
    /// Panel de pasos, equivalente a `components/Sidebar.tsx`.
    pub(super) fn barra_lateral(&mut self, entidad: &Entity<PrismaApp>, animar: bool) -> impl IntoElement {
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
                "PNG, JPG y WebP".to_string()
            };

            div().flex().flex_col().gap_2()
                .child(encabezado_paso(paleta, "Paso 1", seleccion))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .h(px(56.0))
                        .w_full()
                        .px_3()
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
                        .child(icono_selector(paleta, icono))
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
                                .when(!self.modo_lotes || seleccionado, |texto| {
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
                        .h(px(56.0))
                        .w_full()
                        .px_3()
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
                                this.preparar_fondo_modal(ModalObjetivo::Modelos, window, cx);
                            });
                        })
                        .child(icono_selector(paleta, modelo.categoria.icono()))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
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
                self.imagen.is_some() && self.carga_imagen.is_none()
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
                        .bg(if habilitado || procesando {
                            theme::hex(paleta.primary)
                        } else {
                            theme::tinte(paleta.bg_surface_elevated, paleta.primary, 0.18)
                        })
                        .when(!habilitado && !procesando, |boton| {
                            boton
                                .border_1()
                                .border_color(theme::hexa(paleta.primary, 0.50))
                        })
                        .cursor(if habilitado {
                            gpui_kit::CursorStyle::PointingHand
                        } else {
                            gpui_kit::CursorStyle::Arrow
                        })
                        .id("paso4-ejecutar")
                        .when(habilitado, |boton| {
                            boton
                                .hover(|estilo| estilo.bg(theme::hex(paleta.primary_hover)))
                                .active(|estilo| estilo.bg(theme::hex(paleta.primary_pressed)))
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
                                .text_color(theme::hex(if habilitado || procesando {
                                    paleta.on_accent
                                } else {
                                    paleta.text_muted
                                }))
                                .child(indicador_destello(
                                    IconName::Sparkles,
                                    theme::hex(if habilitado || procesando {
                                        paleta.on_accent
                                    } else {
                                        paleta.text_muted
                                    }),
                                    px(16.0),
                                    procesando && animar,
                                ))
                                .child(match (procesando, modo_lotes) {
                                    (true, true) => "Procesando lote…".into(),
                                    (true, false) => "Inferencia en GPU…".into(),
                                    (false, true) => format!("Procesar lote ({escala}x)"),
                                    (false, false) => format!("Upscayl! 🚀 ({escala}x)"),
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


const MIN_MOTORES_VISIBLES: usize = 2;
const MAX_MOTORES_VISIBLES: usize = 5;

pub(super) fn altura_menu_motores(total_items: usize, con_separador: bool, rem: gpui::Pixels) -> gpui::Pixels {
    let visibles = total_items.clamp(MIN_MOTORES_VISIBLES, MAX_MOTORES_VISIBLES);
    let separador_visible = con_separador && total_items <= MAX_MOTORES_VISIBLES;
    let hijos = visibles + usize::from(separador_visible);
    let padding_vertical = rem * 0.5;
    let alto_items = rem * (1.625 * visibles as f32);
    let gaps = rem * (0.125 * hijos.saturating_sub(1) as f32);
    let alto_separador = if separador_visible {
        rem * 0.25 + px(2.0)
    } else {
        px(0.0)
    };
    padding_vertical + alto_items + gaps + alto_separador
}

