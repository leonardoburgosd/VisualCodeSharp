//! Vector and Segoe Fluent Icons based icon set.
//!
//! Using the Windows icon font keeps the executable small while matching the
//! Visual Studio chrome. A handful of Visual Studio specific glyphs (solution,
//! project, C#/Razor files, Git, Windows logo) are drawn as vectors.


#![allow(dead_code)]

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Response, Sense, Stroke, Vec2};


use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

pub enum Icon {
    VSLogo,
    Search,
    Folder,
    FolderOpen,
    FolderSearch,
    NewFolder,
    Solution,
    Project,
    CsFile,
    RazorFile,
    XamlFile,
    JsonFile,
    XmlFile,
    TextFile,
    LogFile,
    ImageFile,
    ConfigFile,
    CsprojFile,
    Package,
    Dependencies,
    Framework,
    Reference,
    Analyzer,
    Connected,
    Properties,
    Code,
    FileExplorer,
    Save,
    SaveAll,
    Undo,
    Redo,
    Play,
    PlayOutline,
    Stop,
    Build,
    Rebuild,
    Clean,
    Debug,
    Bug,
    Beaker,
    Settings,
    Add,
    Remove,
    Close,
    Cancel,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    Back,
    Forward,
    More,
    Pin,
    Refresh,
    Sync,
    Chat,
    Bell,
    Git,
    Terminal,
    Home,
    User,
    Cloud,
    Globe,
    Device,
    Phone,
    Tablet,
    Monitor,
    Windows,
    Android,
    Apple,
    Linux,
    Warning,
    Error,
    Info,
    Success,
    Help,
    Lightbulb,
    Copilot,
    History,
    Clock,
    Calendar,
    Filter,
    Sort,
    Link,
    Copy,
    Cut,
    Paste,
    SelectAll,
    Delete,
    Edit,
    Download,
    Upload,
    Share,
    Mail,
    People,
    Lock,
    Unlock,
    Shield,
    Extensions,
    Test,
    OpenFile,
    Document,
    Page,
    ZoomIn,
    ZoomOut,
    FullScreen,
    Dot,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Minimize,
    Maximize,
    Restore,
    WindowClose,
}

