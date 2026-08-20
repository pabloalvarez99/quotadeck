//! Estado de la aplicación y ruteo entre la vista completa y la compacta.

use chrono::{DateTime, Utc};
use egui::{CornerRadius, Margin, Stroke, Vec2};

use crate::model::Account;
use crate::ui::{compact, dashboard, theme, titlebar};

/// Tamaño al que vuelve la ventana al salir del modo compacto.
const FULL_SIZE: Vec2 = Vec2::new(1060.0, 660.0);

pub struct QuotaDeckApp {
    accounts: Vec<Account>,
    compact: bool,
    refreshing: bool,
    last_refresh: DateTime<Utc>,
    /// Cuenta expandida en la vista completa. Se usa desde la Ola 2, cuando la
    /// tarjeta gana panel de detalle.
    selected: Option<String>,
}

impl QuotaDeckApp {
    pub fn new(accounts: Vec<Account>) -> Self {
        Self {
            accounts,
            compact: false,
            refreshing: false,
            last_refresh: Utc::now(),
            selected: None,
        }
    }

    fn subtitle(&self) -> String {
        if self.refreshing {
            return "actualizando…".to_owned();
        }
        let secs = (Utc::now() - self.last_refresh).num_seconds().max(0);
        match secs {
            0..=59 => "actualizado recién".to_owned(),
            60..=3599 => format!("hace {} min", secs / 60),
            _ => format!("hace {} h", secs / 3600),
        }
    }

    fn set_compact(&mut self, ctx: &egui::Context, compact: bool) {
        self.compact = compact;
        let (size, level) = if compact {
            (
                Vec2::new(compact::SIZE.x, compact::SIZE.y + titlebar::HEIGHT),
                egui::WindowLevel::AlwaysOnTop,
            )
        } else {
            (FULL_SIZE, egui::WindowLevel::Normal)
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
    }
}

impl eframe::App for QuotaDeckApp {
    /// La ventana va sin decoración y transparente para poder redondear las
    /// esquinas, así que el fondo lo pinta el panel central, no el compositor.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Utc::now();

        let panel = egui::Frame::default()
            .fill(theme::CANVAS)
            .stroke(Stroke::new(1.0, theme::BORDER))
            .corner_radius(CornerRadius::same(theme::WINDOW_RADIUS));

        egui::CentralPanel::default()
            .frame(panel)
            .show(ctx, |ui| {
                let window_rect = ui.max_rect();

                let action = titlebar::title_bar(
                    ui,
                    &titlebar::TitleBarState {
                        refreshing: self.refreshing,
                        compact: self.compact,
                        subtitle: self.subtitle(),
                    },
                );

                match action {
                    titlebar::Action::Refresh => {
                        // La Ola 1 reemplaza esto por un poll real.
                        self.last_refresh = now;
                    }
                    titlebar::Action::ToggleCompact => {
                        let compact = !self.compact;
                        self.set_compact(ctx, compact);
                    }
                    titlebar::Action::None => {}
                }

                if self.compact {
                    egui::Frame::default()
                        .inner_margin(Margin::symmetric(16, 8))
                        .show(ui, |ui| compact::compact(ui, &self.accounts));
                } else {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            egui::Frame::default()
                                .inner_margin(Margin {
                                    left: 20,
                                    right: 20,
                                    top: 6,
                                    bottom: 20,
                                })
                                .show(ui, |ui| {
                                    if let Some(id) =
                                        dashboard::dashboard(ui, &self.accounts, now)
                                    {
                                        self.selected =
                                            (self.selected.as_deref() != Some(id.as_str()))
                                                .then_some(id);
                                    }
                                });
                        });

                    titlebar::resize_grip(ui, window_rect);
                }
            });

        // Las cuentas regresivas se refrescan una vez por segundo; el resto del
        // tiempo la app no pide cuadros y no consume CPU.
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }
}
