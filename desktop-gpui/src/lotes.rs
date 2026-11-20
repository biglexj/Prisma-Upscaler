//! Selección y procesamiento secuencial por lotes.
use crate::{app::PrismaApp, engine, theme};
use gpui_kit::assets::IconName;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone)]
pub enum Estado {
    Pendiente,
    Procesando,
    Completo,
    Error(String),
}
pub struct Elemento {
    pub entrada: PathBuf,
    pub estado: Estado,
    pub resultado: Option<engine::Resultado>,
}
#[derive(Default)]
pub struct Lote {
    pub carpeta: Option<PathBuf>,
    pub elementos: Vec<Elemento>,
    pub detener: Arc<AtomicBool>,
}
impl Lote {
    pub fn hay_pendientes(&self) -> bool {
        self.elementos
            .iter()
            .any(|m| matches!(m.estado, Estado::Pendiente | Estado::Error(_)))
    }
}
pub fn listar(carpeta: &Path) -> Result<Vec<PathBuf>, String> {
    let mut rutas = Vec::new();
    for entrada in
        std::fs::read_dir(carpeta).map_err(|e| format!("No se pudo leer la carpeta: {e}"))?
    {
        let ruta = entrada
            .map_err(|e| format!("No se pudo leer un archivo: {e}"))?
            .path();
        let imagen = ruta.extension().and_then(|e| e.to_str()).is_some_and(|e| {
            ["png", "jpg", "jpeg", "webp"].contains(&e.to_ascii_lowercase().as_str())
        });
        let nombre = ruta.file_stem().unwrap_or_default().to_string_lossy();
        let es_resultado = nombre.contains("_upscaled_")
            || nombre.rsplit_once("-prisma-upscaler-x").is_some_and(|(_, escala)| {
                !escala.is_empty() && escala.bytes().all(|c| c.is_ascii_digit())
            });
        if ruta.is_file() && imagen && !es_resultado {
            rutas.push(ruta);
        }
    }
    rutas.sort_by_key(|p| p.to_string_lossy().to_ascii_lowercase());
    Ok(rutas)
}
fn destinos_unicos(
    entradas: &[PathBuf],
    carpeta: Option<&Path>,
    modelo: &crate::models::Modelo,
    escala: u32,
    plantilla: &str,
) -> Result<(), String> {
    let originales: HashSet<_> = entradas.iter().map(|ruta| engine::clave_ruta(ruta)).collect();
    let mut vistos = HashSet::new();
    for entrada in entradas {
        let destino = engine::ruta_salida(entrada, carpeta, modelo, escala, plantilla);
        let clave = engine::clave_ruta(&destino);
        if originales.contains(&clave) {
            return Err("La plantilla de nombre sobrescribiría una imagen del lote. Cámbiala en Preferencias.".into());
        }
        if !vistos.insert(clave) {
            return Err("Hay imágenes que producirían el mismo archivo de salida. Cambia la plantilla en Preferencias o renombra las imágenes.".into());
        }
    }
    Ok(())
}
fn boton(p: theme::Tokens, id: &str, etiqueta: &str) -> Stateful<Div> {
    div()
        .id(id.to_string())
        .px_3()
        .py_2()
        .rounded(px(theme::RADIUS_SM))
        .border_1()
        .border_color(p.borde())
        .bg(theme::hex(p.bg_surface_elevated))
        .text_size(px(12.0))
        .text_color(theme::hex(p.text_main))
        .cursor(CursorStyle::PointingHand)
        .hover(move |s| s.bg(theme::hex(p.bg_surface_hover)))
        .child(etiqueta.to_string())
}

