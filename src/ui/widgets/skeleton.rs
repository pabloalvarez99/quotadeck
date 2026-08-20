//! Placeholder de carga con brillo que barre de izquierda a derecha.
//!
//! Se prefiere sobre un spinner porque anticipa la forma del contenido: la
//! tarjeta no salta de tamaño cuando llegan los datos reales.

use egui::{Color32, CornerRadius, Rect, Response, Sense, Ui, Vec2};

use crate::ui::theme;

/// Duración del barrido completo, en segundos.
const CYCLE: f64 = 1.6;

pub struct Skeleton {
    size: Vec2,
    radius: u8,
}

impl Skeleton {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            size: Vec2::new(width, height),
            radius: 6,
        }
    }

    pub fn radius(mut self, radius: u8) -> Self {
        self.radius = radius;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let time = ui.input(|i| i.time);
        // Mientras haya un esqueleto en pantalla hay animación en curso, así que
        // se pide repintado; en reposo la app no gasta cuadros.
        ui.ctx().request_repaint();

        let phase = ((time % CYCLE) / CYCLE) as f32;
        let painter = ui.painter();
        let radius = CornerRadius::same(self.radius);
        painter.rect_filled(rect, radius, theme::TRACK);

        // El brillo entra y sale del rectángulo, por eso el rango va de -0.3 a 1.3.
        let head = rect.min.x + rect.width() * (phase * 1.6 - 0.3);
        let band = rect.width() * 0.35;
        let highlight = Rect::from_min_max(
            egui::pos2((head - band).max(rect.min.x), rect.min.y),
            egui::pos2((head + band).min(rect.max.x), rect.max.y),
        );
        if highlight.width() > 0.0 {
            let mut mesh = egui::Mesh::default();
            let edge = Color32::TRANSPARENT;
            let peak = Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 10);
            let mid = (highlight.min.x + highlight.max.x) * 0.5;
            for (x, color) in [
                (highlight.min.x, edge),
                (mid, peak),
                (highlight.max.x, edge),
            ] {
                mesh.colored_vertex(egui::pos2(x, highlight.min.y), color);
                mesh.colored_vertex(egui::pos2(x, highlight.max.y), color);
            }
            mesh.add_triangle(0, 1, 2);
            mesh.add_triangle(2, 1, 3);
            mesh.add_triangle(2, 3, 4);
            mesh.add_triangle(4, 3, 5);
            painter.add(egui::Shape::mesh(mesh));
        }

        response
    }
}
