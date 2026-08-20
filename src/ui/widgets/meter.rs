//! Medidor lineal con marcador de ritmo.
//!
//! El marcador es lo que distingue este panel de una barra de progreso común:
//! muestra dónde *debería* estar el consumo si fuera parejo con el reloj de la
//! ventana. Relleno pasado del tick = estás quemando más rápido que el tiempo y
//! te vas a quedar sin ventana antes del reset. Relleno antes del tick = vas
//! sobrado. La lectura es instantánea y no requiere hacer cuentas.

use egui::{CornerRadius, Rect, Response, Sense, Ui, Vec2};

use crate::model::Severity;
use crate::ui::theme;

const BAR_HEIGHT: f32 = 6.0;
const TICK_HEIGHT: f32 = 14.0;

pub struct LinearMeter {
    percent: f32,
    /// Fracción 0..1 de la ventana transcurrida. `None` en ventanas sin reloj.
    elapsed: Option<f32>,
    severity: Severity,
}

impl LinearMeter {
    pub fn new(percent: f32, severity: Severity) -> Self {
        Self {
            percent: percent.clamp(0.0, 100.0),
            elapsed: None,
            severity,
        }
    }

    pub fn elapsed(mut self, elapsed: Option<f32>) -> Self {
        self.elapsed = elapsed;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let width = ui.available_width();
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, TICK_HEIGHT), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let painter = ui.painter();
        let color = theme::severity_color(self.severity);
        let radius = CornerRadius::same((BAR_HEIGHT * 0.5) as u8);

        let bar = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), BAR_HEIGHT));
        painter.rect_filled(bar, radius, theme::TRACK);

        let filled = bar.width() * self.percent / 100.0;
        if filled > 0.5 {
            let fill_rect = Rect::from_min_size(bar.min, Vec2::new(filled, BAR_HEIGHT));
            // Degradado corto: arranca apagado y llega saturado en la punta, lo
            // que hace legible el borde del relleno incluso en valores bajos.
            let mesh = horizontal_gradient(
                fill_rect,
                theme::mix(color, theme::CARD, 0.45),
                color,
            );
            painter.add(mesh);
            painter.rect_filled(
                Rect::from_min_size(
                    egui::pos2(fill_rect.max.x - BAR_HEIGHT.min(filled), fill_rect.min.y),
                    Vec2::new(BAR_HEIGHT.min(filled), BAR_HEIGHT),
                ),
                radius,
                color,
            );
        }

        if let Some(elapsed) = self.elapsed {
            let x = bar.min.x + bar.width() * elapsed.clamp(0.0, 1.0);
            let tick = Rect::from_center_size(
                egui::pos2(x, rect.center().y),
                Vec2::new(2.0, TICK_HEIGHT),
            );
            // El tick va sobre el relleno y con color propio para que se lea
            // tanto sobre el riel oscuro como sobre la barra saturada.
            painter.rect_filled(tick, CornerRadius::same(1), theme::TEXT_DIM);
        }

        response
    }
}

/// epaint no expone relleno con degradado, así que se arma una malla de dos
/// triángulos con color por vértice.
fn horizontal_gradient(rect: Rect, left: egui::Color32, right: egui::Color32) -> egui::Shape {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    egui::Shape::mesh(mesh)
}
