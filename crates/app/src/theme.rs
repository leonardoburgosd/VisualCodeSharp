//! Visual Studio 2026 inspired theme (dark and light) and font setup.
//!
//! The application deliberately ships no fonts: it uses the fonts that already
//! exist on Windows (Segoe UI, Segoe Fluent Icons, Consolas) so the binary stays
//! tiny while looking native.
//!
//! Spec 079: the palette is selected at runtime with `set_theme` and read with
//! `current()`. The dark palette is the original one (specs 006/022); the light
//! palette is a parallel set of constants with the same structure.

#![allow(dead_code)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke};

/// Tema de la aplicación (spec 079, FR-001).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }
}

/// Convierte el valor guardado en `settings.json` en un tema. Cualquier valor
/// distinto de `"light"` usa el tema oscuro.
pub fn theme_from_str(s: &str) -> Theme {
    if s.trim().eq_ignore_ascii_case("light") {
        Theme::Light
    } else {
        Theme::Dark
    }
}

/// Paleta completa de la interfaz. El tema oscuro conserva los valores
/// originales; el claro usa la variante definida en la spec 079 (FR-001).
pub struct Palette {
    pub launch_bg: Color32,
    pub launch_bg_deep: Color32,
    pub launch_panel: Color32,
    pub launch_panel_hover: Color32,
    pub launch_search: Color32,
    pub launch_search_box: Color32,
    pub launch_border: Color32,
    pub launch_text: Color32,
    pub launch_dim: Color32,
    pub launch_accent: Color32,
    pub launch_button: Color32,
    pub launch_button_hover: Color32,

    pub modal_bg: Color32,
    pub modal_field_bg: Color32,
    pub modal_hover_bg: Color32,
    pub modal_selected_bg: Color32,
    pub modal_border: Color32,
    pub modal_button_bg: Color32,
    pub modal_text: Color32,
    pub modal_text_dim: Color32,

    pub ide_bg: Color32,
    pub panel_bg: Color32,
    pub chrome_bg: Color32,
    pub toolbar_bg: Color32,
    pub menu_bg: Color32,
    pub menu_item_hover: Color32,
    pub menu_text: Color32,
    pub border: Color32,
    pub border_soft: Color32,
    pub hover: Color32,
    pub selected: Color32,
    pub selected_strong: Color32,

    pub text: Color32,
    pub text_bright: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,

    pub accent: Color32,
    pub accent_blue: Color32,
    pub accent_green: Color32,
    pub accent_yellow: Color32,
    pub error: Color32,
    pub warning: Color32,
    pub info: Color32,
    pub success: Color32,

    pub warn_banner_bg: Color32,
    pub warn_banner_border: Color32,
    pub warn_banner_text: Color32,

    pub title_button_hover: Color32,
    pub title_close_hover: Color32,
    pub title_close_text: Color32,

    pub status_bg: Color32,
    pub tab_active_bg: Color32,
    pub tab_idle_bg: Color32,
    pub tab_inactive_bg: Color32,

    pub folder_yellow: Color32,
    pub csharp_purple: Color32,
    pub csharp_green: Color32,
    pub razor_blue: Color32,
    pub xaml_blue: Color32,
    pub json_gold: Color32,
    pub json_yellow: Color32,
    pub xml_gold: Color32,
    pub image_green: Color32,
    pub git_orange: Color32,

    pub editor_bg: Color32,
    pub editor_current_line: Color32,
    pub editor_gutter_text: Color32,
    pub editor_gutter_text_active: Color32,
    pub editor_caret: Color32,
    pub editor_selection: Color32,
    pub text_link: Color32,
    pub reference_match_bg: Color32,
    pub find_match_bg: Color32,
    pub find_current_bg: Color32,