impl PrismaApp {
    pub fn cargar_lote(&mut self, carpeta: &Path, cx: &mut Context<Self>) {
        if self.procesando {
            return;
        }
        match listar(carpeta) {
            Ok(rutas) if !rutas.is_empty() => {
                self.lote.carpeta = Some(carpeta.to_path_buf());
                self.lote.elementos = rutas
                    .into_iter()
                    .map(|entrada| Elemento {
                        entrada,
                        estado: Estado::Pendiente,
                        resultado: None,
                    })
                    .collect();
                self.error = None;
            }
            Ok(_) => {
                self.error = Some(
                    "La carpeta no contiene imágenes PNG, JPG o WEBP pendientes de escalar.".into(),
                )
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }
    pub fn ejecutar_lote(&mut self, cx: &mut Context<Self>) {
        if self.procesando || self.ajustes.ocupado.is_some() {
            return;
        }
        let pendientes: Vec<_> = self
            .lote
            .elementos
            .iter()
            .enumerate()
            .filter(|(_, m)| matches!(m.estado, Estado::Pendiente | Estado::Error(_)))
            .map(|(i, m)| (i, m.entrada.clone()))
            .collect();
        if pendientes.is_empty() {
            return;
        }
        let entradas: Vec<_> = self
            .lote
            .elementos
            .iter()
            .map(|m| m.entrada.clone())
            .collect();
        if let Err(error) = destinos_unicos(
            &entradas,
            self.carpeta.as_deref(),
            &self.modelo,
            self.escala,
            &self.preferencias.plantilla_nombre,
        ) {
            self.error = Some(error);
            cx.notify();
            return;
        }
        self.procesando = true;
        self.error = None;
        self.lote.detener.store(false, Ordering::Relaxed);
        let detener = self.lote.detener.clone();
        let runtime = self.runtime.clone();
        let preferencias = self.preferencias.clone();
        let token = self.token.clone();
        let modelo = self.modelo.clone();
        let escala = self.escala;
        let carpeta = self.carpeta.clone();
        cx.spawn(async move |this, cx| {
            for (indice, entrada) in pendientes {
                if detener.load(Ordering::Relaxed) {
                    break;
                }
                if this
                    .update(cx, |this, cx| {
                        this.lote.elementos[indice].estado = Estado::Procesando;
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
                let salida = runtime
                    .spawn({
                        let modelo = modelo.clone();
                        let preferencias = preferencias.clone();
                        let token = token.clone();
                        let carpeta = carpeta.clone();
                        async move {
                            engine::escalar(
                                &entrada,
                                carpeta.as_deref(),
                                &modelo,
                                escala,
                                &preferencias,
                                &token,
                            )
                            .await
                        }
                    })
                    .await;
                if this
                    .update(cx, |this, cx| {
                        let elemento = &mut this.lote.elementos[indice];
                        match salida {
                            Ok(Ok(resultado)) => {
                                elemento.estado = Estado::Completo;
                                elemento.resultado = Some(resultado);
                            }
                            Ok(Err(error)) => elemento.estado = Estado::Error(error),
                            Err(_) => {
                                elemento.estado =
                                    Estado::Error("La tarea de escalado se interrumpió.".into())
                            }
                        }
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.procesando = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
    pub fn interruptor_lotes(&self, entidad: &Entity<Self>) -> Stateful<Div> {
        let p = self.tokens();
        let activo = self.modo_lotes;
        let entidad = entidad.clone();
        div()
            .id("modo-lotes")
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .px_4()
            .py_3()
            .flex_shrink_0()
            .border_b_1()
            .border_color(p.borde())
            .text_size(px(13.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::hex(p.text_main))
            .cursor(CursorStyle::PointingHand)
            .on_click(move |_, _, cx| {
                entidad.update(cx, |this, cx| {
                    if !this.procesando {
                        this.modo_lotes = !this.modo_lotes;
                        this.error = None;
                        cx.notify();
                    }
                })
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(IconName::Layers)
                    .child("Aumento por lotes"),
            )
            .child(
                div()
                    .w(px(38.0))
                    .h(px(22.0))
                    .rounded_full()
                    .px(px(3.0))
                    .flex()
                    .items_center()
                    .when(activo, |d| d.justify_end())
                    .bg(theme::hex(if activo {
                        p.primary
                    } else {
                        p.bg_surface_active
                    }))
                    .child(
                        div()
                            .size(px(16.0))
                            .rounded_full()
                            .bg(theme::hex(p.on_accent)),
                    ),
            )
    }
    pub fn vista_lote(&self, entidad: &Entity<Self>) -> Stateful<Div> {
        let p = self.tokens();
        let completo = self
            .lote
            .elementos
            .iter()
            .filter(|m| matches!(m.estado, Estado::Completo))
            .count();
        let errores = self
            .lote
            .elementos
            .iter()
            .filter(|m| matches!(m.estado, Estado::Error(_)))
            .count();
        let total = self.lote.elementos.len();
        let realizado = completo + errores;
        let carpeta = self
            .lote
            .carpeta
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Selecciona una carpeta con imágenes PNG, JPG o WEBP.".into());
        let abrir = entidad.clone();
        let limpiar = entidad.clone();
        let detener = entidad.clone();
        let soltar = entidad.clone();
        let progreso = if total == 0 {
            0.0
        } else {
            realizado as f32 / total as f32
        };
        div()
            .id("vista-lote")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .on_drop::<ExternalPaths>(move |rutas, _, cx| {
                if let Some(carpeta) = rutas.0.iter().find(|p| p.is_dir()) {
                    soltar.update(cx, |this, cx| this.cargar_lote(carpeta, cx));
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(18.0))
                                    .font_weight(FontWeight::BOLD)
                                    .child("Aumento por lotes"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::hex(p.text_muted))
                                    .truncate()
                                    .child(carpeta),
                            ),
                    )
                    .child(
                        boton(p, "lote-seleccionar", "Seleccionar carpeta").on_click(
                            move |_, _, cx| {
                                abrir.update(cx, |this, cx| this.seleccionar_imagen(cx));
                            },
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .rounded(px(theme::RADIUS_MD))
                    .bg(theme::hex(p.bg_surface))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::hex(p.text_muted))
                                    .child(format!(
                                        "{completo} listas · {errores} con error · {total} imágenes"
                                    )),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(theme::hex(p.text_muted))
                                    .child(if self.procesando {
                                        if self.lote.detener.load(Ordering::Relaxed) {
                                            "Deteniendo tras la imagen actual…"
                                        } else {
                                            "Procesando…"
                                        }
                                    } else if total > 0 && realizado == total {
                                        if errores > 0 {
                                            "Finalizado con errores"
                                        } else {
                                            "Lote completado"
                                        }
                                    } else {
                                        "En espera"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .h(px(5.0))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(theme::hex(p.bg_surface_elevated))
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(progreso))
                                    .bg(theme::hex(p.primary)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .when(self.procesando, |fila| {
                                fila.child(boton(p, "lote-detener", "Detener lote").on_click(
                                    move |_, _, cx| {
                                        detener.update(cx, |this, cx| {
                                            this.lote.detener.store(true, Ordering::Relaxed);
                                            cx.notify();
                                        })
                                    },
                                ))
                            })
                            .when(!self.procesando && total > 0, |fila| {
                                fila.child(boton(p, "lote-limpiar", "Limpiar cola").on_click(
                                    move |_, _, cx| {
                                        limpiar.update(cx, |this, cx| {
                                            if this.procesando {
                                                return;
                                            }
                                            this.lote = Lote::default();
                                            cx.notify();
                                        })
                                    },
                                ))
                            }),
                    ),
            )
            .child(
                div()
                    .id("lote-lista")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .children(
                        self.lote
                            .elementos
                            .iter()
                            .enumerate()
                            .map(|(indice, elemento)| {
                                let (estado, color) = match &elemento.estado {
                                    Estado::Pendiente => ("En espera".to_string(), p.text_dim),
                                    Estado::Procesando => ("Escalando…".into(), p.accent_cyan),
                                    Estado::Completo => (
                                        elemento
                                            .resultado
                                            .as_ref()
                                            .map(|r| format!("Lista · {:.1} s", r.duracion_seg))
                                            .unwrap_or_else(|| "Lista".into()),
                                        p.accent_emerald,
                                    ),
                                    Estado::Error(_) => {
                                        ("Error · Ver detalles".into(), p.accent_rose)
                                    }
                                };
                                let entidad = entidad.clone();
                                let ruta = elemento
                                    .entrada
                                    .file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .into_owned();
                                div()
                                    .id(format!("lote-imagen-{indice}"))
                                    .flex()
                                    .items_center()
                                    .gap_3()
                                    .p_3()
                                    .border_b_1()
                                    .border_color(p.borde())
                                    .on_click(move |_, _, cx| {
                                        entidad.update(cx, |this, cx| {
                                            if let Estado::Error(error) =
                                                &this.lote.elementos[indice].estado
                                            {
                                                this.error = Some(error.clone());
                                                cx.notify();
                                            }
                                        })
                                    })
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::hex(p.text_dim))
                                            .child(format!("{}.", indice + 1)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .child(ruta),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(theme::hex(color))
                                            .child(estado),
                                    )
                            }),
                    ),
            )
    }
}
#[cfg(test)]
mod tests {
    use super::{destinos_unicos, listar};
    use crate::config::PLANTILLA_NOMBRE_PREDETERMINADA;
    #[test]
    fn seleccion_excluye_resultados_y_no_baja_a_subcarpetas() {
        let dir = tempfile::tempdir().unwrap();
        for nombre in [
            "b.JPG",
            "a.png",
            "foto_upscaled_model_2x.png",
            "foto-prisma-upscaler-x4.png",
            "texto.txt",
        ] {
            std::fs::write(dir.path().join(nombre), b"test").unwrap();
        }
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        std::fs::write(dir.path().join("sub/oculta.png"), b"test").unwrap();
        let nombres: Vec<_> = listar(dir.path())
            .unwrap()
            .into_iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(nombres, ["a.png", "b.JPG"]);
        assert!(listar(&dir.path().join("ausente")).is_err());
    }
    #[test]
    fn no_sobrescribe_resultados_entre_imagenes_homonimas() {
        let dir = tempfile::tempdir().unwrap();
        let modelo = crate::models::modelo_por_defecto();
        assert!(
            destinos_unicos(
                &[dir.path().join("foto.jpg"), dir.path().join("foto.png")],
                None,
                &modelo,
                2,
                PLANTILLA_NOMBRE_PREDETERMINADA,
            )
            .is_err()
        );
        assert!(
            destinos_unicos(
                &[dir.path().join("a.jpg"), dir.path().join("b.png")],
                None,
                &modelo,
                2,
                PLANTILLA_NOMBRE_PREDETERMINADA,
            )
            .is_ok()
        );
        assert!(
            destinos_unicos(
                &[dir.path().join("a.jpg"), dir.path().join("a-mejorada.png")],
                None,
                &modelo,
                2,
                "{nombre}-mejorada",
            )
            .unwrap_err()
            .contains("sobrescribiría")
        );
    }
}
