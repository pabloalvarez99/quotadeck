//! Paleta, tipografía y ajustes globales de egui.
//!
//! El lenguaje visual es "panel de instrumentos": fondo casi negro, superficies
//! elevadas apenas por encima, y color reservado para señalar estado. Nada de
//! color decorativo — si algo tiene color, es porque comunica un dato.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle};

use crate::model::{ProviderKind, Severity};

pub const CANVAS: Color32 = Color32::from_rgb(0x0A, 0x0B, 0x0D);
pub const CARD: Color32 = Color32::from_rgb(0x13, 0x15, 0x19);
pub const CARD_HOVER: Color32 = Color32::from_rgb(0x18, 0x1B, 0x20);
pub const BORDER: Color32 = Color32::from_rgb(0x22, 0x26, 0x2D);
pub const BORDER_HOVER: Color32 = Color32::from_rgb(0x32, 0x38, 0x42);
pub const TRACK: Color32 = Color32::from_rgb(0x1F, 0x23, 0x2A);

pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEA, 0xED);
pub const TEXT_DIM: Color32 = Color32::from_rgb(0x9A, 0xA1, 0xAC);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x5C, 0x63, 0x6E);

pub const OK: Color32 = Color32::from_rgb(0x3F, 0xB9, 0x50);
pub const WARN: Color32 = Color32::from_rgb(0xD2, 0x99, 0x22);
pub const CRIT: Color32 = Color32::from_rgb(0xF8, 0x51, 0x49);

pub const CARD_RADIUS: u8 = 14;
pub const WINDOW_RADIUS: u8 = 12;

/// Familias tipográficas propias. Segoe UI viene con Windows 11 y se ve nativa,
/// así que no hay que embarcar ni licenciar una fuente para lograr buen tipo.
pub const UI_REGULAR: &str = "ui-regular";
pub const UI_MEDIUM: &str = "ui-medium";
pub const UI_BOLD: &str = "ui-bold";

pub fn severity_color(sev: Severity) -> Color32 {
    match sev {
        Severity::Ok => OK,
        Severity::Warn => WARN,
        Severity::Crit => CRIT,
    }
}

pub fn accent(provider: ProviderKind) -> Color32 {
    let (r, g, b) = provider.accent();
    Color32::from_rgb(r, g, b)
}

/// Mezcla lineal entre dos colores. Se usa para los degradados de los medidores
/// y para los estados de hover.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        f(a.r(), b.r()),
        f(a.g(), b.g()),
        f(a.b(), b.b()),
        f(a.a(), b.a()),
    )
}

pub fn font(family: &str, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(family.into()))
}

pub fn install(ctx: &egui::Context) {
    install_fonts(ctx);

    let mut style = (*ctx.style()).clone();

    style.visuals.dark_mode = true;
    style.visuals.panel_fill = CANVAS;
    style.visuals.window_fill = CARD;
    style.visuals.extreme_bg_color = CANVAS;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.window_corner_radius = CornerRadius::same(WINDOW_RADIUS);
    style.visuals.window_stroke = Stroke::new(1.0, BORDER);
    style.visuals.window_shadow = egui::epaint::Shadow::NONE;
    style.visuals.popup_shadow = egui::epaint::Shadow::NONE;

    // Los widgets nativos de egui solo aparecen en superficies secundarias
    // (ajustes, menús). Se los alinea con la paleta para que no desentonen.
    let w = &mut style.visuals.widgets;
    w.noninteractive.bg_fill = CARD;
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    w.noninteractive.corner_radius = CornerRadius::same(8);
    w.inactive.bg_fill = CARD;
    w.inactive.weak_bg_fill = CARD;
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT_DIM);
    w.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    w.inactive.corner_radius = CornerRadius::same(8);
    w.hovered.bg_fill = CARD_HOVER;
    w.hovered.weak_bg_fill = CARD_HOVER;
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.hovered.bg_stroke = Stroke::new(1.0, BORDER_HOVER);
    w.hovered.corner_radius = CornerRadius::same(8);
    w.active.bg_fill = CARD_HOVER;
    w.active.weak_bg_fill = CARD_HOVER;
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.bg_stroke = Stroke::new(1.0, BORDER_HOVER);
    w.active.corner_radius = CornerRadius::same(8);

    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);

    style.text_styles = [
        (TextStyle::Small, font(UI_REGULAR, 11.0)),
        (TextStyle::Body, font(UI_REGULAR, 13.0)),
        (TextStyle::Button, font(UI_MEDIUM, 13.0)),
        (TextStyle::Heading, font(UI_BOLD, 16.0)),
        (TextStyle::Monospace, font(UI_REGULAR, 12.0)),
    ]
    .into();

    ctx.set_style(style);
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    // Cadena de respaldo por peso: si un archivo no está, se cae al siguiente, y
    // en el peor caso a la fuente que trae egui. La app nunca queda sin texto.
    let sources: [(&str, &[&str]); 3] = [
        (UI_REGULAR, &["segoeui.ttf", "SegUIVar.ttf"]),
        (UI_MEDIUM, &["segoeuisl.ttf", "segoeui.ttf", "SegUIVar.ttf"]),
        (UI_BOLD, &["segoeuib.ttf", "segoeui.ttf", "SegUIVar.ttf"]),
    ];

    for (family, candidates) in sources {
        let loaded = candidates.iter().find_map(|file| {
            let path = std::path::Path::new(r"C:\Windows\Fonts").join(file);
            std::fs::read(path).ok()
        });

        let fallback = FontFamily::Proportional;
        match loaded {
            Some(bytes) => {
                fonts
                    .font_data
                    .insert(family.to_owned(), std::sync::Arc::new(FontData::from_owned(bytes)));
                fonts
                    .families
                    .insert(FontFamily::Name(family.into()), vec![family.to_owned()]);
            }
            None => {
                let default = fonts.families[&fallback].clone();
                fonts.families.insert(FontFamily::Name(family.into()), default);
            }
        }
    }

    ctx.set_fonts(fonts);
}
