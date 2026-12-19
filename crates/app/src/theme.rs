//! Visual Studio 2026 inspired dark theme and font setup.
//!
//! The application deliberately ships no fonts: it uses the fonts that already
//! exist on Windows (Segoe UI, Segoe Fluent Icons, Consolas) so the binary stays
//! tiny while looking native.


#![allow(dead_code)]

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke};

// ---------------------------------------------------------------- launch window


pub const LAUNCH_BG: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);

pub const LAUNCH_BG_DEEP: Color32 = Color32::from_rgb(0x1A, 0x15, 0x2F);

pub const LAUNCH_PANEL: Color32 = Color32::from_rgb(0x2A, 0x23, 0x48);

pub const LAUNCH_PANEL_HOVER: Color32 = Color32::from_rgb(0x37, 0x2E, 0x5E);

pub const LAUNCH_SEARCH: Color32 = Color32::from_rgb(0x2D, 0x26, 0x52);

pub const LAUNCH_SEARCH_BOX: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);

pub const LAUNCH_BORDER: Color32 = Color32::from_rgb(0x41, 0x37, 0x6E);

pub const LAUNCH_TEXT: Color32 = Color32::from_rgb(0xF7, 0xF4, 0xFF);

pub const LAUNCH_DIM: Color32 = Color32::from_rgb(0xBD, 0xB6, 0xD8);

pub const LAUNCH_ACCENT: Color32 = Color32::from_rgb(0xC9, 0xB8, 0xFF);

pub const LAUNCH_BUTTON: Color32 = Color32::from_rgb(0x4B, 0x3F, 0x82);

pub const LAUNCH_BUTTON_HOVER: Color32 = Color32::from_rgb(0x5C, 0x4A, 0x9E);

// ---------------------------------------------------------------- IDE chrome


pub const IDE_BG: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);

pub const PANEL_BG: Color32 = Color32::from_rgb(0x22, 0x22, 0x22);

pub const CHROME_BG: Color32 = Color32::from_rgb(0x20, 0x20, 0x20);

pub const TOOLBAR_BG: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);

pub const MENU_BG: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);

pub const BORDER: Color32 = Color32::from_rgb(0x3B, 0x3B, 0x3B);

pub const BORDER_SOFT: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x2D);

pub const HOVER: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);

pub const SELECTED: Color32 = Color32::from_rgb(0x3E, 0x3E, 0x3E);

pub const SELECTED_STRONG: Color32 = Color32::from_rgb(0x48, 0x48, 0x48);


pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xE4, 0xF5);

pub const TEXT_BRIGHT: Color32 = Color32::from_rgb(0xFA, 0xF8, 0xFF);

pub const TEXT_DIM: Color32 = Color32::from_rgb(0xB8, 0xB0, 0xD8);

pub const TEXT_FAINT: Color32 = Color32::from_rgb(0x8C, 0x84, 0xB0);


pub const ACCENT: Color32 = Color32::from_rgb(0x8B, 0x6B, 0xFF);

pub const ACCENT_BLUE: Color32 = Color32::from_rgb(0x5A, 0xA9, 0xFF);

pub const ACCENT_GREEN: Color32 = Color32::from_rgb(0x5C, 0xC9, 0x6E);

pub const ACCENT_YELLOW: Color32 = Color32::from_rgb(0xE8, 0xC5, 0x6A);


pub const ERROR: Color32 = Color32::from_rgb(0xF1, 0x5B, 0x5B);

pub const WARNING: Color32 = Color32::from_rgb(0xE5, 0xB7, 0x3B);

pub const INFO: Color32 = Color32::from_rgb(0x4F, 0xC1, 0xFF);

pub const SUCCESS: Color32 = Color32::from_rgb(0x6C, 0xCB, 0x5F);


pub const WARN_BANNER_BG: Color32 = Color32::from_rgb(0x35, 0x35, 0x35);

pub const WARN_BANNER_BORDER: Color32 = Color32::from_rgb(0x54, 0x54, 0x54);

pub const WARN_BANNER_TEXT: Color32 = Color32::from_rgb(0xEA, 0xD9, 0xA8);

// Custom title bar controls.

pub const TITLE_BUTTON_HOVER: Color32 = Color32::from_rgb(0x33, 0x33, 0x33);

pub const TITLE_CLOSE_HOVER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);

pub const TITLE_CLOSE_TEXT: Color32 = Color32::from_rgb(0xFF, 0xFF, 0xFF);


