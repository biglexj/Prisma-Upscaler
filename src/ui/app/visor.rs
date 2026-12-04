use std::borrow::Cow;
use gpui_kit::assets::IconName;
use gpui_kit::component::{Icon, tooltip::Tooltip};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{Context, Entity, ExternalPaths, MouseButton, StatefulInteractiveElement};
use crate::{config, engine, servicios, theme, ui::visor::VistaImagen};
use super::*;

// --- Área principal ----------------------------------------------------------

impl PrismaApp {
    /// Área de trabajo: zona de selección o comparador.
    pub(super) fn area_principal(&mut self, entidad: &Entity<PrismaApp>, animar: bool) -> impl IntoElement {
        let area = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col();

        if self.modo_lotes {
            return area
                .p(px(theme::RELLENO))
                .child(self.aviso_error())
                .child(if self.lote.carpeta.is_none() && self.lote.elementos.is_empty() {
                    self.zona_lote(entidad).into_any_element()
                } else {
                    self.vista_lote(entidad).into_any_element()
                });
        }
        if let Some(carga) = &self.carga_imagen {
            return area.child(self.vista_cargando(&carga.nombre, animar, entidad));
        }
        if self.imagen.is_none() {
            return area
                .p(px(theme::RELLENO))
                .child(self.aviso_error())
                .child(self.zona_seleccion(entidad));
        }

        area.when(self.error.is_some(), |area| {
            area.child(div().px_4().pt_2().child(self.aviso_error()))
        })
            .child(self.comparador(entidad))
    }

