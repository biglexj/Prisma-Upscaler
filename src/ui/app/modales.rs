use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{Entity, StatefulInteractiveElement};
use crate::{models, theme};
use super::*;

impl PrismaApp {
    /// Selector de modelos, equivalente a `components/ModelSelectModal.tsx`.
    pub(super) fn modal(&mut self, entidad: &Entity<PrismaApp>) -> impl IntoElement {
        let paleta = self.tokens();
        // Clic en el fondo: cierra el diálogo.
        let fondo = entidad.clone();
        // Escape: cierra el diálogo.
        let escape = entidad.clone();

        div()
            .absolute()
            .inset_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .child(crate::ui::fondo_dialogo(self.fondo_modal.as_ref(), paleta))
            .id("modal-fondo")
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                fondo.update(cx, |this, cx| {
                    this.modal_modelos = false;
                    this.limpiar_fondo_modal(Some(window), cx);
                    cx.notify();
                });
            })
            .child(
                div()
                    .id("modal-tarjeta")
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
                    .occlude()
                    .on_click(|_, _, cx| cx.stop_propagation())
                    .track_focus(&self.focus_modal)
                    .on_key_down(move |evento, window, cx| {
                        if evento.keystroke.key == "escape" {
                            escape.update(cx, |this, cx| {
                                this.modal_modelos = false;
                                this.limpiar_fondo_modal(Some(window), cx);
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
                                        .flex_col()
                                        .gap_2()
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
                                        .on_click(move |_, window, cx| {
                                            entidad.update(cx, |this, cx| {
                                                this.elegir_modelo(&elegido);
                                                this.modal_modelos = false;
                                                this.limpiar_fondo_modal(Some(window), cx);
                                                cx.notify();
                                            });
                                        })
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap_2()
                                                .min_w_0()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_2()
                                                        .min_w_0()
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
                                                .when(seleccionado, |fila| {
                                                    fila.child(
                                                        div()
                                                            .flex()
                                                            .flex_row()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .gap_1()
                                                            .text_size(px(11.0))
                                                            .font_weight(gpui::FontWeight::SEMIBOLD)
                                                            .text_color(theme::hex(paleta.primary))
                                                            .child(IconName::Check)
                                                            .child("Seleccionado"),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(theme::hex(paleta.text_muted))
                                                .child(modelo.descripcion.to_string()),
                                        )
                                        // Vista previa de la comparativa, cuando el
                                        // modelo la tiene.
                                        .children(vista_previa(paleta, &modelo))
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

#[cfg(test)]
mod tests {
    use super::super::barra_lateral::altura_menu_motores;
    use gpui_kit::px;

    #[test]
    fn menu_motores_limita_visibles_entre_dos_y_cinco() {
        let rem = px(16.0);
        // Mínimo 2 elementos visibles (aunque llegue 1): 8 + 2*26 + 2*2 + (4 + 2) = 70 px.
        assert_eq!(altura_menu_motores(1, true, rem), px(70.0));
        assert_eq!(altura_menu_motores(2, true, rem), px(70.0));
        // Hasta 5 elementos incluye el separador sin scroll: 8 + 5*26 + 5*2 + 6 = 154 px.
        assert_eq!(altura_menu_motores(5, true, rem), px(154.0));
        // A partir de 6 elementos limita la ventana a los 5 primeros: 8 + 5*26 + 4*2 = 146 px.
        assert_eq!(altura_menu_motores(6, true, rem), px(146.0));
        assert_eq!(altura_menu_motores(12, true, rem), px(146.0));
    }
}
