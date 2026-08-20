//! Vista compacta: una línea por cuenta, pensada para vivir siempre encima en
//! una esquina de la pantalla. Solo entra lo que hace falta para decidir si
//! seguís donde estás o te cambiás de cuenta.

use egui::{Align, Layout, Sense, Ui, Vec2};

use crate::model::{Account, AccountState, recommended};
use crate::ui::theme;

pub const SIZE: Vec2 = Vec2::new(390.0, 148.0);

pub fn compact(ui: &mut Ui, accounts: &[Account]) {
    let best = recommended(accounts).map(|a| a.id.clone());

    for account in accounts {
        row(ui, account, best.as_deref() == Some(account.id.as_str()));
        ui.add_space(6.0);
    }

    if accounts.is_empty() {
        ui.add_space(20.0);
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("sin cuentas configuradas")
                    .font(theme::font(theme::UI_REGULAR, 11.5))
                    .color(theme::TEXT_FAINT),
            );
        });
    }
}

fn row(ui: &mut Ui, account: &Account, is_best: bool) {
    ui.horizontal(|ui| {
        let (dot, _) = ui.allocate_exact_size(Vec2::splat(7.0), Sense::hover());
        ui.painter()
            .circle_filled(dot.center(), 3.5, theme::accent(account.provider));

        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(&account.label)
                .font(theme::font(
                    if is_best { theme::UI_BOLD } else { theme::UI_MEDIUM },
                    12.0,
                ))
                .color(if is_best { theme::TEXT } else { theme::TEXT_DIM }),
        );

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            match &account.state {
                AccountState::Ready { windows, .. } => {
                    // Se muestran en orden inverso porque el layout es de derecha
                    // a izquierda: así queda «5h · 7d» leído normalmente.
                    for window in windows.iter().rev().take(2) {
                        ui.label(
                            egui::RichText::new(format!("{:.0}", window.percent_used))
                                .font(theme::font(theme::UI_BOLD, 12.5))
                                .color(theme::severity_color(window.severity())),
                        );
                        ui.label(
                            egui::RichText::new(short_label(&window.label))
                                .font(theme::font(theme::UI_REGULAR, 10.0))
                                .color(theme::TEXT_FAINT),
                        );
                    }
                }
                AccountState::Loading => {
                    ui.label(
                        egui::RichText::new("…")
                            .font(theme::font(theme::UI_REGULAR, 12.0))
                            .color(theme::TEXT_FAINT),
                    );
                }
                AccountState::AuthRequired { .. } => {
                    ui.label(
                        egui::RichText::new("sesión")
                            .font(theme::font(theme::UI_MEDIUM, 11.0))
                            .color(theme::WARN),
                    );
                }
                AccountState::Error { .. } => {
                    ui.label(
                        egui::RichText::new("error")
                            .font(theme::font(theme::UI_MEDIUM, 11.0))
                            .color(theme::CRIT),
                    );
                }
                AccountState::Unsupported { .. } => {
                    ui.label(
                        egui::RichText::new("s/d")
                            .font(theme::font(theme::UI_REGULAR, 11.0))
                            .color(theme::TEXT_FAINT),
                    );
                }
            }
        });
    });
}

fn short_label(label: &str) -> &str {
    match label {
        "sesión" => "5h",
        "semana" => "7d",
        other => other,
    }
}
