use gpui_kit::{Bounds, Pixels, Point, Size, point, px, size};

pub struct VistaImagen {
    pub zoom: f32,
    pub desplazamiento: Point<Pixels>,
}

impl Default for VistaImagen {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            desplazamiento: Point::default(),
        }
    }
}

impl VistaImagen {
    pub fn cambiar_zoom(&mut self, zoom: f32, ancla: Point<Pixels>) {
        let zoom = zoom.clamp(0.5, 8.0);
        if zoom == 1.0 || (self.zoom > 1.0 && zoom < 1.0) {
            *self = Self::default();
            return;
        }
        let proporcion = zoom / self.zoom;
        self.desplazamiento = point(
            ancla.x - (ancla.x - self.desplazamiento.x) * proporcion,
            ancla.y - (ancla.y - self.desplazamiento.y) * proporcion,
        );
        self.zoom = zoom;
    }

    pub fn marco(
        &self,
        visor: Size<Pixels>,
        dimensiones: (u32, u32),
        rellenar: bool,
    ) -> Bounds<Pixels> {
        let (ancho, alto) = dimensiones;
        let ancho = ancho.max(1) as f32;
        let alto = alto.max(1) as f32;
        let escala_x = visor.width.max(px(1.0)) / px(ancho);
        let escala_y = visor.height.max(px(1.0)) / px(alto);
        let escala = if rellenar {
            escala_x.max(escala_y)
        } else {
            escala_x.min(escala_y)
        } * self.zoom;
        let imagen = size(px(ancho * escala), px(alto * escala));
        Bounds {
            origin: point(
                (visor.width - imagen.width) / 2.0 + self.desplazamiento.x,
                (visor.height - imagen.height) / 2.0 + self.desplazamiento.y,
            ),
            size: imagen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conserva_el_punto_bajo_el_cursor_al_acercar() {
        let mut vista = VistaImagen::default();
        let ancla = point(px(100.0), px(-50.0));
        vista.cambiar_zoom(2.0, ancla);
        assert_eq!(vista.desplazamiento, point(px(-100.0), px(50.0)));
        vista.cambiar_zoom(1.0, ancla);
        assert_eq!(vista.zoom, 1.0);
        assert_eq!(vista.desplazamiento, Point::default());
    }

    #[test]
    fn ajustar_y_rellenar_conservan_la_proporcion() {
        let vista = VistaImagen::default();
        let visor = size(px(800.0), px(400.0));
        let ajustar = vista.marco(visor, (400, 400), false);
        let rellenar = vista.marco(visor, (400, 400), true);
        assert_eq!(ajustar.size, size(px(400.0), px(400.0)));
        assert_eq!(rellenar.size, size(px(800.0), px(800.0)));
        assert_eq!(rellenar.origin.y, px(-200.0));
    }
}
