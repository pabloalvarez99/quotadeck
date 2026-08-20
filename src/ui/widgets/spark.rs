//! Sparkline del historial reciente, con relleno degradado hacia la base.
//!
//! El relleno bajo la curva es cóncavo, así que no sirve `convex_polygon`: se
//! arma una tira de cuadriláteros con alfa que decae hacia abajo.

use egui::{Color32, Pos2, Rect, Response, Sense, Shape, Ui, Vec2, epaint::PathStroke};

use crate::ui::theme;

pub struct Sparkline<'a> {
    values: &'a [f32],
    color: Color32,
    height: f32,
}

impl<'a> Sparkline<'a> {
    pub fn new(values: &'a [f32], color: Color32) -> Self {
        Self {
            values,
            color,
            height: 28.0,
        }
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let width = ui.available_width();
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, self.height), Sense::hover());
        if !ui.is_rect_visible(rect) || self.values.len() < 2 {
            return response;
        }

        // La escala se fija al rango observado con un piso de 10 puntos, para
        // que una serie plana no se convierta en ruido amplificado.
        let (lo, hi) = self.values.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| {
            (lo.min(*v), hi.max(*v))
        });
        let span = (hi - lo).max(10.0);
        let base = lo - (span - (hi - lo)) * 0.5;

        let points: Vec<Pos2> = self
            .values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let t = i as f32 / (self.values.len() - 1) as f32;
                let norm = ((v - base) / span).clamp(0.0, 1.0);
                Pos2::new(
                    rect.min.x + rect.width() * t,
                    rect.max.y - rect.height() * norm,
                )
            })
            .collect();

        let painter = ui.painter();
        painter.add(area_fill(&points, rect, self.color));
        painter.add(Shape::Path(egui::epaint::PathShape::line(
            points.clone(),
            PathStroke::new(1.5, self.color),
        )));

        if let Some(last) = points.last() {
            painter.circle_filled(*last, 2.5, self.color);
        }

        response
    }
}

fn area_fill(points: &[Pos2], rect: Rect, color: Color32) -> Shape {
    let top = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 48);
    let bottom = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);

    let mut mesh = egui::Mesh::default();
    for (i, p) in points.iter().enumerate() {
        mesh.colored_vertex(*p, top);
        mesh.colored_vertex(Pos2::new(p.x, rect.max.y), bottom);
        if i > 0 {
            let base = (i as u32 - 1) * 2;
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base + 2, base + 1, base + 3);
        }
    }
    Shape::mesh(mesh)
}