    /// Relleno tenue de egui (`faint_bg_color`).
    pub faint_bg: Color32,
    /// Fondo de controles inactivos de egui.
    pub widget_inactive_bg: Color32,
    /// Guía de sangría del editor.
    pub guide: Color32,
    /// Cuadro del cursor cuando el editor no tiene el foco.
    pub caret_inactive: Color32,
    /// Marco del editor mientras el proyecto se ejecuta o se depura (spec 080).
    pub run_frame: Color32,
    /// Fondo de la barra de estado en ejecución o depuración (spec 080).
    pub run_status_bg: Color32,
    /// Borde de la barra de estado en ejecución o depuración (spec 080).
    pub run_status_border: Color32,
    /// Texto e iconos principales de la barra en ejecución o depuración (spec 080).
    pub run_status_text: Color32,
    /// Texto secundario de la barra en ejecución o depuración (spec 080).
    pub run_status_dim: Color32,
}

fn dark_palette() -> Palette {
    Palette {
        launch_bg: Color32::from_rgb(0x22, 0x22, 0x22),
        launch_bg_deep: Color32::from_rgb(0x1A, 0x15, 0x2F),
        launch_panel: Color32::from_rgb(0x2A, 0x23, 0x48),
        launch_panel_hover: Color32::from_rgb(0x37, 0x2E, 0x5E),
        launch_search: Color32::from_rgb(0x2D, 0x26, 0x52),
        launch_search_box: Color32::from_rgb(0x18, 0x18, 0x18),
        launch_border: Color32::from_rgb(0x41, 0x37, 0x6E),
        launch_text: Color32::from_rgb(0xF7, 0xF4, 0xFF),
        launch_dim: Color32::from_rgb(0xBD, 0xB6, 0xD8),
        launch_accent: Color32::from_rgb(0xC9, 0xB8, 0xFF),
        launch_button: Color32::from_rgb(0x4B, 0x3F, 0x82),
        launch_button_hover: Color32::from_rgb(0x5C, 0x4A, 0x9E),

        modal_bg: Color32::from_rgb(0x22, 0x22, 0x22),
        modal_field_bg: Color32::from_rgb(0x18, 0x18, 0x18),
        modal_hover_bg: Color32::from_rgb(0x2C, 0x2C, 0x2C),
        modal_selected_bg: Color32::from_rgb(0x30, 0x30, 0x30),
        modal_border: Color32::from_rgb(0x3B, 0x3B, 0x3B),
        modal_button_bg: Color32::from_rgb(0x33, 0x33, 0x33),
        modal_text: Color32::from_rgb(0xF2, 0xEE, 0xFF),
        modal_text_dim: Color32::from_rgb(0xA8, 0xA8, 0xA8),

        ide_bg: Color32::from_rgb(0x1C, 0x1C, 0x1C),
        panel_bg: Color32::from_rgb(0x22, 0x22, 0x22),
        chrome_bg: Color32::from_rgb(0x20, 0x20, 0x20),
        toolbar_bg: Color32::from_rgb(0x1D, 0x1D, 0x1D),
        menu_bg: Color32::from_rgb(0x1D, 0x1D, 0x1D),
        menu_item_hover: Color32::from_rgb(0x2A, 0x2D, 0x2E),
        menu_text: Color32::from_rgb(0xA8, 0xA8, 0xA8),
        border: Color32::from_rgb(0x3B, 0x3B, 0x3B),
        border_soft: Color32::from_rgb(0x2D, 0x2D, 0x2D),
        hover: Color32::from_rgb(0x33, 0x33, 0x33),
        selected: Color32::from_rgb(0x3E, 0x3E, 0x3E),
        selected_strong: Color32::from_rgb(0x48, 0x48, 0x48),

        text: Color32::from_rgb(0xE8, 0xE4, 0xF5),
        text_bright: Color32::from_rgb(0xFA, 0xF8, 0xFF),
        text_dim: Color32::from_rgb(0xB8, 0xB0, 0xD8),
        text_faint: Color32::from_rgb(0x8C, 0x84, 0xB0),

        accent: Color32::from_rgb(0x8B, 0x6B, 0xFF),
        accent_blue: Color32::from_rgb(0x5A, 0xA9, 0xFF),
        accent_green: Color32::from_rgb(0x5C, 0xC9, 0x6E),
        accent_yellow: Color32::from_rgb(0xE8, 0xC5, 0x6A),
        error: Color32::from_rgb(0xF1, 0x5B, 0x5B),
        warning: Color32::from_rgb(0xE5, 0xB7, 0x3B),
        info: Color32::from_rgb(0x4F, 0xC1, 0xFF),
        success: Color32::from_rgb(0x6C, 0xCB, 0x5F),

        warn_banner_bg: Color32::from_rgb(0x35, 0x35, 0x35),
        warn_banner_border: Color32::from_rgb(0x54, 0x54, 0x54),
        warn_banner_text: Color32::from_rgb(0xEA, 0xD9, 0xA8),

        title_button_hover: Color32::from_rgb(0x33, 0x33, 0x33),
        title_close_hover: Color32::from_rgb(0xC4, 0x2B, 0x1C),
        title_close_text: Color32::from_rgb(0xFF, 0xFF, 0xFF),

        status_bg: Color32::from_rgb(0x18, 0x18, 0x18),
        tab_active_bg: Color32::from_rgb(0x1D, 0x1D, 0x1D),
        tab_idle_bg: Color32::from_rgb(0x25, 0x25, 0x25),
        tab_inactive_bg: Color32::from_rgb(0x1B, 0x1B, 0x1B),

        folder_yellow: Color32::from_rgb(0xE8, 0xB3, 0x39),
        csharp_purple: Color32::from_rgb(0xA0, 0x7B, 0xE8),
        csharp_green: Color32::from_rgb(0x00, 0xBD, 0x16),
        razor_blue: Color32::from_rgb(0x61, 0xA4, 0xFF),
        xaml_blue: Color32::from_rgb(0x5A, 0xA9, 0xFF),
        json_gold: Color32::from_rgb(0xE0, 0xB3, 0x4E),
        json_yellow: Color32::from_rgb(0xF9, 0xA8, 0x25),
        xml_gold: Color32::from_rgb(0xE0, 0xB3, 0x4E),
        image_green: Color32::from_rgb(0x7C, 0xC7, 0x8A),
        git_orange: Color32::from_rgb(0xE8, 0x8A, 0x4E),

        editor_bg: Color32::from_rgb(0x1D, 0x1D, 0x1D),
        editor_current_line: Color32::from_rgb(0x27, 0x27, 0x27),
        editor_gutter_text: Color32::from_rgb(0x8A, 0x82, 0xAE),
        editor_gutter_text_active: Color32::from_rgb(0xD8, 0xD2, 0xF0),
        editor_caret: Color32::from_rgb(0xD8, 0xD2, 0xF0),
        editor_selection: Color32::from_rgba_premultiplied(0x52, 0x52, 0x52, 0xB0),
        text_link: Color32::from_rgb(0x4F, 0xA8, 0xFF),
        reference_match_bg: Color32::from_rgb(0x26, 0x4F, 0x8A),
        find_match_bg: Color32::from_rgba_premultiplied(0x5A, 0x4A, 0x18, 0x99),
        find_current_bg: Color32::from_rgb(0x8A, 0x6A, 0x1E),

        faint_bg: Color32::from_rgb(0x24, 0x24, 0x24),
        widget_inactive_bg: Color32::from_rgb(0x2A, 0x2A, 0x2A),
        guide: Color32::from_rgba_unmultiplied(0x88, 0x88, 0x88, 0x66),
        caret_inactive: Color32::from_rgb(0x6A, 0x6A, 0x6A),

        run_frame: Color32::from_rgb(0xD9, 0x77, 0x06),
        run_status_bg: Color32::from_rgb(0xD9, 0x77, 0x06),
        run_status_border: Color32::from_rgb(0xB4, 0x53, 0x09),
        run_status_text: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        run_status_dim: Color32::from_rgb(0xFF, 0xF3, 0xE0),
    }
}

