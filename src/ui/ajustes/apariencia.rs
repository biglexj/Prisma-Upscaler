use super::*;
use super::acerca::repositorio;
use crate::{
    config, engine, models, servicios,
    theme::{self, Tokens},
    ui::app::PrismaApp,
};
use gpui_kit::assets::IconName;
use gpui_kit::component::input::Input;
use gpui_kit::prelude::FluentBuilder;

impl PrismaApp {
    pub(super) fn ajustes_apariencia(&self, entidad: &Entity<Self>, cx: &App) -> Div {
        let p = self.ajustes.borrador.tokens();
        let familia_actual = theme::normalizar_familia(&self.ajustes.borrador.tema);
        let modo_actual = self.ajustes.borrador.modo_color;
        let usar_claro = matches!(modo_actual, theme::ModoColor::Claro)
            || (matches!(modo_actual, theme::ModoColor::Automatico) && !theme::sistema_oscuro());
        let efectos = self.ajustes.borrador.efectos;

        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(etiqueta(p, IconName::Palette, "Tema de la aplicación"))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .children(theme::FAMILIAS.iter().map(|familia| {
                                let seleccionado = familia_actual == familia.id;
                                let variante = if usar_claro {
                                    familia.claro
                                } else {
                                    familia.oscuro
                                };
                                let colores = variante.tokens;
                                let entidad = entidad.clone();

                                div()
                                    .id(format!("preferencia-tema-{}", familia.id))
                                    .flex()
                                    .flex_col()
                                    .flex_grow(1.0)
                                    .flex_basis(px(230.0))
                                    .gap_2()
                                    .p_3()
                                    .rounded(px(theme::RADIUS_MD))
                                    .border_1()
                                    .border_color(if seleccionado {
                                        theme::hex(p.primary)
                                    } else {
                                        p.borde()
                                    })
                                    .bg(if seleccionado {
                                        theme::tinte(p.bg_surface, p.primary, 0.1)
                                    } else {
                                        theme::hex(p.bg_surface)
                                    })
                                    .cursor(CursorStyle::PointingHand)
                                    .hover(move |s| s.bg(theme::hex(p.bg_surface_hover)))
                                    .on_click(move |_, window, cx| {
                                        cx.stop_propagation();
                                        entidad.update(cx, |this, cx| {
                                            this.accion_ajustes(
                                                Accion::Tema(familia.id),
                                                window,
                                                cx,
                                            )
                                        });
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .child(sub_titulo(p, familia.nombre))
                                            .when(seleccionado, |fila| {
                                                fila.child(icono(IconName::Check, p.primary, 16.0))
                                            }),
                                    )
                                    .child(
                                        div().flex().gap_1().children(
                                            [
                                                colores.bg_base,
                                                colores.bg_surface_elevated,
                                                colores.primary,
                                                colores.accent_cyan,
                                                colores.accent_pink,
                                                colores.accent_emerald,
                                            ]
                                            .into_iter()
                                            .map(
                                                |tono| {
                                                    div()
                                                        .size(px(16.0))
                                                        .rounded(px(4.0))
                                                        .border_1()
                                                        .border_color(p.borde())
                                                        .bg(theme::hex(tono))
                                                },
                                            ),
                                        ),
                                    )
                            })),
                    ),
            )
            .child(
                grupo(p)
                    .p_3()
                    .flex_row()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_grow(1.0)
                            .gap_2()
                            .child(etiqueta(p, IconName::SlidersHorizontal, "Modo de color"))
                            .child(
                                div().flex().flex_wrap().gap_2().children(
                                    [
                                        (
                                            theme::ModoColor::Automatico,
                                            "modo-auto",
                                            "Sistema",
                                            IconName::Monitor,
                                        ),
                                        (
                                            theme::ModoColor::Claro,
                                            "modo-claro",
                                            "Claro",
                                            IconName::Sun,
                                        ),
                                        (
                                            theme::ModoColor::Oscuro,
                                            "modo-oscuro",
                                            "Oscuro",
                                            IconName::Moon,
                                        ),
                                    ]
                                    .into_iter()
                                    .map(
                                        |(modo, id, nombre, icono)| {
                                            boton(
                                                p,
                                                id,
                                                nombre,
                                                Some(icono),
                                                if modo_actual == modo {
                                                    Estilo::Activo
                                                } else {
                                                    Estilo::Secundaria
                                                },
                                                false,
                                                Accion::ModoColor(modo),
                                                entidad,
                                            )
                                        },
                                    ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_start()
                            .gap_2()
                            .child(etiqueta(p, IconName::Sparkles, "Efectos suaves"))
                            .child(boton(
                                p,
                                "efectos",
                                if efectos { "Activados" } else { "Desactivados" },
                                None,
                                if efectos {
                                    Estilo::Activo
                                } else {
                                    Estilo::Secundaria
                                },
                                false,
                                Accion::Efectos,
                                entidad,
                            )),
                    ),
            )
            .child(self.ajuste_nombre_archivos(p, entidad, cx))
    }

    fn ajuste_nombre_archivos(&self, p: Tokens, entidad: &Entity<Self>, cx: &App) -> Div {
        let plantilla = self.ajustes.plantilla_nombre.read(cx).value();
        let marcadores = plantilla.to_ascii_lowercase();
        let ejemplo = engine::nombre_salida(
            std::path::Path::new("foto.jpg"),
            self.modelo.id.as_ref(),
            self.escala,
            plantilla.as_ref(),
        );
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let altura_control = px(28.0);
        grupo(p)
            .p_3()
            .gap_2()
            .child(sub_titulo(p, "Nombre de los archivos reescalados"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Input::new(&self.ajustes.plantilla_nombre)
                            .disabled(bloqueado)
                            .h(altura_control)
                            .flex_1()
                            .min_w_0(),
                    )
                    .child(
                        boton(
                            p,
                            "restablecer-nombre",
                            "Restablecer",
                            None,
                            Estilo::Secundaria,
                            bloqueado
                                || plantilla.as_ref() == config::PLANTILLA_NOMBRE_PREDETERMINADA,
                            Accion::RestablecerNombre,
                            entidad,
                        )
                        .h(altura_control)
                        .py_0(),
                    ),
            )
            .child(texto_dim(
                p,
                "{nombre} sin extensión · {escala} factor de escala · {modelo} modelo usado",
            ))
            .child(texto(p, format!("Ejemplo · {ejemplo}")).truncate())
            .when(
                !marcadores.trim().is_empty()
                    && (!marcadores.contains("{nombre}") || !marcadores.contains("{escala}")),
                |grupo| {
                    grupo.child(texto_dim(
                        p,
                        "Incluye {nombre} y {escala} para distinguir imágenes y escalas.",
                    ))
                },
            )
    }

    /// Pestaña de modelos: catálogo, descargas e importación.
    pub(super) fn ajustes_modelos(&self, entidad: &Entity<Self>, ancho_dialogo: Pixels) -> Div {
        let en_columnas = ancho_dialogo >= px(620.0);
        let p = self.ajustes.borrador.tokens();
        let bloqueado = self.procesando || self.ajustes.ocupado.is_some();
        let dir = self.ajustes.directorio();
        let mut tarjetas = Vec::new();
        let herramienta = |separar| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .min_w_0()
                .gap_2()
                .when(separar, |bloque| {
                    bloque.border_color(p.borde()).when_else(
                        en_columnas,
                        |bloque| bloque.border_l_1().pl_4(),
                        |bloque| bloque.border_t_1().pt_3(),
                    )
                })
        };

        // Motores y modelos base de la aplicación.
        for modelo in models::MODELOS_BASE.iter().filter(|m| m.motor.is_none()) {
            let listo = self
                .ajustes
                .modelos
                .iter()
                .any(|m| m.id == modelo.id && m.listo);
            let color = modelo.categoria.color(p);
            let mut tarjeta = modelo_tarjeta(
                p,
                modelo.nombre.as_ref(),
                modelo.id.as_ref(),
                modelo.descripcion.as_ref(),
                modelo.categoria.etiqueta(),
                color,
                modelo.categoria.icono(),
            );
            tarjeta = tarjeta.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(texto_dim(
                        p,
                        format!(
                            "{} · {}",
                            if listo {
                                "Instalado · NCNN Vulkan"
                            } else {
                                "No instalado"
                            },
                            modelo
                                .escalas
                                .iter()
                                .map(|e| format!("{e}x"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                    ))
                    .child(if listo {
                        chip_icono(IconName::Check, "Instalado", p.accent_emerald)
                            .into_any_element()
                    } else if servicios::descargable(modelo.id.as_ref()) {
                        boton(
                            p,
                            format!("descargar-{}", modelo.id),
                            "Descargar",
                            Some(IconName::Download),
                            Estilo::Primaria,
                            bloqueado,
                            Accion::Descargar(modelo.id.to_string()),
                            entidad,
                        )
                        .into_any_element()
                    } else {
                        chip("Requiere importación", p.text_dim).into_any_element()
                    }),
            );
            tarjetas.push(tarjeta);
        }

        // Modelos opcionales de la comunidad.
        for modelo in models::MODELOS_COMUNIDAD {
            let presente = self.ajustes.modelos.iter().find(|m| m.id == modelo.id);
            let listo = presente.is_some_and(|m| m.listo);
            let color = modelo.categoria.color(p);
            let mut tarjeta = modelo_tarjeta(
                p,
                modelo.nombre,
                modelo.id,
                modelo.descripcion,
                modelo.origen,
                color,
                modelo.categoria.icono(),
            );
            tarjeta = tarjeta.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(boton(
                        p,
                        format!("origen-{}", modelo.id),
                        modelo.origen,
                        Some(IconName::ExternalLink),
                        Estilo::Fantasma,
                        false,
                        Accion::Enlace(if modelo.origen == "OpenModelDB" {
                            OPENMODELDB
                        } else {
                            HUGGINGFACE
                        }),
                        entidad,
                    ))
                    .child(if listo {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(chip_icono(IconName::Check, "Instalado", p.accent_emerald))
                            .child(self.control_eliminar(p, modelo.id, bloqueado, entidad))
                            .into_any_element()
                    } else if servicios::descargable(modelo.id) {
                        boton(
                            p,
                            format!("descargar-{}", modelo.id),
                            &format!("Descargar ({} MB)", modelo.tamano_mb),
                            Some(IconName::Download),
                            Estilo::Primaria,
                            bloqueado,
                            Accion::Descargar(modelo.id.into()),
                            entidad,
                        )
                        .into_any_element()
                    } else {
                        chip("Requiere importación", p.text_dim).into_any_element()
                    }),
            );
            tarjetas.push(tarjeta);
        }

        // Modelos importados por el usuario.
        for modelo in self
            .ajustes
            .modelos
            .iter()
            .filter(|m| !m.protegido && !models::MODELOS_COMUNIDAD.iter().any(|c| c.id == m.id))
        {
            tarjetas.push(
                modelo_tarjeta(
                    p,
                    &modelo.id,
                    &modelo.id,
                    "Modelo importado en el catálogo local.",
                    "Personalizado",
                    p.accent_purple,
                    IconName::Layers,
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .child(texto_dim(
                            p,
                            if modelo.listo {
                                "Modelo importado · NCNN Vulkan"
                            } else {
                                "Modelo incompleto: falta .param o .bin"
                            },
                        ))
                        .child(self.control_eliminar(p, &modelo.id, bloqueado, entidad)),
                ),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            // Herramientas de la carpeta de modelos.
            .child(
                grupo(p)
                    .child(
                        div()
                            .grid()
                            .grid_cols(if en_columnas { 3 } else { 1 })
                            .gap_4()
                            .child(
                                herramienta(false)
                                    .child(sub_titulo(p, "Carpeta local"))
                                    .child(
                                        div()
                                            .flex_1()
                                            .max_w_full()
                                            .font_family("Consolas".to_string())
                                            .text_size(px(12.0))
                                            .text_color(theme::hex(p.text_muted))
                                            .truncate()
                                            .child(dir.join("models").to_string_lossy().into_owned()),
                                    )
                                    .child(boton(
                                        p,
                                        "modelos-carpeta",
                                        "Abrir carpeta",
                                        Some(IconName::FolderOpen),
                                        Estilo::Primaria,
                                        false,
                                        Accion::AbrirModelos,
                                        entidad,
                                    )),
                            )
                            .child(
                                herramienta(true)
                                    .child(sub_titulo(p, "Modelos NCNN"))
                                    .child(texto(p, "Archivos .param y .bin juntos.").flex_1())
                                    .child(boton(
                                        p,
                                        "modelos-importar",
                                        "Importar modelo…",
                                        Some(IconName::Upload),
                                        Estilo::Secundaria,
                                        bloqueado,
                                        Accion::Importar,
                                        entidad,
                                    )),
                            )
                            .child(
                                herramienta(true)
                                    .child(sub_titulo(p, "Catálogo local"))
                                    .child(texto(p, "Vuelve a leer los modelos del disco.").flex_1())
                                    .child(boton(
                                        p,
                                        "modelos-refrescar",
                                        "Actualizar catálogo",
                                        Some(IconName::RefreshCw),
                                        Estilo::Secundaria,
                                        bloqueado,
                                        Accion::Refrescar,
                                        entidad,
                                    )),
                            ),
                    ),
            )
            // Repositorios de la comunidad.
            .child(
                grupo(p)
                    .child(etiqueta(
                        p,
                        IconName::Globe,
                        "Descarga de Modelos de la Comunidad",
                    ))
                    .child(texto(
                        p,
                        "Puedes descargar nuevos modelos pre-entrenados y arrastrarlos o pegarlos directamente en la carpeta de modelos.",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_2()
                            .child(repositorio(
                                p,
                                IconName::Sparkles,
                                "OpenModelDB",
                                "Catálogo global (ESRGAN, Compact, DAT, Anime)",
                                p.accent_amber,
                                OPENMODELDB,
                                entidad,
                            ))
                            .child(repositorio(
                                p,
                                IconName::Layers,
                                "Hugging Face",
                                "Modelos y arquitecturas avanzadas",
                                p.primary,
                                HUGGINGFACE,
                                entidad,
                            )),
                    ),
            )
            // Catálogo.
            .child(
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
                            .child(icono(IconName::Layers, p.primary, 15.0))
                            .child(sub_titulo(
                                p,
                                format!(
                                    "Motores y modelos base ({})",
                                    models::MODELOS_BASE.len() + models::MODELOS_COMUNIDAD.len()
                                ),
                            )),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols(if ancho_dialogo >= px(620.0) { 2 } else { 1 })
                            .gap_3()
                            .children(tarjetas),
                    ),
            )
    }

}

fn modelo_tarjeta(
    p: Tokens,
    nombre: &str,
    id: &str,
    descripcion: &str,
    categoria: &str,
    color: u32,
    icono_categoria: IconName,
) -> Stateful<Div> {
    div()
        .id(format!("modelo-ajustes-{id}"))
        .flex()
        .flex_col()
        .gap_2()
        .min_w_0()
        .p_3()
        .rounded(px(theme::RADIUS_MD))
        .border_1()
        .border_color(p.borde())
        .bg(theme::hex(p.bg_surface))
        .hover(move |estilo| {
            estilo
                .border_color(theme::hexa(p.primary, 0.40))
                .bg(theme::tinte(p.bg_surface, p.primary, 0.05))
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(burbuja(icono_categoria, color, 30.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_1()
                        .flex_1()
                        .min_w_0()
                        // El nombre se limita a dos líneas para que la
                        // rejilla mantenga tarjetas de la misma altura.
                        .child(sub_titulo(p, nombre.to_string()).line_clamp(2))
                        .child(chip(id.to_string(), p.text_dim).truncate()),
                ),
        )
        .child(
            chip(categoria.to_string(), color)
                .self_start()
                .flex_shrink_0(),
        )
        // La descripción crece para que el pie quede alineado en todas las
        // tarjetas de la fila.
        .child(
            texto_dim(p, descripcion.to_string())
                .flex_grow_1()
                .flex_shrink_0(),
        )
}
