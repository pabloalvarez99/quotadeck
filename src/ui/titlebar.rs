//! Barra de título propia. La ventana va sin decoración nativa para poder
//! redondear las esquinas y mantener la paleta hasta el borde, así que el
//! arrastre, el maximizar y los botones se implementan acá.
//!
//! Los íconos se pintan a mano en vez de usar una fuente de símbolos: garantiza
//! grosor de trazo uniforme con el resto del panel y no agrega dependencia.

use egui::{Align, Color32, Layout, PointerButton, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};

use crate::ui::theme;

pub const HEIGHT: f32 = 44.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Refresh,
    ToggleCompact,
}

pub struct TitleBarState {
    pub refreshing: bool,
    pub compact: bool,
    pub subtitle: String,
}

pub fn title_bar(ui: &mut Ui, state: &TitleBarState) -> Action {
    let mut action = Action::None;

    let bar = Rect::from_min_size(
        ui.max_rect().min,
        Vec2::new(ui.max_rect().width(), HEIGHT),
    );
    let mut bar_ui = ui.new_child(egui::UiBuilder::new().max_rect(bar).layout(
        Layout::left_to_right(Align::Center),
    ));

    bar_ui.add_space(18.0);
    brand(&mut bar_ui);

    bar_ui.add_space(10.0);
    bar_ui.label(
        egui::RichText::new(&state.subtitle)
            .font(theme::font(theme::UI_REGULAR, 11.5))
            .color(theme::TEXT_FAINT),
    );

    bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add_space(8.0);
        if icon_button(ui, Icon::Close).clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if icon_button(ui, Icon::Minimize).clicked() {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        if icon_button(ui, Icon::Compact(state.compact)).clicked() {
            action = Action::ToggleCompact;
        }
        if icon_button(ui, Icon::Refresh(state.refreshing)).clicked() {
            action = Action::Refresh;
        }
    });

    // El arrastre se registra sobre toda la franja, después de los botones, para
    // que estos ganen el evento cuando el puntero cae encima de ellos.
    let drag = ui.interact(bar, ui.id().with("titlebar-drag"), Sense::click_and_drag());
    if drag.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag.double_clicked() && !state.compact {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    }

    ui.advance_cursor_after_rect(bar);
    action
}

fn brand(ui: &mut Ui) {
    // Marca mínima: tres barras de altura creciente, que es lo que el panel mide.
    let (rect, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
    let painter = ui.painter();
    for (i, (height, color)) in [(5.0, theme::OK), (9.0, theme::WARN), (13.0, theme::CRIT)]
        .into_iter()
        .enumerate()
    {
        let x = rect.min.x + i as f32 * 5.0;
        painter.rect_filled(
            Rect::from_min_max(
                Pos2::new(x, rect.max.y - height),
                Pos2::new(x + 3.0, rect.max.y),
            ),
            egui::CornerRadius::same(1),
            color,
        );
    }

    ui.add_space(9.0);
    ui.label(
        egui::RichText::new("QuotaDeck")
            .font(theme::font(theme::UI_BOLD, 13.0))
            .color(theme::TEXT),
    );
}

#[derive(Clone, Copy)]
enum Icon {
    Refresh(bool),
    Compact(bool),
    Minimize,
    Close,
}

fn icon_button(ui: &mut Ui, icon: Icon) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.1);

    let painter = ui.painter();
    if t > 0.0 {
        let hover_fill = if matches!(icon, Icon::Close) {
            Color32::from_rgba_unmultiplied(0xF8, 0x51, 0x49, (60.0 * t) as u8)
        } else {
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, (18.0 * t) as u8)
        };
        painter.rect_filled(rect, egui::CornerRadius::same(7), hover_fill);
    }

    let color = theme::mix(theme::TEXT_DIM, theme::TEXT, t);
    let stroke = Stroke::new(1.4, color);
    let c = rect.center();

    match icon {
        Icon::Refresh(spinning) => {
            // Arco de 280° con punta de flecha; gira mientras hay poll en vuelo.
            let phase = if spinning {
                ui.ctx().request_repaint();
                (ui.input(|i| i.time) * 220.0) as f32 % 360.0
            } else {
                0.0
            };
            let radius = 5.5;
            let points: Vec<Pos2> = (0..=40)
                .map(|i| {
                    let deg = phase - 130.0 + 280.0 * i as f32 / 40.0;
                    let rad = deg.to_radians();
                    c + Vec2::new(rad.cos(), rad.sin()) * radius
                })
                .collect();
            painter.add(egui::Shape::Path(egui::epaint::PathShape::line(
                points,
                egui::epaint::PathStroke::new(1.4, color),
            )));
            let tip_deg = (phase + 150.0).to_radians();
            let tip = c + Vec2::new(tip_deg.cos(), tip_deg.sin()) * radius;
            let dir = Vec2::new(-tip_deg.sin(), tip_deg.cos());
            let side = Vec2::new(tip_deg.cos(), tip_deg.sin());
            painter.add(egui::Shape::convex_polygon(
                vec![
                    tip + dir * 3.2,
                    tip - dir * 1.6 + side * 2.6,
                    tip - dir * 1.6 - side * 2.6,
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Compact(compact) => {
            let outer = Rect::from_center_size(c, Vec2::new(13.0, 11.0));
            painter.rect_stroke(
                outer,
                egui::CornerRadius::same(2),
                stroke,
                egui::StrokeKind::Inside,
            );
            // Expandido: la línea marca el borde que se va a plegar. Compacto: el
            // relleno indica que se vuelve a la vista completa.
            let bar = if compact {
                Rect::from_min_max(outer.min + Vec2::new(1.5, 1.5), outer.max - Vec2::splat(1.5))
            } else {
                Rect::from_min_max(
                    Pos2::new(outer.min.x + 1.5, outer.center().y),
                    outer.max - Vec2::new(1.5, 1.5),
                )
            };
            painter.rect_filled(bar, egui::CornerRadius::same(1), color);
        }
        Icon::Minimize => {
            painter.line_segment([c - Vec2::new(6.0, 0.0), c + Vec2::new(6.0, 0.0)], stroke);
        }
        Icon::Close => {
            painter.line_segment([c - Vec2::splat(5.0), c + Vec2::splat(5.0)], stroke);
            painter.line_segment(
                [c + Vec2::new(-5.0, 5.0), c + Vec2::new(5.0, -5.0)],
                stroke,
            );
        }
    }

    response
}

/// Agarradera de redimensionado en la esquina inferior derecha. Sin decoración
/// nativa el borde de resize desaparece, así que hay que reponerlo a mano.
pub fn resize_grip(ui: &mut Ui, window: Rect) {
    let size = 16.0;
    let rect = Rect::from_min_max(window.max - Vec2::splat(size), window.max);
    let response = ui.interact(rect, ui.id().with("resize-grip"), Sense::drag());

    if response.hovered() || response.dragged() {
        ui.ctx()
            .set_cursor_icon(egui::CursorIcon::ResizeNwSe);
    }
    if response.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::BeginResize(
            egui::viewport::ResizeDirection::SouthEast,
        ));
    }

    let painter = ui.painter();
    let color = if response.hovered() {
        theme::TEXT_DIM
    } else {
        theme::BORDER_HOVER
    };
    for i in 1..=3 {
        let offset = i as f32 * 3.5;
        painter.line_segment(
            [
                Pos2::new(rect.max.x - offset, rect.max.y - 3.0),
                Pos2::new(rect.max.x - 3.0, rect.max.y - offset),
            ],
            Stroke::new(1.2, color),
        );
    }
}
