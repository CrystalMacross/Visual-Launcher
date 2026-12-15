//! Farben, Schriften und globale Stile.

use std::sync::Arc;

use egui::{Color32, Context, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub use egui_phosphor::fill as icons_fill;
pub use egui_phosphor::regular as icons;

pub const BLUE: Color32 = Color32::from_rgb(10, 132, 255);
pub const GREEN: Color32 = Color32::from_rgb(48, 209, 88);
pub const ORANGE: Color32 = Color32::from_rgb(255, 159, 10);
pub const RED: Color32 = Color32::from_rgb(255, 69, 58);
pub const CYAN: Color32 = Color32::from_rgb(100, 210, 255);
pub const INDIGO: Color32 = Color32::from_rgb(94, 92, 230);

/// Weiß mit Alpha (vormultipliziert, daher `const`).
pub const fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}

pub const TEXT: Color32 = white(244);
pub const TEXT_SECONDARY: Color32 = white(170);
pub const TEXT_TERTIARY: Color32 = white(110);

static INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.otf");
static INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.otf");
static INTER_DISPLAY: &[u8] = include_bytes!("../assets/fonts/InterDisplay-SemiBold.otf");

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}
/// Phosphor „Regular“ (Linien-Symbole).
pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
/// Phosphor „Fill“ (gefüllte Symbole).
pub fn icon_fill(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("phosphor-fill".into()))
}

fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("inter".into(), Arc::new(FontData::from_static(INTER_REGULAR)));
    fonts.font_data.insert("inter-semibold".into(), Arc::new(FontData::from_static(INTER_SEMIBOLD)));
    fonts.font_data.insert("inter-display".into(), Arc::new(FontData::from_static(INTER_DISPLAY)));

    let fallback: Vec<String> = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let mut proportional = vec!["inter".to_string()];
    proportional.extend(fallback.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, proportional);

    for (name, face) in [("semibold", "inter-semibold"), ("display", "inter-display")] {
        let mut list = vec![face.to_string(), "inter".to_string()];
        list.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(name.into()), list);
    }

    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    egui_phosphor::add_font_bytes_as_family(&mut fonts, "phosphor-fill", egui_phosphor::Variant::Fill.font_bytes());
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &Context) {
    install_fonts(ctx);
    ctx.set_theme(egui::ThemePreference::Dark);
    ctx.all_styles_mut(|style| {
        style.text_styles.insert(TextStyle::Heading, display(30.0));
        style.text_styles.insert(TextStyle::Body, regular(14.5));
        style.text_styles.insert(TextStyle::Button, semibold(14.5));
        style.text_styles.insert(TextStyle::Small, regular(12.0));
        style.text_styles.insert(TextStyle::Monospace, mono(12.5));
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 8.0);
        style.spacing.scroll = egui::style::ScrollStyle::floating();
        style.spacing.scroll.floating_width = 5.0;
        style.spacing.scroll.bar_width = 8.0;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.panel_fill = Color32::TRANSPARENT;
        style.visuals.window_fill = Color32::from_rgba_unmultiplied(28, 32, 52, 235);
        style.visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
        style.visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(10, 132, 255, 140);
        style.visuals.selection.stroke = egui::Stroke::new(1.0, Color32::WHITE);
        style.visuals.text_cursor.stroke = egui::Stroke::new(1.5, Color32::WHITE);
        style.visuals.widgets.noninteractive.bg_stroke = egui::Stroke::NONE;
    });
}