pub const STATUS_BG: Color32 = Color32::from_rgb(0x18, 0x18, 0x18);

pub const TAB_ACTIVE_BG: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);

pub const TAB_IDLE_BG: Color32 = Color32::from_rgb(0x25, 0x25, 0x25);

pub const TAB_INACTIVE_BG: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1B);


pub const FOLDER_YELLOW: Color32 = Color32::from_rgb(0xE8, 0xB3, 0x39);

pub const CSHARP_PURPLE: Color32 = Color32::from_rgb(0xA0, 0x7B, 0xE8);

pub const RAZOR_BLUE: Color32 = Color32::from_rgb(0x61, 0xA4, 0xFF);

pub const XAML_BLUE: Color32 = Color32::from_rgb(0x5A, 0xA9, 0xFF);

pub const JSON_GOLD: Color32 = Color32::from_rgb(0xE0, 0xB3, 0x4E);

pub const XML_GOLD: Color32 = Color32::from_rgb(0xE0, 0xB3, 0x4E);

pub const IMAGE_GREEN: Color32 = Color32::from_rgb(0x7C, 0xC7, 0x8A);

pub const GIT_ORANGE: Color32 = Color32::from_rgb(0xE8, 0x8A, 0x4E);


pub const EDITOR_BG: Color32 = Color32::from_rgb(0x1D, 0x1D, 0x1D);

pub const EDITOR_CURRENT_LINE: Color32 = Color32::from_rgb(0x27, 0x27, 0x27);

pub const EDITOR_GUTTER_TEXT: Color32 = Color32::from_rgb(0x8A, 0x82, 0xAE);

pub const EDITOR_GUTTER_TEXT_ACTIVE: Color32 = Color32::from_rgb(0xD8, 0xD2, 0xF0);

pub const EDITOR_CARET: Color32 = Color32::from_rgb(0xD8, 0xD2, 0xF0);

pub const EDITOR_SELECTION: Color32 = Color32::from_rgba_premultiplied(0x52, 0x52, 0x52, 0xB0);


pub const FONT_UI: &str = "segoe-ui";

pub const FONT_UI_SEMIBOLD: &str = "segoe-ui-semibold";

pub const FONT_MONO: &str = "consolas";

pub const FONT_ICONS: &str = "segoe-fluent-icons";

pub const FONT_FA_SOLID: &str = "fa-solid";


pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_UI_SEMIBOLD.into()))
}


pub fn icons(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_ICONS.into()))
}

fn load_font(path: &str) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}

fn windows_font(name: &str) -> Option<Vec<u8>> {
    let windir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    load_font(&format!(r"{windir}\Fonts\{name}"))
}

fn register(
    fonts: &mut FontDefinitions,
    name: &str,
    data: Vec<u8>,
    families: &[FontFamily],
) {
    fonts
        .font_data
        .insert(name.to_owned(), FontData::from_owned(data).into());
    for family in families {
        fonts
            .families
            .entry(family.clone())
            .or_default()
            .insert(0, name.to_owned());
    }
}


fn register_custom_font(
    fonts: &mut FontDefinitions,
    name: &str,
    data: Option<Vec<u8>>,
    family_name: &str,
) {
    let family = FontFamily::Name(family_name.into());
    if let Some(data) = data {
        register(fonts, name, data, &[family]);
    } else {
        let fallback = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        fonts.families.entry(family).or_insert(fallback);
    }
}


