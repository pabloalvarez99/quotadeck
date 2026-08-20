//! Vista principal: rejilla de tarjetas que envuelve sola, más la barra de
//! recomendación. La rejilla se calcula a partir del ancho disponible en vez de
//! fijar columnas, así la ventana se puede achicar a una sola columna sin que la
//! tarjeta se rompa.

use chrono::{DateTime, Utc};
use egui::{Align, CornerRadius, Layout, Margin, Stroke, Ui, Vec2};

use crate::model::{Account, AccountState, recommended};
use crate::ui::card::{MIN_WIDTH, account_card};
use crate::ui::theme;

const GAP: f32 = 16.0;

pub fn dashboard(ui: &mut Ui, accounts: &[Account], now: DateTime<Utc>) -> Option<String> {
    let mut clicked = None;

    if accounts.is_empty() {
        empty_state(ui);
        return None;
    }

    let available = ui.available_width();
    let columns = (((available + GAP) / (MIN_WIDTH + GAP)).floor() as usize).max(1);
    let card_width = (available - GAP * (columns - 1) as f32) / columns as f32;

    for row in accounts.chunks(columns) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for account in row {
                ui.allocate_ui(Vec2::new(card_width, 0.0), |ui| {
                    ui.set_width(card_width);
                    if account_card(ui, account, now).clicked() {
                        clicked = Some(account.id.clone());
                    }
                });
            }
        });
        ui.add_space(GAP);
    }

    recommendation(ui, accounts);
    clicked
}

/// Barra de decisión: responde la única pregunta que el panel existe para
/// responder, sin obligar a comparar tres tarjetas a ojo.
fn recommendation(ui: &mut Ui, accounts: &[Account]) {
    let ready = accounts
        .iter()
        .filter(|a| matches!(a.state, AccountState::Ready { .. }))
        .count();
    if ready < 2 {
        return;
    }

    let Some(best) = recommended(accounts) else {
        return;
    };
    let Some(headroom) = best.headroom() else {
        return;
    };

    let accent = theme::accent(best.provider);
    egui::Frame::default()
        .fill(theme::CARD)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(16, 11))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("SEGUÍ EN")
                        .font(theme::font(theme::UI_MEDIUM, 10.0))
                        .color(theme::TEXT_FAINT),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(&best.label)
                        .font(theme::font(theme::UI_BOLD, 13.0))
                        .color(accent),
                );
                ui.label(
                    egui::RichText::new(format!("· {headroom:.0} % libre"))
                        .font(theme::font(theme::UI_REGULAR, 12.0))
                        .color(theme::TEXT_DIM),
                );

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if let Some(window) = best.binding_window() {
                        ui.label(
                            egui::RichText::new(format!(
                                "acotado por {} ({:.0} %)",
                                window.label, window.percent_used
                            ))
                            .font(theme::font(theme::UI_REGULAR, 11.0))
                            .color(theme::TEXT_FAINT),
                        );
                    }
                });
            });
        });
}

fn empty_state(ui: &mut Ui) {
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        ui.label(
            egui::RichText::new("Todavía no hay cuentas")
                .font(theme::font(theme::UI_BOLD, 15.0))
                .color(theme::TEXT),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(
                "Logueate con una cuenta en su CLI y usá «Importar cuenta activa».",
            )
            .font(theme::font(theme::UI_REGULAR, 12.5))
            .color(theme::TEXT_DIM),
        );
    });
}
