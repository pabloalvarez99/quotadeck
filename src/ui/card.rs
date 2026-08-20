//! Tarjeta de cuenta. Es la unidad de lectura del panel.
//!
//! Jerarquía deliberada: primero *quién* (encabezado), después *cuánto queda en
//! lo que se agota antes* (anillo), después las demás ventanas (medidores) y por
//! último la tendencia (sparkline). El anillo siempre muestra la ventana corta si
//! existe, no la más exigida, porque si el anillo cambiara de ventana según el
//! consumo la posición del dato dejaría de ser estable entre refrescos.

use chrono::{DateTime, Local, Utc};
use egui::{Align, CornerRadius, Layout, Margin, Response, Sense, Stroke, Ui, Vec2};

use crate::model::{Account, AccountState, UsageWindow, WindowKind, humanize};
use crate::ui::theme;
use crate::ui::widgets::{LinearMeter, RingGauge, Skeleton, Sparkline};

pub const MIN_WIDTH: f32 = 288.0;

pub fn account_card(ui: &mut Ui, account: &Account, now: DateTime<Utc>) -> Response {
    let id = ui.id().with(("card", &account.id));

    // El estado de hover se lee del cuadro anterior y se interpola, que es como
    // egui resuelve animaciones sin necesitar dos pasadas de layout.
    let hovered = ui
        .ctx()
        .read_response(id)
        .is_some_and(|r| r.hovered() || r.is_pointer_button_down_on());
    let t = ui.ctx().animate_bool_with_time(id.with("hover"), hovered, 0.12);

    let frame = egui::Frame::default()
        .fill(theme::mix(theme::CARD, theme::CARD_HOVER, t))
        .stroke(Stroke::new(
            1.0,
            theme::mix(theme::BORDER, theme::BORDER_HOVER, t),
        ))
        .corner_radius(CornerRadius::same(theme::CARD_RADIUS))
        .inner_margin(Margin::same(20));

    let inner = frame.show(ui, |ui| {
        ui.set_min_width(MIN_WIDTH - 40.0);
        header(ui, account);
        ui.add_space(14.0);
        match &account.state {
            AccountState::Loading => loading_body(ui),
            AccountState::Ready { windows, .. } => ready_body(ui, account, windows, now),
            AccountState::AuthRequired { message, remedy } => {
                notice(ui, theme::WARN, message, remedy.as_deref())
            }
            AccountState::Error { message } => notice(ui, theme::CRIT, message, None),
            AccountState::Unsupported { message } => notice(ui, theme::TEXT_FAINT, message, None),
        }
    });

    ui.interact(inner.response.rect, id, Sense::click())
}

fn header(ui: &mut Ui, account: &Account) {
    ui.horizontal(|ui| {
        // Punto de marca: identifica el proveedor sin gastar ancho en un logo.
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
        ui.painter()
            .circle_filled(dot.center(), 4.0, theme::accent(account.provider));

        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(&account.label)
                .font(theme::font(theme::UI_BOLD, 13.5))
                .color(theme::TEXT),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            status_dot(ui, account);
            if let Some(plan) = &account.plan {
                pill(ui, plan);
            }
        });
    });

    if let Some(email) = &account.email {
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(email)
                .font(theme::font(theme::UI_REGULAR, 11.5))
                .color(theme::TEXT_FAINT),
        );
    }
}

fn status_dot(ui: &mut Ui, account: &Account) {
    let color = match &account.state {
        AccountState::Ready { .. } => theme::severity_color(account.severity()),
        AccountState::Loading => theme::TEXT_FAINT,
        AccountState::AuthRequired { .. } => theme::WARN,
        AccountState::Error { .. } => theme::CRIT,
        AccountState::Unsupported { .. } => theme::TEXT_FAINT,
    };

    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
    let painter = ui.painter();

    // El latido se reserva para crítico: si todo late, nada llama la atención.
    if account.severity() == crate::model::Severity::Crit
        && matches!(account.state, AccountState::Ready { .. })
    {
        let phase = (ui.input(|i| i.time) * 2.0).sin() as f32 * 0.5 + 0.5;
        ui.ctx().request_repaint();
        painter.circle_filled(
            rect.center(),
            4.0 + phase * 3.0,
            egui::Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 50),
        );
    }
    painter.circle_filled(rect.center(), 4.0, color);
}