impl Icon {
    pub fn glyph(self) -> Option<&'static str> {
        Some(match self {
            Icon::Search | Icon::FolderSearch => "\u{e721}",
            Icon::Folder => "\u{e8b7}",
            Icon::FolderOpen => "\u{e838}",
            Icon::NewFolder => "\u{e8f4}",
            Icon::Package => "\u{e7b8}",
            Icon::Dependencies => "\u{e8f1}",
            Icon::Framework => "\u{e943}",
            Icon::Reference | Icon::Connected | Icon::Link => "\u{e71b}",
            Icon::Analyzer => "\u{ec7a}",
            Icon::Properties => "\u{e713}",
            Icon::Code => "\u{e943}",
            Icon::FileExplorer => "\u{ec50}",
            Icon::Save => "\u{e74e}",
            Icon::SaveAll => "\u{ea35}",
            Icon::Undo => "\u{e7a7}",
            Icon::Redo => "\u{e7a6}",
            Icon::Play => "\u{e768}",
            Icon::PlayOutline => "\u{f5b0}",
            Icon::Stop => "\u{e71a}",
            Icon::Build => "\u{e90f}",
            Icon::Rebuild => "\u{e72c}",
            Icon::Clean => "\u{e74d}",
            Icon::Debug => "\u{ebe8}",
            Icon::Bug => "\u{ebe8}",
            Icon::Beaker => "\u{f196}",
            Icon::Test => "\u{f196}",
            Icon::Settings => "\u{e713}",
            Icon::Add => "\u{e710}",
            Icon::Remove => "\u{e738}",
            Icon::Close | Icon::Cancel => "\u{e711}",
            Icon::ChevronDown => "\u{e70d}",
            Icon::ChevronUp => "\u{e70e}",
            Icon::ChevronLeft => "\u{e76b}",
            Icon::ChevronRight => "\u{e76c}",
            Icon::Back => "\u{e72b}",
            Icon::Forward => "\u{e72a}",
            Icon::More => "\u{e712}",
            Icon::Pin => "\u{e718}",
            Icon::Refresh => "\u{e72c}",
            Icon::Sync => "\u{e895}",
            Icon::Chat => "\u{e90a}",
            Icon::Bell => "\u{ea8f}",
            Icon::Terminal => "\u{e756}",
            Icon::Home => "\u{e80f}",
            Icon::User => "\u{e77b}",
            Icon::Cloud => "\u{e753}",
            Icon::Globe => "\u{e774}",
            Icon::Device => "\u{e772}",
            Icon::Phone => "\u{e717}",
            Icon::Tablet => "\u{e70a}",
            Icon::Monitor => "\u{e7f4}",
            Icon::Android => "\u{e8ea}",
            Icon::Warning => "\u{e7ba}",
            Icon::Error => "\u{e783}",
            Icon::Info => "\u{e946}",
            Icon::Success => "\u{e73e}",
            Icon::Help => "\u{e897}",
            Icon::Lightbulb | Icon::Copilot => "\u{ea80}",
            Icon::History => "\u{e81c}",
            Icon::Clock => "\u{e917}",
            Icon::Calendar => "\u{e787}",
            Icon::Filter => "\u{e71c}",
            Icon::Sort => "\u{e8cb}",
            Icon::Copy => "\u{e8c8}",
            Icon::Cut => "\u{e8c6}",
            Icon::Paste => "\u{e77f}",
            Icon::SelectAll => "\u{e8b3}",
            Icon::Delete => "\u{e74d}",
            Icon::Edit => "\u{e70f}",
            Icon::Download => "\u{e896}",
            Icon::Upload => "\u{e898}",
            Icon::Share => "\u{e72d}",
            Icon::Mail => "\u{e715}",
            Icon::People => "\u{e716}",
            Icon::Lock => "\u{e72e}",
            Icon::Unlock => "\u{e785}",
            Icon::Shield => "\u{ea18}",
            Icon::Extensions => "\u{ea86}",
            Icon::OpenFile => "\u{e8e5}",
            Icon::Document => "\u{e8a5}",
            Icon::Page => "\u{e7c3}",
            Icon::ZoomIn => "\u{e8a3}",
            Icon::ZoomOut => "\u{e71f}",
            Icon::FullScreen => "\u{e740}",
            Icon::Dot => "\u{ea37}",
            Icon::ArrowUp => "\u{e74a}",
            Icon::ArrowDown => "\u{e74b}",
            Icon::ArrowLeft => "\u{e76b}",
            Icon::ArrowRight => "\u{e76c}",
            Icon::Minimize => "\u{e921}",
            Icon::Maximize => "\u{e922}",
            Icon::Restore => "\u{e923}",
            Icon::WindowClose => "\u{e8bb}",
            _ => return None,
        })
    }

    pub fn tint(self) -> Color32 {
        match self {
            Icon::Folder | Icon::FolderOpen | Icon::NewFolder | Icon::FolderSearch => {
                theme::FOLDER_YELLOW
            }
            Icon::Solution => theme::ACCENT,
            Icon::Project | Icon::CsFile | Icon::CsprojFile => theme::CSHARP_PURPLE,
            Icon::RazorFile => theme::RAZOR_BLUE,
            Icon::XamlFile => theme::XAML_BLUE,
            Icon::JsonFile | Icon::XmlFile => theme::JSON_GOLD,
            Icon::ImageFile => theme::IMAGE_GREEN,
            Icon::Git => theme::GIT_ORANGE,
            Icon::Warning => theme::WARNING,
            Icon::Error => theme::ERROR,
            Icon::Info => theme::INFO,
            Icon::Success => theme::SUCCESS,
            Icon::Play | Icon::PlayOutline => theme::ACCENT_GREEN,
            Icon::Stop => theme::ERROR,
            Icon::Build | Icon::Rebuild | Icon::Clean => theme::ACCENT_BLUE,
            Icon::Debug | Icon::Bug => theme::ERROR,
            Icon::Beaker | Icon::Test => theme::ACCENT_YELLOW,
            Icon::Android => theme::SUCCESS,
            Icon::Windows => theme::ACCENT_BLUE,
            Icon::Bell => theme::TEXT_DIM,
            _ => theme::TEXT_DIM,
        }
    }
}


/// Single-color Font Awesome Free (solid) icons used in the launch actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaIcon {
    Plus,
    DiagramProject,
    FolderOpen,
    LayerGroup,
    CodeBranch,
    /// `code` (</>) de Font Awesome Free Solid: icono minimalista para archivos C#.
    Code,
    /// `file-code` de Font Awesome Free Solid: documento con código.
    FileCode,
}