fn light_palette() -> Palette {
    Palette {
        launch_bg: Color32::from_rgb(0xF5, 0xF5, 0xF7),
        launch_bg_deep: Color32::from_rgb(0xE8, 0xE4, 0xF5),
        launch_panel: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        launch_panel_hover: Color32::from_rgb(0xED, 0xEA, 0xF7),
        launch_search: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        launch_search_box: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        launch_border: Color32::from_rgb(0xC8, 0xC8, 0xCF),
        launch_text: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        launch_dim: Color32::from_rgb(0x5A, 0x5A, 0x63),
        launch_accent: Color32::from_rgb(0x44, 0x34, 0x79),
        launch_button: Color32::from_rgb(0x44, 0x34, 0x79),
        launch_button_hover: Color32::from_rgb(0x5A, 0x48, 0x96),

        modal_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        modal_field_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        modal_hover_bg: Color32::from_rgb(0xF0, 0xF0, 0xF4),
        modal_selected_bg: Color32::from_rgb(0xE4, 0xE0, 0xF5),
        modal_border: Color32::from_rgb(0xD0, 0xD0, 0xD5),
        modal_button_bg: Color32::from_rgb(0xEC, 0xEC, 0xEF),
        modal_text: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        modal_text_dim: Color32::from_rgb(0x5A, 0x5A, 0x63),

        ide_bg: Color32::from_rgb(0xF5, 0xF5, 0xF7),
        panel_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        chrome_bg: Color32::from_rgb(0xF0, 0xF0, 0xF3),
        toolbar_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        menu_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        menu_item_hover: Color32::from_rgb(0xED, 0xEA, 0xF7),
        menu_text: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        border: Color32::from_rgb(0xC8, 0xC8, 0xCF),
        border_soft: Color32::from_rgb(0xE0, 0xE0, 0xE5),
        hover: Color32::from_rgb(0xEA, 0xEA, 0xEF),
        selected: Color32::from_rgb(0xDD, 0xD9, 0xF0),
        selected_strong: Color32::from_rgb(0xD0, 0xC8, 0xF0),

        text: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        text_bright: Color32::from_rgb(0x00, 0x00, 0x00),
        text_dim: Color32::from_rgb(0x5A, 0x5A, 0x63),
        text_faint: Color32::from_rgb(0x7A, 0x7A, 0x85),

        accent: Color32::from_rgb(0x44, 0x34, 0x79),
        accent_blue: Color32::from_rgb(0x1F, 0x5F, 0xBF),
        accent_green: Color32::from_rgb(0x1E, 0x7B, 0x34),
        accent_yellow: Color32::from_rgb(0x8A, 0x65, 0x00),
        error: Color32::from_rgb(0xB3, 0x26, 0x1E),
        warning: Color32::from_rgb(0x8A, 0x5A, 0x00),
        info: Color32::from_rgb(0x0B, 0x5F, 0xA8),
        success: Color32::from_rgb(0x1E, 0x7B, 0x34),

        warn_banner_bg: Color32::from_rgb(0xFF, 0xF4, 0xD6),
        warn_banner_border: Color32::from_rgb(0xE0, 0xC0, 0x70),
        warn_banner_text: Color32::from_rgb(0x6B, 0x4E, 0x00),

        title_button_hover: Color32::from_rgb(0xE2, 0xE2, 0xE8),
        title_close_hover: Color32::from_rgb(0xC4, 0x2B, 0x1C),
        title_close_text: Color32::from_rgb(0xFF, 0xFF, 0xFF),

        status_bg: Color32::from_rgb(0xEC, 0xEC, 0xEF),
        tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        tab_idle_bg: Color32::from_rgb(0xEC, 0xEC, 0xEF),
        tab_inactive_bg: Color32::from_rgb(0xF0, 0xF0, 0xF3),

        folder_yellow: Color32::from_rgb(0xE8, 0xB3, 0x39),
        csharp_purple: Color32::from_rgb(0x7E, 0x57, 0xC2),
        csharp_green: Color32::from_rgb(0x00, 0xBD, 0x16),
        razor_blue: Color32::from_rgb(0x3E, 0x7F, 0xDB),
        xaml_blue: Color32::from_rgb(0x1F, 0x5F, 0xBF),
        json_gold: Color32::from_rgb(0xA8, 0x7A, 0x1E),
        json_yellow: Color32::from_rgb(0xC9, 0x7E, 0x0A),
        xml_gold: Color32::from_rgb(0xA8, 0x7A, 0x1E),
        image_green: Color32::from_rgb(0x3F, 0x8F, 0x52),
        git_orange: Color32::from_rgb(0xC2, 0x5E, 0x1E),

        editor_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        editor_current_line: Color32::from_rgb(0xF0, 0xF0, 0xF4),
        editor_gutter_text: Color32::from_rgb(0x7A, 0x7A, 0x85),
        editor_gutter_text_active: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        editor_caret: Color32::from_rgb(0x1B, 0x1B, 0x1F),
        editor_selection: Color32::from_rgba_unmultiplied(0xD9, 0xD2, 0xFF, 0xB0),
        text_link: Color32::from_rgb(0x1F, 0x5F, 0xBF),
        reference_match_bg: Color32::from_rgb(0xD9, 0xD2, 0xFF),
        find_match_bg: Color32::from_rgba_unmultiplied(0xFF, 0xE0, 0x8A, 0x99),
        find_current_bg: Color32::from_rgb(0xFF, 0xC8, 0x4A),

        faint_bg: Color32::from_rgb(0xF0, 0xF0, 0xF4),
        widget_inactive_bg: Color32::from_rgb(0xEC, 0xEC, 0xEF),
        guide: Color32::from_rgba_unmultiplied(0x88, 0x88, 0x88, 0x40),
        caret_inactive: Color32::from_rgb(0x9A, 0x9A, 0xA5),

        run_frame: Color32::from_rgb(0xE8, 0x91, 0x2D),
        run_status_bg: Color32::from_rgb(0xE8, 0x91, 0x2D),
        run_status_border: Color32::from_rgb(0xB4, 0x53, 0x09),
        run_status_text: Color32::from_rgb(0xFF, 0xFF, 0xFF),
        run_status_dim: Color32::from_rgb(0xFF, 0xF3, 0xE0),
    }
}