fn pill(ui: &mut Ui, text: &str) {
    egui::Frame::default()
        .fill(theme::TRACK)
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text.to_uppercase())
                    .font(theme::font(theme::UI_MEDIUM, 9.5))
                    .color(theme::TEXT_DIM),
            );
        });
}

fn loading_body(ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        Skeleton::new(104.0, 104.0).radius(52).show(ui);
    });
    ui.add_space(12.0);
    Skeleton::new(ui.available_width(), 10.0).show(ui);
    ui.add_space(8.0);
    Skeleton::new(ui.available_width(), 10.0).show(ui);
}

fn ready_body(ui: &mut Ui, account: &Account, windows: &[UsageWindow], now: DateTime<Utc>) {
    // Posición estable: la ventana corta manda el anillo aunque no sea la más
    // exigida en este momento.
    let primary = windows
        .iter()
        .find(|w| w.kind == WindowKind::Session)
        .or_else(|| windows.first());

    if let Some(window) = primary {
        // Se anima el valor mostrado, no el dato: el número salta al entero, el
        // arco viaja. Así el porcentaje no titila mientras el anillo se mueve.
        let animated = ui.ctx().animate_value_with_time(
            ui.id().with(("ring", &account.id, &window.id)),
            window.percent_used,
            0.45,
        );

        ui.vertical_centered(|ui| {
            RingGauge::new(animated, &window.label, window.severity()).show(ui);
        });

        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new(reset_caption(window, now))
                    .font(theme::font(theme::UI_REGULAR, 11.5))
                    .color(theme::TEXT_DIM),
            );
        });
    }

    for window in windows.iter().filter(|w| Some(w.id.as_str()) != primary.map(|p| p.id.as_str())) {
        ui.add_space(14.0);
        meter_row(ui, account, window, now);
    }

    if account.history.len() >= 2 {
        ui.add_space(14.0);
        let values: Vec<f32> = account.history.iter().map(|s| s.percent).collect();
        let color = account
            .binding_window()
            .map(|w| theme::severity_color(w.severity()))
            .unwrap_or(theme::TEXT_FAINT);
        Sparkline::new(&values, color).show(ui);
    }
}

fn meter_row(ui: &mut Ui, account: &Account, window: &UsageWindow, now: DateTime<Utc>) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(window.label.to_uppercase())
                .font(theme::font(theme::UI_MEDIUM, 10.0))
                .color(theme::TEXT_FAINT),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{:.0} %", window.percent_used))
                    .font(theme::font(theme::UI_BOLD, 12.0))
                    .color(theme::TEXT),
            );
        });
    });

    ui.add_space(2.0);
    let animated = ui.ctx().animate_value_with_time(
        ui.id().with(("meter", &account.id, &window.id)),
        window.percent_used,
        0.45,
    );
    LinearMeter::new(animated, window.severity())
        .elapsed(window.elapsed_fraction(now))
        .show(ui);

    ui.add_space(2.0);
    ui.label(
        egui::RichText::new(reset_caption(window, now))
            .font(theme::font(theme::UI_REGULAR, 11.0))
            .color(theme::TEXT_FAINT),
    );
}

fn notice(ui: &mut Ui, color: egui::Color32, message: &str, remedy: Option<&str>) {
    ui.add_space(10.0);
    ui.label(
        egui::RichText::new(message)
            .font(theme::font(theme::UI_MEDIUM, 12.5))
            .color(color),
    );
    if let Some(remedy) = remedy {
        ui.add_space(8.0);
        egui::Frame::default()
            .fill(theme::TRACK)
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(remedy)
                        .font(theme::font(theme::UI_REGULAR, 11.5))
                        .color(theme::TEXT_DIM),
                );
            });
    }
    ui.add_space(10.0);
}

/// Ventanas cortas se leen como cuenta regresiva; las largas como fecha, porque
/// "faltan 4 d 6 h" es más difícil de ubicar que "resetea el lun 24, 01:00".
fn reset_caption(window: &UsageWindow, now: DateTime<Utc>) -> String {
    let Some(resets_at) = window.resets_at else {
        return "sin ventana de reset".to_owned();
    };
    let left = window.time_left(now).unwrap_or_default();
    let local = resets_at.with_timezone(&Local);

    if window.kind == WindowKind::Session || left.num_hours() < 24 {
        format!("resetea en {}", humanize(left))
    } else {
        format!("resetea {}", local.format("%a %d, %H:%M"))
    }
}