impl FaIcon {
    pub fn glyph(self) -> &'static str {
        match self {
            FaIcon::Plus => "\u{f067}",
            FaIcon::DiagramProject => "\u{f542}",
            FaIcon::FolderOpen => "\u{f07c}",
            FaIcon::LayerGroup => "\u{f5fd}",
            FaIcon::CodeBranch => "\u{f126}",
            FaIcon::Code => "\u{f121}",
            FaIcon::FileCode => "\u{f1c9}",
        }
    }
}

pub fn paint_fa(painter: &egui::Painter, rect: Rect, icon: FaIcon, color: Color32) {
    let size = (rect.height() * 1.05).min(rect.width() * 1.05);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon.glyph(),
        FontId::new(size, egui::FontFamily::Name(theme::FONT_FA_SOLID.into())),
        color,
    );
}

pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    match icon {
        Icon::VSLogo => theme::draw_vs_logo(painter, rect),
        Icon::Solution => draw_solution(painter, rect, color),
        // Iconos minimalistas de Font Awesome Free Solid para C# y proyectos.
        Icon::CsFile => paint_fa(painter, rect, FaIcon::FileCode, theme::CSHARP_PURPLE),
        Icon::Project | Icon::CsprojFile => {
            paint_fa(painter, rect, FaIcon::DiagramProject, color)
        }
        Icon::RazorFile => draw_file(painter, rect, theme::RAZOR_BLUE, "@"),
        Icon::XamlFile => draw_file(painter, rect, theme::XAML_BLUE, "X"),
        Icon::JsonFile => draw_file(painter, rect, theme::JSON_GOLD, "{}"),
        Icon::XmlFile => draw_file(painter, rect, theme::XML_GOLD, "<>"),
        Icon::TextFile => draw_text_file(painter, rect, theme::TEXT_DIM),
        Icon::LogFile => draw_text_file(painter, rect, theme::TEXT_FAINT),
        Icon::ImageFile => draw_image_file(painter, rect),
        Icon::ConfigFile => draw_gear_file(painter, rect),
        Icon::Git => draw_git(painter, rect, color),
        Icon::Windows => draw_windows(painter, rect, color),
        Icon::Apple => draw_apple(painter, rect, color),
        Icon::Linux => draw_linux(painter, rect, color),
        Icon::Dot => {
            painter.circle_filled(rect.center(), (rect.width() * 0.18).max(1.5), color);
        }
        _ => {
            if let Some(glyph) = icon.glyph() {
                let size = (rect.height() * 1.05).min(rect.width() * 1.05);
                painter.text(
                    rect.center() + Vec2::new(0.0, 0.5),
                    Align2::CENTER_CENTER,
                    glyph,
                    FontId::new(size, egui::FontFamily::Name(theme::FONT_ICONS.into())),
                    color,
                );
            }
        }
    }
}


pub fn button(
    ui: &mut egui::Ui,
    icon: Icon,
    tooltip: &str,
    enabled: bool,
) -> Response {
    button_sized(ui, icon, Vec2::splat(26.0), tooltip, enabled)
}


pub fn button_sized(
    ui: &mut egui::Ui,
    icon: Icon,
    size: Vec2,
    tooltip: &str,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let hovered = enabled && response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 3.0, theme::HOVER);
    }
    let color = if enabled {
        icon.tint()
    } else {
        theme::TEXT_FAINT.gamma_multiply(0.7)
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(size.y.min(16.0)));
    paint(ui.painter(), icon_rect, icon, color);
    if enabled {
        response.clone().on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
    .on_hover_text(tooltip)
}


pub fn small_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, enabled: bool) -> Response {
    button_sized(ui, icon, Vec2::splat(20.0), tooltip, enabled)
}


pub fn row_icon(ui: &mut egui::Ui, icon: Icon, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), rect, icon, icon.tint());
}

// ------------------------------------------------------------------ vectors