pub fn configure(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    if let Some(data) = windows_font("segoeui.ttf") {
        register(
            &mut fonts,
            FONT_UI,
            data,
            &[FontFamily::Proportional],
        );
    }
    register_custom_font(
        &mut fonts,
        FONT_UI_SEMIBOLD,
        windows_font("seguisb.ttf"),
        FONT_UI_SEMIBOLD,
    );
    if let Some(data) = windows_font("consola.ttf") {
        register(&mut fonts, FONT_MONO, data, &[FontFamily::Monospace]);
    }
    let icon_font =
        windows_font("SegoeIcons.ttf").or_else(|| windows_font("segmdl2.ttf"));
    register_custom_font(&mut fonts, FONT_ICONS, icon_font, FONT_ICONS);
    register(
        &mut fonts,
        FONT_FA_SOLID,
        include_bytes!("../assets/fonts/fa-solid-900.ttf").to_vec(),
        &[FontFamily::Name(FONT_FA_SOLID.into())],
    );

    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL_BG;
    visuals.window_fill = CHROME_BG;
    visuals.extreme_bg_color = EDITOR_BG;
    visuals.faint_bg_color = Color32::from_rgb(0x24, 0x24, 0x24);
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = EDITOR_SELECTION;
    visuals.selection.stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    visuals.hyperlink_color = ACCENT_BLUE;
    visuals.warn_fg_color = WARNING;
    visuals.error_fg_color = ERROR;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.window_corner_radius = egui::CornerRadius::same(6);
    visuals.menu_corner_radius = egui::CornerRadius::same(6);
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(160),
    };

    visuals.widgets.noninteractive.bg_fill = PANEL_BG;
    visuals.widgets.noninteractive.weak_bg_fill = PANEL_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SOFT);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(0x2A, 0x2A, 0x2A);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(0x2A, 0x2A, 0x2A);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.bg_fill = HOVER;
    visuals.widgets.hovered.weak_bg_fill = HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    visuals.widgets.active.bg_fill = SELECTED;
    visuals.widgets.active.weak_bg_fill = SELECTED;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    visuals.widgets.open.bg_fill = SELECTED;
    visuals.widgets.open.weak_bg_fill = SELECTED;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, TEXT_BRIGHT);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(3);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.menu_margin = egui::Margin::same(4);
    style.spacing.indent = 16.0;
    style.spacing.interact_size.y = 22.0;
    style.text_styles.insert(egui::TextStyle::Body, FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, FontId::monospace(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(11.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, semibold(17.0));
    ctx.set_style(style);
}

/// Draws the Visual Studio 2026 ribbon logo used in the launch window and menus.

pub fn draw_vs_logo(painter: &egui::Painter, rect: egui::Rect) {
    let w = rect.width();
    let h = rect.height();
    let left = rect.min.x;
    let top = rect.min.y;

    // The logo is built from two angular "ribbons" and a purple dot, close to
    // the 2026 Visual Studio mark but drawn as simple vectors.
    let purple = Color32::from_rgb(0x8B, 0x5C, 0xE8);
    let violet = Color32::from_rgb(0x6D, 0x4B, 0xD6);
    let blue = Color32::from_rgb(0x5A, 0xA9, 0xFF);
    let teal = Color32::from_rgb(0x4E, 0xC9, 0xB0);

    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left + 0.08 * w, top + 0.10 * h),
            egui::pos2(left + 0.46 * w, top + 0.42 * h),
            egui::pos2(left + 0.08 * w, top + 0.74 * h),
            egui::pos2(left + 0.26 * w, top + 0.86 * h),
            egui::pos2(left + 0.62 * w, top + 0.50 * h),
            egui::pos2(left + 0.26 * w, top + 0.14 * h),
        ],
        purple,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left + 0.46 * w, top + 0.10 * h),
            egui::pos2(left + 0.86 * w, top + 0.20 * h),
            egui::pos2(left + 0.86 * w, top + 0.80 * h),
            egui::pos2(left + 0.46 * w, top + 0.90 * h),
            egui::pos2(left + 0.68 * w, top + 0.50 * h),
        ],
        violet,
        Stroke::NONE,
    ));
    painter.circle_filled(
        egui::pos2(left + 0.46 * w, top + 0.50 * h),
        (0.15 * w).min(0.15 * h),
        blue,
    );
    painter.circle_filled(
        egui::pos2(left + 0.46 * w, top + 0.50 * h),
        (0.07 * w).min(0.07 * h),
        teal,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_families_fallback_without_font_data() {
        let mut fonts = FontDefinitions::default();
        register_custom_font(&mut fonts, FONT_UI_SEMIBOLD, None, FONT_UI_SEMIBOLD);
        register_custom_font(&mut fonts, FONT_ICONS, None, FONT_ICONS);

        let semibold_family = FontFamily::Name(FONT_UI_SEMIBOLD.into());
        let icons_family = FontFamily::Name(FONT_ICONS.into());
        assert!(!fonts.families.get(&semibold_family).unwrap().is_empty());
        assert!(!fonts.families.get(&icons_family).unwrap().is_empty());
    }

    #[test]
    fn custom_family_registers_font_when_data_exists() {
        let mut fonts = FontDefinitions::default();
        register_custom_font(&mut fonts, FONT_ICONS, Some(vec![0, 1, 2, 3]), FONT_ICONS);

        let icons_family = FontFamily::Name(FONT_ICONS.into());
        assert_eq!(
            fonts.families.get(&icons_family).unwrap().first().map(String::as_str),
            Some(FONT_ICONS)
        );
    }
}
