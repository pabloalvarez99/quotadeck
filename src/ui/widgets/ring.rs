//! Medidor de anillo: arco de 270° con el hueco abajo.
//!
//! El arco se pinta con un degradado del color de estado, de una versión apagada
//! al comienzo a la saturada en la punta, para que el ojo siga la dirección de
//! avance. Los extremos se rematan con círculos porque epaint no tiene remate
//! redondo en trazos de camino.

use std::f32::consts::PI;

use egui::{Color32, Pos2, Rect, Response, Sense, Shape, Ui, Vec2, epaint::PathStroke};

use crate::model::Severity;
use crate::ui::theme;

/// Arranca abajo-izquierda y barre 270° en sentido horario, dejando 90° de hueco
/// centrado abajo, donde va la etiqueta.
const START_DEG: f32 = 135.0;
const SWEEP_DEG: f32 = 270.0;
const SEGMENTS: usize = 96;

pub struct RingGauge {
    percent: f32,
    label: String,
    severity: Severity,
    diameter: f32,
    thickness: f32,
}

impl RingGauge {
    pub fn new(percent: f32, label: impl Into<String>, severity: Severity) -> Self {
        Self {
            percent: percent.clamp(0.0, 100.0),
            label: label.into(),
            severity,
            diameter: 104.0,
            thickness: 8.0,
        }
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::splat(self.diameter), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let center = rect.center();
        let radius = (self.diameter - self.thickness) * 0.5;
        let color = theme::severity_color(self.severity);
        let painter = ui.painter();

        // Riel completo.
        painter.add(Shape::Path(egui::epaint::PathShape::line(
            arc_points(center, radius, START_DEG, SWEEP_DEG, SEGMENTS),
            PathStroke::new(self.thickness, theme::TRACK),
        )));

        let swept = SWEEP_DEG * self.percent / 100.0;
        if swept > 0.5 {
            let segments = ((SEGMENTS as f32 * swept / SWEEP_DEG).ceil() as usize).max(2);
            let points = arc_points(center, radius, START_DEG, swept, segments);

            // El degradado se resuelve por posición: se recupera el ángulo del
            // punto respecto al centro y se lo normaliza sobre el barrido.
            let dim = theme::mix(color, theme::CARD, 0.55);
            let stroke = PathStroke::new_uv(self.thickness, move |_: Rect, pos: Pos2| {
                let angle = (pos.y - center.y).atan2(pos.x - center.x).to_degrees();
                let travelled = (angle - START_DEG).rem_euclid(360.0);
                theme::mix(dim, color, (travelled / swept.max(1.0)).clamp(0.0, 1.0))
            });
            painter.add(Shape::Path(egui::epaint::PathShape::line(points, stroke)));

            // Remates redondos en los dos extremos del progreso.
            let cap = self.thickness * 0.5;
            painter.circle_filled(polar(center, radius, START_DEG), cap, dim);
            painter.circle_filled(polar(center, radius, START_DEG + swept), cap, color);

            // Halo tenue solo cuando importa: en crítico el anillo debe llamar.
            if self.severity == Severity::Crit {
                painter.circle_filled(
                    polar(center, radius, START_DEG + swept),
                    cap * 2.2,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40),
                );
            }
        }

        // El número se ancla al centro y la etiqueta va en el hueco de abajo.
        painter.text(
            center - Vec2::new(0.0, 6.0),
            egui::Align2::CENTER_CENTER,
            format!("{:.0}", self.percent),
            theme::font(theme::UI_BOLD, self.diameter * 0.30),
            theme::TEXT,
        );
        painter.text(
            center + Vec2::new(0.0, self.diameter * 0.20),
            egui::Align2::CENTER_CENTER,
            self.label.to_uppercase(),
            theme::font(theme::UI_MEDIUM, 10.0),
            theme::TEXT_FAINT,
        );

        response
    }
}

fn polar(center: Pos2, radius: f32, degrees: f32) -> Pos2 {
    let rad = degrees * PI / 180.0;
    center + Vec2::new(rad.cos(), rad.sin()) * radius
}

fn arc_points(center: Pos2, radius: f32, start: f32, sweep: f32, segments: usize) -> Vec<Pos2> {
    (0..=segments)
        .map(|i| polar(center, radius, start + sweep * i as f32 / segments as f32))
        .collect()
}