fn draw_file(painter: &egui::Painter, rect: Rect, accent: Color32, label: &str) {
    let r = fit(rect, 16.0, 18.0);
    let page = Rect::from_min_size(
        Pos2::new(r.center().x - 5.5, r.min.y + 1.0),
        Vec2::new(11.0, 15.0),
    );
    let page_fill = Color32::from_rgb(0xE6, 0xE6, 0xEE);
    painter.rect_filled(page, 1.0, page_fill);
    let fold = 4.0;
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(page.max.x - fold, page.min.y),
            Pos2::new(page.max.x, page.min.y + fold),
            Pos2::new(page.max.x - fold, page.min.y + fold),
        ],
        Color32::from_rgb(0xBD, 0xBD, 0xCA),
        Stroke::NONE,
    ));
    let badge = Rect::from_min_size(
        Pos2::new(page.min.x + 1.5, page.min.y + 5.0),
        Vec2::new(8.0, 7.5),
    );
    painter.rect_filled(badge, 1.0, accent);
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(if label.len() > 2 { 4.5 } else { 6.0 }),
        Color32::WHITE,
    );
    // Two text lines below the badge.
    for (i, w) in [6.5, 4.5].iter().enumerate() {
        let y = page.min.y + 14.0 + i as f32 * 2.0;
        painter.line_segment(
            [
                Pos2::new(page.min.x + 2.0, y),
                Pos2::new(page.min.x + 2.0 + w, y),
            ],
            Stroke::new(0.8_f32, Color32::from_rgb(0xA0, 0xA0, 0xB0)),
        );
    }
}

fn draw_text_file(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 16.0, 18.0);
    let page = Rect::from_min_size(
        Pos2::new(r.center().x - 5.5, r.min.y + 1.0),
        Vec2::new(11.0, 15.0),
    );
    painter.rect_filled(page, 1.0, Color32::from_rgb(0xDD, 0xDD, 0xE5));
    let fold = 4.0;
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(page.max.x - fold, page.min.y),
            Pos2::new(page.max.x, page.min.y + fold),
            Pos2::new(page.max.x - fold, page.min.y + fold),
        ],
        Color32::from_rgb(0xBB, 0xBB, 0xC6),
        Stroke::NONE,
    ));
    for i in 0..4 {
        let y = page.min.y + 4.5 + i as f32 * 2.4;
        let w = if i == 3 { 4.5 } else { 7.0 };
        painter.line_segment(
            [
                Pos2::new(page.min.x + 2.0, y),
                Pos2::new(page.min.x + 2.0 + w, y),
            ],
            Stroke::new(0.8_f32, color),
        );
    }
}

fn draw_image_file(painter: &egui::Painter, rect: Rect) {
    let r = fit(rect, 16.0, 18.0);
    let page = Rect::from_min_size(
        Pos2::new(r.center().x - 5.5, r.min.y + 1.0),
        Vec2::new(11.0, 15.0),
    );
    painter.rect_filled(page, 1.0, Color32::from_rgb(0xE6, 0xE6, 0xEE));
    let inner = page.shrink(1.8);
    painter.rect_filled(inner, 1.0, Color32::from_rgb(0xC7, 0xE8, 0xCF));
    painter.circle_filled(
        Pos2::new(inner.min.x + 2.8, inner.min.y + 2.6),
        1.1,
        Color32::from_rgb(0xF2, 0xC9, 0x5B),
    );
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(inner.min.x + 0.5, inner.max.y - 1.0),
            Pos2::new(inner.min.x + 4.0, inner.center().y),
            Pos2::new(inner.max.x - 1.0, inner.max.y - 1.0),
        ],
        Color32::from_rgb(0x5A, 0xA9, 0x6E),
        Stroke::NONE,
    ));
}

fn draw_gear_file(painter: &egui::Painter, rect: Rect) {
    let r = fit(rect, 16.0, 18.0);
    let page = Rect::from_min_size(
        Pos2::new(r.center().x - 5.5, r.min.y + 1.0),
        Vec2::new(11.0, 15.0),
    );
    painter.rect_filled(page, 1.0, Color32::from_rgb(0xE6, 0xE6, 0xEE));
    painter.circle_filled(
        Pos2::new(page.center().x, page.center().y + 1.0),
        2.6,
        theme::TEXT_FAINT,
    );
    painter.circle_filled(
        Pos2::new(page.center().x, page.center().y + 1.0),
        1.0,
        Color32::from_rgb(0xE6, 0xE6, 0xEE),
    );
}

fn draw_solution(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 18.0, 18.0);
    let fill = Color32::from_rgb(0x4B, 0x37, 0x75);
    painter.rect_filled(r.shrink(1.0), 2.5, fill);
    let c = r.center();
    let node = |x: f32, y: f32, radius: f32, col: Color32| {
        painter.circle_filled(Pos2::new(c.x + x, c.y + y), radius, col);
    };
    let line = Color32::from_rgb(0xC9, 0xB6, 0xFF);
    painter.line_segment(
        [Pos2::new(c.x - 3.5, c.y - 3.0), Pos2::new(c.x + 2.5, c.y)],
        Stroke::new(1.1_f32, line),
    );
    painter.line_segment(
        [Pos2::new(c.x - 3.5, c.y - 3.0), Pos2::new(c.x - 1.0, c.y + 3.8)],
        Stroke::new(1.1_f32, line),
    );
    node(-3.5, -3.0, 1.8, color);
    node(2.5, 0.0, 1.8, theme::INFO);
    node(-1.0, 3.8, 1.8, theme::SUCCESS);
}