    fn vista_cargando(
        &self,
        nombre: &SharedString,
        animar: bool,
        entidad: &Entity<Self>,
    ) -> Stateful<Div> {
        let p = self.tokens();
        let icono = indicador_procesando(IconName::Loader, theme::hex(p.primary), px(20.0), animar);
        self.destino_de_imagen(div().id("visor-cargando"), entidad)
            .flex_1()
            .flex()
            .items_center()
            .justify_center()
            .px_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .min_w_0()
                    .max_w_full()
                    .px_5()
                    .py_4()
                    .rounded(px(12.0))
                    .border_1()
                    .border_color(p.borde())
                    .bg(theme::hex(p.bg_surface))
                    .child(icono)
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child("Cargando imagen…"),
                    )
                    .child(texto_secundario(p, nombre).max_w_full().truncate()),
            )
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

    fn etiqueta_motor_visor(&self) -> &'static str {
        if self.preferencias.modo == config::Modo::Remoto {
            "Servidor remoto"
        } else if self.modelo.es_neural() && self.motor_instalado {
            "NCNN · Vulkan"
        } else if self.modelo.es_neural() {
            "NCNN sin instalar"
        } else if self.adaptadores.is_empty() {
            "GPU no detectada"
        } else {
            "GPU local"
        }
    }

    fn tarjeta_seleccion(
        &self,
        zona: Stateful<Div>,
        entidad: &Entity<PrismaApp>,
        icono: IconName,
        titulo: &'static str,
        subtitulo: &'static str,
        chips: Vec<Div>,
        boton_id: &'static str,
        boton_texto: &'static str,
    ) -> Div {
        let paleta = self.tokens();
        let explorar = entidad.clone();

        div().flex_1().flex().items_center().justify_center().child(
            zona.group("dropzone")
                .cursor(gpui_kit::CursorStyle::PointingHand)
                .w_full()
                .max_w(px(520.0))
                .rounded(px(24.0))
                .border_2()
                .border_dashed()
                .border_color(theme::hexa(paleta.on_overlay, 0.12))
                .px_8()
                .py_12()
                .flex()
                .flex_col()
                .items_center()
                .gap_3()
                .bg(theme::hexa(paleta.on_overlay, 0.01))
                // Al pasar el ratón por encima, el borde se enciende.
                .hover(|style| {
                    style
                        .border_color(theme::hex(paleta.primary))
                        .bg(theme::tinte(paleta.bg_base, paleta.primary, 0.04))
                        .shadow(paleta.resplandor(paleta.primary, 0.15, 36.0))
                })
                .on_click(move |_, _, cx| {
                    explorar.update(cx, |this, cx| this.seleccionar_imagen(cx));
                })
                // Burbuja con el icono principal.
                .child(
                    div()
                        .size(px(80.0))
                        .rounded_full()
                        .bg(theme::tinte(paleta.bg_base, paleta.primary, 0.1))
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
                        .child(icono),
                )
                .child(
                    div()
                        .text_size(px(20.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(theme::hex(paleta.text_main))
                        .child(titulo),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(theme::hex(paleta.text_muted))
                        .child(subtitulo),
                )
                .child(div().flex().flex_row().gap_2().children(chips))
                // Botón para abrir el explorador de archivos o carpetas.
                .child(
                    div()
                        .id(boton_id)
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
                        .child(boton_texto),
                ),
        )
    }

    /// Zona de selección inicial, equivalente a `components/DropZone.tsx`.
    ///
    /// Acepta el arrastre de archivos desde el explorador y el botón
    /// "Explorar archivos"; el borde punteado se enciende al pasar el ratón
    /// o al soltar un archivo encima.
    fn zona_seleccion(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let zona = self.destino_de_imagen(div().id("dropzone"), entidad);
        let chips = vec![
            chip_con_icon(
                IconName::Clipboard,
                "Presiona Ctrl+V para pegar",
                paleta.text_muted,
            ),
            chip_con_icon(IconName::Image, "Hasta 100 MB", paleta.text_muted),
            chip_con_icon(IconName::Zap, self.etiqueta_motor_visor(), paleta.accent_cyan),
        ];
        self.tarjeta_seleccion(
            zona,
            entidad,
            IconName::Upload,
            "Selecciona una imagen",
            "Selecciona o arrastra y suelta una imagen PNG, JPG, JPEG o WEBP.",
            chips,
            "dropzone-explorar",
            "Explorar archivos",
        )
    }

    /// Zona de selección inicial simplificada para el modo por lotes.
    fn zona_lote(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let soltar = entidad.clone();
        let zona = div()
            .id("dropzone-lote")
            .drag_over::<ExternalPaths>(move |estilo, rutas, _, _| {
                if rutas.0.iter().any(|ruta| ruta.is_dir()) {
                    estilo.border_2().border_color(theme::hex(paleta.primary))
                } else {
                    estilo
                }
            })
            .on_drop::<ExternalPaths>(move |rutas, _, cx| {
                if let Some(carpeta) = rutas.0.iter().find(|ruta| ruta.is_dir()) {
                    soltar.update(cx, |this, cx| this.cargar_lote(carpeta, cx));
                }
            });
        let chips = vec![
            chip_con_icon(
                IconName::Image,
                "PNG, JPG, JPEG o WEBP",
                paleta.text_muted,
            ),
            chip_con_icon(IconName::Zap, self.etiqueta_motor_visor(), paleta.accent_cyan),
        ];
        self.tarjeta_seleccion(
            zona,
            entidad,
            IconName::FolderOpen,
            "Selecciona una carpeta",
            "Selecciona o arrastra y suelta una carpeta con imágenes.",
            chips,
            "dropzone-lote-explorar",
            "Explorar carpetas",
        )
    }

    fn destino_de_imagen(&self, zona: Stateful<Div>, entidad: &Entity<Self>) -> Stateful<Div> {
        if self.procesando {
            return zona;
        }
        let p = self.tokens();
        let soltar = entidad.clone();
        zona.drag_over::<ExternalPaths>(move |estilo, rutas, _, _| {
            if rutas.0.iter().any(|ruta| es_imagen(ruta)) {
                estilo.border_2().border_color(theme::hex(p.primary))
            } else {
                estilo
            }
        })
        .on_drop::<ExternalPaths>(move |rutas, _, cx| {
            soltar.update(cx, |this, cx| {
                if this.procesando {
                    return;
                }
                let imagenes = rutas.0.iter().filter(|ruta| es_imagen(ruta)).cloned().collect();
                this.preparar_imagen(imagenes, cx);
            });
        })
    }

    /// Comparador antes/después, equivalente a `components/ImageComparator.tsx`.
    fn comparador(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let original = self.previsualizacion.clone().unwrap();
        let mejorada = self.previsualizacion_resultado.clone();

        let limites = self.limites_comparador;
        let vp_w = limites.size.width;
        let marco = self.vista_imagen.marco(
            limites.size,
            self.dimensiones.unwrap_or((1, 1)),
            self.preferencias.rellenar_visor,
        );
        let visible = marco.intersect(&Bounds {
            origin: Point::default(),
            size: limites.size,
        });
        let corte = visible.origin.x + visible.size.width * self.slider;
        let ancho_cortado = (corte - marco.origin.x).clamp(px(0.0), marco.size.width);
        let hay_resultado = self.resultado.is_some() && mejorada.is_some();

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
        if let Some(imagen) = mejorada {
            recortada = recortada.child(
                div()
                    .absolute()
                    .left(-ancho_cortado)
                    .top_0()
                    .child(img(imagen).w(marco.size.width).h(marco.size.height)),
            );
        }

        const GRUPO_DIVISOR: &str = "comparador-divisor";
        let lado_asa = px(40.0);
        let ancho_divisor = px(2.0);
        let margen_asa = px(4.0);
        let izquierda_asa = (corte - lado_asa / 2.0)
            .min(vp_w - lado_asa - margen_asa)
            .max(margen_asa);
        let izquierda_divisor = (corte - ancho_divisor / 2.0)
            .max(visible.origin.x)
            .min((visible.right() - ancho_divisor).max(visible.origin.x));
        let color_activo = theme::hex(paleta.accent_cyan);
        let divisor = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(izquierda_divisor - izquierda_asa)
            .w(ancho_divisor)
            .bg(rgb(0xffffff))
            .group_hover(GRUPO_DIVISOR, move |s| s.bg(color_activo));

        // El tirador queda fuera del recorte de la imagen para que se pueda
        // agarrar entero incluso con el divisor en los extremos.
        let arrastrando_divisor = matches!(self.arrastre_visor, Some(ArrastreVisor::Divisor));
        let fondo_asa_activo = theme::hex(paleta.primary_hover);
        let asa = div()
            .absolute()
            .top((visible.size.height - lado_asa) / 2.0)
            .left_0()
            .size(lado_asa)
            .rounded(px(12.0))
            .bg(if arrastrando_divisor {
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
            .top(visible.origin.y)
            .h(visible.size.height)
            .left(izquierda_asa)
            .w(lado_asa)
            .group(GRUPO_DIVISOR)
            .cursor(CursorStyle::ResizeLeftRight)
            .child(divisor)
            .child(asa);
        let zona_asa = Bounds {
            origin: point(izquierda_asa, visible.center().y - lado_asa / 2.0),
            size: size(lado_asa, lado_asa),
        };
        let visor = self.destino_de_imagen(
            self.interaccion_visor(entidad, visible, zona_asa, corte),
            entidad,
        );

        div()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .id("comparador-imagen")
            .track_focus(&self.foco_visor)
            .capture_key_down({
                let entidad = entidad.clone();
                move |evento, _, cx| entidad.update(cx, |this, cx| this.teclado_visor(evento, cx))
            })
            .child(self.barra_comparador(entidad))
            .child(
                visor
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .bg(theme::hex(paleta.bg_viewer))
                    // Mide el área real tras colocar la barra y los avisos.
                    .child(
                        canvas(
                            {
                                let entidad = entidad.downgrade();
                                move |nuevos_limites, _, cx| {
                                    if nuevos_limites != limites {
                                        cx.defer(move |cx| {
                                            let _ = entidad.update(cx, |this, cx| {
                                                this.limites_comparador = nuevos_limites;
                                                cx.notify();
                                            });
                                        });
                                    }
                                }
                            },
                            |_, (), _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(marco.origin.x)
                            .top(marco.origin.y)
                            .w(marco.size.width)
                            .h(marco.size.height)
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .overflow_hidden()
                                    .child(base)
                                    .when(hay_resultado, |imagen| imagen.child(recortada)),
                            ),
                    )
                    .when(hay_resultado && visible.size.width > px(0.0) && visible.size.height > px(0.0), |visor| {
                        visor.child(control)
                    })
                    .child(
                        div()
                            .absolute()
                            .bottom(px(16.0))
                            .left(px(16.0))
                            .child(distintivo_visor(
                                paleta,
                                "IMAGEN CARGADA",
                                theme::hexa(paleta.on_overlay, 0.18),
                            )),
                    )
                    .when_some(self.resultado.as_ref(), |visor, resultado| {
                        visor.child(
                            div()
                                .absolute()
                                .bottom(px(16.0))
                                .right(px(16.0))
                                .child(distintivo_visor(
                                    paleta,
                                    format!("{}x ULTRA HD", resultado.escala),
                                    theme::hexa(paleta.accent_cyan, 0.65),
                                )),
                        )
                    }),
            )
            .child(self.pie_comparador(entidad))
    }

    fn interaccion_visor(
        &self,
        entidad: &Entity<Self>,
        visible: Bounds<Pixels>,
        asa: Bounds<Pixels>,
        corte: Pixels,
    ) -> Stateful<Div> {
        let limites = self.limites_comparador;
        let cursor = match self.arrastre_visor {
            Some(ArrastreVisor::Imagen { .. }) => CursorStyle::ClosedHand,
            Some(ArrastreVisor::Divisor) => CursorStyle::ResizeLeftRight,
            None if self.vista_imagen.zoom > 1.0 || self.preferencias.rellenar_visor => {
                CursorStyle::OpenHand
            }
            None if self.resultado.is_some() => CursorStyle::ResizeLeftRight,
            None => CursorStyle::Arrow,
        };
        let posicion_divisor = move |x: Pixels| {
            ((x - limites.origin.x - visible.origin.x) / visible.size.width.max(px(1.0)))
                .clamp(0.0, 1.0)
        };
        let mut visor = div()
            .id("visor-imagen")
            .cursor(cursor)
            .on_scroll({
                let entidad = entidad.clone();
                move |evento, window, cx| {
                    let delta = evento.delta.pixel_delta(px(16.0)).y;
                    if delta == px(0.0) {
                        return;
                    }
                    cx.stop_propagation();
                    entidad.update(cx, |this, cx| {
                        this.foco_visor.focus(window, cx);
                        let factor = if delta > px(0.0) { 1.16 } else { 1.0 / 1.16 };
                        this.vista_imagen.cambiar_zoom(
                            this.vista_imagen.zoom * factor,
                            evento.position - limites.center(),
                        );
                        cx.notify();
                    });
                }
            })
            .on_mouse_move({
                let entidad = entidad.clone();
                move |evento, _, cx| {
                    entidad.update(cx, |this, cx| {
                        match &mut this.arrastre_visor {
                            Some(ArrastreVisor::Divisor)
                                if evento.pressed_button == Some(MouseButton::Left) =>
                            {
                                this.slider = posicion_divisor(evento.position.x);
                            }
                            Some(ArrastreVisor::Imagen { boton, posicion })
                                if evento.pressed_button == Some(*boton) =>
                            {
                                this.vista_imagen.desplazamiento =
                                    this.vista_imagen.desplazamiento + (evento.position - *posicion);
                                *posicion = evento.position;
                            }
                            Some(_) => this.arrastre_visor = None,
                            None => return,
                        }
                        cx.notify();
                    });
                }
            });

        for boton in [MouseButton::Left, MouseButton::Middle, MouseButton::Right] {
            let pulsar = entidad.clone();
            let soltar = entidad.clone();
            let finalizar = move |_: &MouseUpEvent, _: &mut Window, cx: &mut App| {
                soltar.update(cx, |this, cx| {
                    let activo = match &this.arrastre_visor {
                        Some(ArrastreVisor::Divisor) => boton == MouseButton::Left,
                        Some(ArrastreVisor::Imagen { boton: activo, .. }) => boton == *activo,
                        None => false,
                    };
                    if activo {
                        this.arrastre_visor = None;
                        cx.notify();
                    }
                });
            };
            visor = visor
                .on_mouse_down(boton, move |evento, window, cx| {
                    pulsar.update(cx, |this, cx| {
                        this.foco_visor.focus(window, cx);
                        let punto = evento.position - limites.origin;
                        let comparando = this.resultado.is_some() && visible.size.width > px(0.0);
                        let sobre_divisor = comparando
                            && (asa.contains(&punto)
                                || (visible.contains(&punto)
                                    && (punto.x - corte).abs() <= px(8.0)));
                        let forzar_pan = boton != MouseButton::Left
                            || evento.modifiers.shift
                            || evento.modifiers.alt;
                        if evento.click_count == 2 && !forzar_pan && !sobre_divisor {
                            let zoom = if this.vista_imagen.zoom > 1.0 { 1.0 } else { 2.0 };
                            this.vista_imagen.cambiar_zoom(zoom, evento.position - limites.center());
                            this.arrastre_visor = None;
                        } else if forzar_pan
                            || (!sobre_divisor
                                && (this.vista_imagen.zoom > 1.0 || this.preferencias.rellenar_visor))
                        {
                            this.arrastre_visor = Some(ArrastreVisor::Imagen {
                                boton,
                                posicion: evento.position,
                            });
                        } else if comparando {
                            this.arrastre_visor = Some(ArrastreVisor::Divisor);
                            if !asa.contains(&punto) {
                                this.slider = posicion_divisor(evento.position.x);
                            }
                        }
                        cx.notify();
                    });
                })
                .on_mouse_up(boton, finalizar.clone())
                .on_mouse_up_out(boton, finalizar);
        }
        visor
    }

    fn teclado_visor(&mut self, evento: &KeyDownEvent, cx: &mut Context<Self>) {
        let tecla = &evento.keystroke;
        if tecla.modifiers.control && tecla.key == "c" {
            self.accion_visor(AccionVisor::Copiar, cx);
        } else if !tecla.modifiers.control && !tecla.modifiers.alt {
            match tecla.key.as_str() {
                "+" | "=" => self.accion_visor(AccionVisor::Acercar, cx),
                "-" => self.accion_visor(AccionVisor::Alejar, cx),
                "r" => self.accion_visor(AccionVisor::Restablecer, cx),
                "f" => self.accion_visor(AccionVisor::Ajustar, cx),
                "left" | "right" if self.resultado.is_some() => {
                    let paso = if tecla.key == "left" { -0.03 } else { 0.03 };
                    self.slider = (self.slider + paso).clamp(0.0, 1.0);
                    cx.notify();
                }
                _ => return,
            }
        } else {
            return;
        }
        cx.stop_propagation();
    }

    fn accion_visor(&mut self, accion: AccionVisor, cx: &mut Context<Self>) {
        match accion {
            AccionVisor::Alejar | AccionVisor::Acercar => {
                let paso = if matches!(accion, AccionVisor::Acercar) { 0.25 } else { -0.25 };
                self.vista_imagen.cambiar_zoom(self.vista_imagen.zoom + paso, Point::default());
            }
            AccionVisor::Restablecer => self.vista_imagen = VistaImagen::default(),
            AccionVisor::Ajustar => {
                let mut preferencias = self.preferencias.clone();
                preferencias.rellenar_visor = !preferencias.rellenar_visor;
                match config::guardar(&preferencias) {
                    Ok(()) => {
                        self.preferencias = preferencias;
                        self.vista_imagen = VistaImagen::default();
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            AccionVisor::Copiar => self.copiar_imagen(cx),
            AccionVisor::Carpeta => {
                if let Some(carpeta) = self.resultado.as_ref().and_then(|r| r.ruta_salida.parent()) {
                    if let Err(error) = servicios::abrir_carpeta(carpeta) {
                        self.error = Some(error);
                    }
                }
            }
            AccionVisor::Cambiar => self.seleccionar_imagen(cx),
        }
        cx.notify();
    }

    fn copiar_imagen(&mut self, cx: &mut Context<Self>) {
        if self.copiando_imagen {
            return;
        }
        let ruta = self
            .resultado
            .as_ref()
            .map(|resultado| &resultado.ruta_salida)
            .or(self.imagen.as_ref());
        let Some(ruta) = ruta.cloned() else {
            return;
        };
        self.copiando_imagen = true;
        let tarea = self.runtime.spawn_blocking(move || -> Result<(), String> {
            let imagen = image::ImageReader::open(&ruta)
                .and_then(image::ImageReader::with_guessed_format)
                .map_err(|error| error.to_string())?
                .decode()
                .map_err(|error| error.to_string())?
                .into_rgba8();
            let (ancho, alto) = imagen.dimensions();
            let datos = arboard::ImageData {
                width: ancho as usize,
                height: alto as usize,
                bytes: Cow::Owned(imagen.into_raw()),
            };
            arboard::Clipboard::new()
                .and_then(|mut portapapeles| portapapeles.set_image(datos))
                .map_err(|error| error.to_string())
        });
        cx.spawn(async move |this, cx| {
            let resultado = tarea.await.unwrap_or_else(|error| Err(error.to_string()));
            let _ = this.update(cx, |this, cx| {
                this.copiando_imagen = false;
                if let Err(error) = resultado {
                    this.error = Some(format!("No se pudo copiar la imagen: {error}"));
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn boton_visor(&self, entidad: &Entity<Self>, accion: AccionVisor) -> Stateful<Div> {
        let p = self.tokens();
        let (id, icono, titulo, texto) = match accion {
            AccionVisor::Alejar => ("alejar", IconName::ZoomOut, "Alejar", None),
            AccionVisor::Acercar => ("acercar", IconName::ZoomIn, "Acercar", None),
            AccionVisor::Restablecer => ("restablecer", IconName::RotateCcw, "Restablecer zoom", None),
            AccionVisor::Ajustar if self.preferencias.rellenar_visor => {
                ("ajustar", IconName::Scan, "Sin franjas", Some("Sin franjas"))
            }
            AccionVisor::Ajustar => ("ajustar", IconName::Maximize2, "Ajustar", Some("Ajustar")),
            AccionVisor::Copiar if self.copiando_imagen => {
                ("copiar", IconName::Copy, "Copiando…", Some("Copiando…"))
            }
            AccionVisor::Copiar => ("copiar", IconName::Copy, "Copiar", Some("Copiar")),
            AccionVisor::Carpeta => ("carpeta", IconName::FolderOpen, "Abrir carpeta", None),
            AccionVisor::Cambiar => ("cambiar", IconName::Image, "Cambiar imagen", Some("Cambiar imagen")),
        };
        let entidad = entidad.clone();
        div()
            .id(format!("visor-{id}"))
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .h(px(30.0))
            .min_w(px(30.0))
            .when(texto.is_some(), |boton| boton.px_2())
            .gap_1()
            .rounded(px(8.0))
            .border_1()
            .border_color(p.borde())
            .bg(theme::hex(p.bg_surface_elevated))
            .text_color(theme::hex(p.text_main))
            .text_size(px(11.5))
            .font_weight(gpui::FontWeight::MEDIUM)
            .cursor(CursorStyle::PointingHand)
            .hover(resaltar_control(p))
            .active(presionar_control(p))
            .when(texto.is_none(), |boton| {
                boton.tooltip(move |window, cx| Tooltip::new(titulo).build(window, cx))
            })
            .on_click(move |_, window, cx| {
                entidad.update(cx, |this, cx| {
                    this.foco_visor.focus(window, cx);
                    this.accion_visor(accion, cx);
                });
            })
            .child(Icon::new(icono).size(px(14.0)).text_color(theme::hex(p.text_main)))
            .when_some(texto, |boton, texto| boton.child(texto))
    }

    /// Barra de herramientas del comparador.
    fn barra_comparador(&self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        let (w, h) = self.dimensiones.unwrap_or((0, 0));

        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .min_h(px(48.0))
            .flex_shrink_0()
            .px_4()
            .py_1()
            .border_b_1()
            .border_color(paleta.borde())
            .bg(theme::hex(paleta.bg_surface))
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w(px(200.0))
                    .items_center()
                    .gap_2()
                    .child(chip_con_icon(
                        IconName::Maximize2,
                        &format!("{w}×{h} px"),
                        paleta.text_muted,
                    ))
                    .when_some(self.resultado.as_ref(), |barra, resultado| {
                        barra.child(chip_con_icon(
                            IconName::Clock,
                            &format!("{:.2} s", resultado.duracion_seg),
                            paleta.accent_cyan,
                        ))
                    })
                    .when_some(
                        self.resultado.as_ref().and_then(engine::Resultado::etiqueta_api),
                        |barra, api| barra.child(chip_con_icon(IconName::Zap, api, paleta.accent_cyan)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(self.boton_visor(entidad, AccionVisor::Alejar))
                            .child(
                                div()
                                    .w(px(40.0))
                                    .text_center()
                                    .text_size(px(12.0))
                                    .text_color(theme::hex(paleta.text_main))
                                    .child(format!("{:.0}%", self.vista_imagen.zoom * 100.0)),
                            )
                            .child(self.boton_visor(entidad, AccionVisor::Acercar))
                            .child(self.boton_visor(entidad, AccionVisor::Restablecer)),
                    )
                    .child(self.boton_visor(entidad, AccionVisor::Ajustar))
                    .child(self.boton_visor(entidad, AccionVisor::Copiar))
                    .child(self.boton_visor(entidad, AccionVisor::Cambiar)),
            )
    }

    fn pie_comparador(&self, entidad: &Entity<Self>) -> impl IntoElement {
        let p = self.tokens();
        let (icono, color, estado, detalle) = match &self.resultado {
            Some(resultado) => (
                IconName::Check,
                p.accent_emerald,
                "Guardado en",
                resultado.ruta_salida.display().to_string(),
            ),
            None if self.procesando => (
                IconName::Sparkles,
                p.accent_cyan,
                "Procesando imagen…",
                String::new(),
            ),
            None => (
                IconName::Lightbulb,
                p.accent_amber,
                "Listo para procesar",
                "Selecciona el modelo y la escala, y pulsa Upscayl!".into(),
            ),
        };
        let destino = detalle.clone();
        let quitar = entidad.clone();
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_2()
            .min_h(px(36.0))
            .px_4()
            .border_t_1()
            .border_color(p.borde())
            .bg(theme::hex(p.bg_surface))
            .text_size(px(12.0))
            .child(Icon::new(icono).size(px(14.0)).text_color(theme::hex(color)).flex_shrink_0())
            .child(div().flex_shrink_0().text_color(theme::hex(p.text_main)).child(estado))
            .child(
                div()
                    .id("visor-detalle")
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(theme::hex(p.text_muted))
                    .when(self.resultado.is_some(), |texto| {
                        texto.tooltip(move |window, cx| Tooltip::new(destino.clone()).build(window, cx))
                    })
                    .child(detalle),
            )
            .when(self.resultado.is_some(), |pie| {
                pie.child(self.boton_visor(entidad, AccionVisor::Carpeta))
            })
            .when(!self.procesando, |pie| {
                pie.child(div()
                    .id("visor-quitar-imagen")
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .h(px(30.0))
                    .px_2()
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(p.borde())
                    .bg(theme::hex(p.bg_surface_elevated))
                    .text_color(theme::hex(p.primary))
                    .cursor(CursorStyle::PointingHand)
                    .hover(resaltar_control(p))
                    .active(presionar_control(p))
                    .on_click(move |_, window, cx| {
                        quitar.update(cx, |this, cx| {
                            if !this.procesando {
                                this.limpiar_imagen(Some(window), cx);
                                cx.notify();
                            }
                        });
                    })
                    .child("Quitar imagen"))
            })
    }
}