static LIGHT_ACTIVE: AtomicBool = AtomicBool::new(false);
static DARK_PALETTE: OnceLock<Palette> = OnceLock::new();
static LIGHT_PALETTE: OnceLock<Palette> = OnceLock::new();

/// Paleta activa (spec 079, FR-001). Empieza en el tema oscuro.
pub fn current() -> &'static Palette {
    if LIGHT_ACTIVE.load(Ordering::Relaxed) {
        LIGHT_PALETTE.get_or_init(light_palette)
    } else {
        DARK_PALETTE.get_or_init(dark_palette)
    }
}

/// Tema activo.
pub fn current_theme() -> Theme {
    if LIGHT_ACTIVE.load(Ordering::Relaxed) {
        Theme::Light
    } else {
        Theme::Dark
    }
}

/// Cambia la paleta activa. El llamador debe repintar (ver `apply_visuals`).
pub fn set_theme(theme: Theme) {
    LIGHT_ACTIVE.store(theme == Theme::Light, Ordering::Relaxed);
}

/// Aplica los estilos visuales de egui según la paleta activa.
pub fn apply_visuals(ctx: &egui::Context) {
    let p = current();
    let mut visuals = match current_theme() {
        Theme::Light => egui::Visuals::light(),
        Theme::Dark => egui::Visuals::dark(),
    };
    visuals.panel_fill = p.panel_bg;
    visuals.window_fill = p.chrome_bg;
    visuals.extreme_bg_color = p.editor_bg;
    visuals.faint_bg_color = p.faint_bg;
    visuals.override_text_color = Some(p.text);
    visuals.selection.bg_fill = p.editor_selection;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.text_bright);
    visuals.hyperlink_color = p.accent_blue;
    visuals.warn_fg_color = p.warning;
    visuals.error_fg_color = p.error;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border);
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

    visuals.widgets.noninteractive.bg_fill = p.panel_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.panel_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_soft);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.inactive.bg_fill = p.widget_inactive_bg;
    visuals.widgets.inactive.weak_bg_fill = p.widget_inactive_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text);
    visuals.widgets.hovered.bg_fill = p.hover;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_bright);
    visuals.widgets.active.bg_fill = p.selected;
    visuals.widgets.active.weak_bg_fill = p.selected;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_bright);
    visuals.widgets.open.bg_fill = p.selected;
    visuals.widgets.open.weak_bg_fill = p.selected;
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.text_bright);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(3);
    visuals.widgets.open.corner_radius = egui::CornerRadius::same(3);
    ctx.set_visuals(visuals);
}