fn draw_project(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 18.0, 18.0);
    // A small stack of pages with a C# badge, close to the VS project icon.
    let back = Rect::from_min_size(
        Pos2::new(r.min.x + 3.0, r.min.y + 1.0),
        Vec2::new(12.0, 14.5),
    );
    painter.rect_filled(back, 1.5, Color32::from_rgb(0xC4, 0xB4, 0xEC));
    let front = Rect::from_min_size(
        Pos2::new(r.min.x + 1.5, r.min.y + 3.0),
        Vec2::new(12.0, 14.0),
    );
    painter.rect_filled(front, 1.5, Color32::from_rgb(0xEF, 0xEB, 0xFA));
    let badge = Rect::from_min_size(
        Pos2::new(front.min.x + 2.0, front.min.y + 3.0),
        Vec2::new(8.0, 7.5),
    );
    painter.rect_filled(badge, 1.2, color);
    painter.text(
        badge.center(),
        Align2::CENTER_CENTER,
        "C#",
        FontId::proportional(5.8),
        Color32::WHITE,
    );
    for (i, w) in [7.0, 5.0].iter().enumerate() {
        let y = front.min.y + 12.0 + i as f32 * 2.0;
        painter.line_segment(
            [
                Pos2::new(front.min.x + 2.0, y),
                Pos2::new(front.min.x + 2.0 + w, y),
            ],
            Stroke::new(0.8_f32, Color32::from_rgb(0xA0, 0x94, 0xC0)),
        );
    }
}

fn draw_git(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 16.0, 16.0);
    let c = r.center();
    let a = Pos2::new(c.x - 3.5, c.y - 4.0);
    let b = Pos2::new(c.x - 3.5, c.y + 4.0);
    let d = Pos2::new(c.x + 3.5, c.y + 0.5);
    painter.line_segment([a, b], Stroke::new(1.6_f32, color));
    painter.line_segment([a, Pos2::new(d.x, a.y + 1.0)], Stroke::new(1.6_f32, color));
    painter.line_segment(
        [Pos2::new(d.x, a.y + 1.0), d],
        Stroke::new(1.6_f32, color),
    );
    for p in [a, b, d] {
        painter.circle_filled(p, 2.0, color);
        painter.circle_filled(p, 0.8, theme::IDE_BG);
    }
}

fn draw_windows(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 14.0, 14.0);
    let gap = 1.0;
    let w = (r.width() - gap) / 2.0;
    let h = (r.height() - gap) / 2.0;
    for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let x = r.min.x + i as f32 * (w + gap);
        let y = r.min.y + j as f32 * (h + gap);
        painter.rect_filled(Rect::from_min_size(Pos2::new(x, y), Vec2::new(w, h)), 0.5, color);
    }
}

fn draw_apple(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 14.0, 16.0);
    let c = r.center();
    painter.circle_filled(Pos2::new(c.x - 1.8, c.y + 1.0), 4.2, color);
    painter.circle_filled(Pos2::new(c.x + 1.8, c.y + 1.0), 4.2, color);
    painter.line_segment(
        [
            Pos2::new(c.x, c.y - 3.5),
            Pos2::new(c.x + 1.6, c.y - 6.0),
        ],
        Stroke::new(1.2_f32, color),
    );
}

fn draw_linux(painter: &egui::Painter, rect: Rect, color: Color32) {
    let r = fit(rect, 15.0, 17.0);
    let c = r.center();
    painter.circle_filled(Pos2::new(c.x, c.y - 1.5), 4.0, color);
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(c.x - 3.0, c.y + 1.0),
            Vec2::new(6.0, 5.0),
        ),
        2.0,
        color,
    );
    painter.circle_filled(Pos2::new(c.x - 1.4, c.y - 2.5), 0.8, theme::IDE_BG);
    painter.circle_filled(Pos2::new(c.x + 1.4, c.y - 2.5), 0.8, theme::IDE_BG);
}

fn fit(rect: Rect, w: f32, h: f32) -> Rect {
    Rect::from_center_size(rect.center(), Vec2::new(w.min(rect.width()), h.min(rect.height())))
}