pub const FONT_UI: &str = "segoe-ui";

pub const FONT_UI_SEMIBOLD: &str = "segoe-ui-semibold";

pub const FONT_MONO: &str = "consolas";

/// Familia de iconos Remix Icon (disponible en https://yesicon.app/ri),
/// incrustada en el binario.
pub const FONT_ICONS: &str = "remixicon";

/// Alias histórico de la familia de iconos.
pub const FONT_FA_SOLID: &str = FONT_ICONS;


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

/// Busca una fuente del sistema en Linux/Unix recorriendo las carpetas
/// habituales de fuentes y comparando el nombre del archivo sin distinguir
/// mayúsculas. Devuelve el primer archivo que coincide con `candidates`.
#[cfg(not(windows))]
fn system_font(candidates: &[&str]) -> Option<Vec<u8>> {
    fn walk(dir: &std::path::Path, depth: usize, names: &[String]) -> Option<Vec<u8>> {
        if depth == 0 {
            return None;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return None;
        };
        let mut paths: Vec<std::path::PathBuf> =
            entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                if let Some(data) = walk(&path, depth - 1, names) {
                    return Some(data);
                }
            } else if path.is_file() {
                let file_name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if names.iter().any(|candidate| *candidate == file_name) {
                    if let Ok(data) = std::fs::read(&path) {
                        return Some(data);
                    }
                }
            }
        }
        None
    }

    let mut dirs: Vec<std::path::PathBuf> = vec![
        std::path::PathBuf::from("/usr/share/fonts"),
        std::path::PathBuf::from("/usr/local/share/fonts"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        let home = std::path::PathBuf::from(home);
        dirs.push(home.join(".local/share/fonts"));
        dirs.push(home.join(".fonts"));
    }
    let names: Vec<String> = candidates.iter().map(|name| name.to_lowercase()).collect();
    for dir in dirs {
        if let Some(data) = walk(&dir, 5, &names) {
            return Some(data);
        }
    }
    None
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

    #[cfg(windows)]
    let (ui_font, semibold_font, mono_font) = (
        windows_font("segoeui.ttf"),
        windows_font("seguisb.ttf"),
        windows_font("consola.ttf"),
    );
    #[cfg(not(windows))]
    let (ui_font, semibold_font, mono_font): (
        Option<Vec<u8>>,
        Option<Vec<u8>>,
        Option<Vec<u8>>,
    ) = (
        system_font(&[
            "dejavusans.ttf",
            "notosans-regular.ttf",
            "notosans.ttf",
            "liberationsans-regular.ttf",
            "ubuntur.ttf",
            "ubuntu-r.ttf",
            "cantarell-regular.ttf",
        ]),
        system_font(&[
            "dejavusans-bold.ttf",
            "notosans-bold.ttf",
            "liberationsans-bold.ttf",
            "ubuntu-b.ttf",
            "ubuntu-bold.ttf",
            "cantarell-bold.ttf",
        ]),
        system_font(&[
            "dejavusansmono.ttf",
            "liberationmono-regular.ttf",
            "notosansmono-regular.ttf",
            "notomono-regular.ttf",
            "ubuntumono-regular.ttf",
            "ubuntu-mono.ttf",
        ]),
    );
    if let Some(data) = ui_font {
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
        semibold_font,
        FONT_UI_SEMIBOLD,
    );
    if let Some(data) = mono_font {
        register(&mut fonts, FONT_MONO, data, &[FontFamily::Monospace]);
    }
    // Iconos de Remix Icon (https://yesicon.app/ri), fuente incrustada.
    register(
        &mut fonts,
        FONT_ICONS,
        include_bytes!("../assets/fonts/remixicon.ttf").to_vec(),
        &[FontFamily::Name(FONT_ICONS.into())],
    );

    ctx.set_fonts(fonts);

    apply_visuals(ctx);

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
    fn theme_from_str_maps_light_and_defaults_to_dark() {
        assert_eq!(theme_from_str("light"), Theme::Light);
        assert_eq!(theme_from_str(" Light "), Theme::Light);
        assert_eq!(theme_from_str("dark"), Theme::Dark);
        assert_eq!(theme_from_str(""), Theme::Dark);
        assert_eq!(theme_from_str("otro"), Theme::Dark);
    }

    #[test]
    fn palettes_use_spec_079_colors() {
        set_theme(Theme::Dark);
        assert_eq!(current().ide_bg, Color32::from_rgb(0x1C, 0x1C, 0x1C));
        assert_eq!(current().panel_bg, Color32::from_rgb(0x22, 0x22, 0x22));
        set_theme(Theme::Light);
        assert_eq!(current().ide_bg, Color32::from_rgb(0xF5, 0xF5, 0xF7));
        assert_eq!(current().panel_bg, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(current().status_bg, Color32::from_rgb(0xEC, 0xEC, 0xEF));
        assert_eq!(current().text, Color32::from_rgb(0x1B, 0x1B, 0x1F));
        assert_eq!(current().text_dim, Color32::from_rgb(0x5A, 0x5A, 0x63));
        assert_eq!(current().accent, Color32::from_rgb(0x44, 0x34, 0x79));
        assert_eq!(current().border, Color32::from_rgb(0xC8, 0xC8, 0xCF));
        set_theme(Theme::Dark);
    }

    #[test]
    fn palettes_use_spec_080_run_colors() {
        set_theme(Theme::Dark);
        assert_eq!(current().run_frame, Color32::from_rgb(0xD9, 0x77, 0x06));
        assert_eq!(current().run_status_bg, Color32::from_rgb(0xD9, 0x77, 0x06));
        assert_eq!(current().run_status_border, Color32::from_rgb(0xB4, 0x53, 0x09));
        assert_eq!(current().run_status_text, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(current().run_status_dim, Color32::from_rgb(0xFF, 0xF3, 0xE0));
        set_theme(Theme::Light);
        assert_eq!(current().run_frame, Color32::from_rgb(0xE8, 0x91, 0x2D));
        assert_eq!(current().run_status_bg, Color32::from_rgb(0xE8, 0x91, 0x2D));
        assert_eq!(current().run_status_border, Color32::from_rgb(0xB4, 0x53, 0x09));
        assert_eq!(current().run_status_text, Color32::from_rgb(0xFF, 0xFF, 0xFF));
        assert_eq!(current().run_status_dim, Color32::from_rgb(0xFF, 0xF3, 0xE0));
        set_theme(Theme::Dark);
    }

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
