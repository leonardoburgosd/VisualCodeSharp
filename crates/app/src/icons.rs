//! Vector icons and Remix Icon glyphs (https://yesicon.app/ri).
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
    /// Glifos de Remix Icon (https://yesicon.app/ri), estilo de línea.
    pub fn glyph(self) -> Option<&'static str> {
        Some(match self {
            Icon::Search | Icon::FolderSearch => "\u{f0d1}",
            Icon::Folder => "\u{ed6a}",
            Icon::FolderOpen => "\u{ed70}",
            Icon::NewFolder => "\u{ed5a}",
            Icon::Package => "\u{f2f5}",
            Icon::Dependencies => "\u{f181}",
            Icon::Framework => "\u{ebf0}",
            Icon::Reference | Icon::Connected | Icon::Link => "\u{eeb2}",
            Icon::Analyzer => "\u{f035}",
            Icon::Properties => "\u{f0e6}",
            Icon::Code => "\u{ebad}",
            Icon::FileExplorer => "\u{ed70}",
            Icon::Save => "\u{f0b3}",
            Icon::SaveAll => "\u{f0b1}",
            Icon::Undo => "\u{ea58}",
            Icon::Redo => "\u{ea5a}",
            Icon::Play => "\u{f00a}",
            Icon::PlayOutline => "\u{f00b}",
            Icon::Stop => "\u{f1a0}",
            Icon::Build => "\u{edef}",
            Icon::Rebuild => "\u{f064}",
            Icon::Clean => "\u{ec9f}",
            Icon::Debug | Icon::Bug => "\u{eb07}",
            Icon::Beaker | Icon::Test => "\u{ed3f}",
            Icon::Settings => "\u{f0e6}",
            Icon::Add => "\u{ea13}",
            Icon::Remove => "\u{f1af}",
            Icon::Close | Icon::Cancel => "\u{eb99}",
            Icon::ChevronDown => "\u{ea4e}",
            Icon::ChevronUp => "\u{ea78}",
            Icon::ChevronLeft => "\u{ea64}",
            Icon::ChevronRight => "\u{ea6e}",
            Icon::Back => "\u{ea60}",
            Icon::Forward => "\u{ea6c}",
            Icon::More => "\u{ef79}",
            Icon::Pin => "\u{f039}",
            Icon::Refresh => "\u{f064}",
            Icon::Sync => "\u{f33f}",
            Icon::Chat => "\u{eb51}",
            Icon::Bell => "\u{ef94}",
            Icon::Terminal => "\u{f1f6}",
            Icon::Home => "\u{ee2b}",
            Icon::User => "\u{f264}",
            Icon::Cloud => "\u{eb9d}",
            Icon::Globe => "\u{edcf}",
            Icon::Device => "\u{f1e0}",
            Icon::Phone => "\u{f15a}",
            Icon::Tablet => "\u{f1e0}",
            Icon::Monitor => "\u{ebca}",
            Icon::Android => "\u{ea35}",
            Icon::Warning => "\u{eca1}",
            Icon::Error => "\u{eb97}",
            Icon::Info => "\u{ee59}",
            Icon::Success => "\u{eb81}",
            Icon::Help => "\u{f045}",
            Icon::Lightbulb => "\u{eea9}",
            Icon::Copilot => "\u{f3d9}",
            Icon::History => "\u{ee17}",
            Icon::Clock => "\u{f20f}",
            Icon::Calendar => "\u{eb27}",
            Icon::Filter => "\u{ed25}",
            Icon::Sort => "\u{f15f}",
            Icon::Copy => "\u{ecd5}",
            Icon::Cut => "\u{f0c3}",
            Icon::Paste => "\u{eb91}",
            Icon::SelectAll => "\u{eb89}",
            Icon::Delete => "\u{ec2a}",
            Icon::Edit => "\u{ec86}",
            Icon::Download => "\u{ec5a}",
            Icon::Upload => "\u{f250}",
            Icon::Share => "\u{f0fe}",
            Icon::Mail => "\u{eef6}",
            Icon::People => "\u{ede3}",
            Icon::Lock => "\u{eece}",
            Icon::Unlock => "\u{eed2}",
            Icon::Shield => "\u{f100}",
            Icon::Extensions => "\u{f452}",
            Icon::OpenFile => "\u{ed70}",
            Icon::Document => "\u{eceb}",
            Icon::Page => "\u{ed0f}",
            Icon::ZoomIn => "\u{f2db}",
            Icon::ZoomOut => "\u{f2dd}",
            Icon::FullScreen => "\u{ed9c}",
            Icon::Dot => "\u{ef79}",
            Icon::ArrowUp => "\u{ea76}",
            Icon::ArrowDown => "\u{ea4c}",
            Icon::ArrowLeft => "\u{ea60}",
            Icon::ArrowRight => "\u{ea6c}",
            Icon::Minimize => "\u{f1af}",
            Icon::Maximize => "\u{eb7f}",
            Icon::Restore => "\u{ecd5}",
            Icon::WindowClose => "\u{eb99}",
            _ => return None,
        })
    }

    pub fn tint(self) -> Color32 {
        match self {
            Icon::Folder | Icon::FolderOpen | Icon::NewFolder | Icon::FolderSearch => {
                theme::current().folder_yellow
            }
            Icon::Solution => theme::current().accent,
            Icon::CsFile => theme::current().csharp_green,
            Icon::Project | Icon::CsprojFile => theme::current().csharp_purple,
            Icon::RazorFile => theme::current().razor_blue,
            Icon::XamlFile => theme::current().xaml_blue,
            Icon::JsonFile => theme::current().json_yellow,
            Icon::XmlFile => theme::current().json_gold,
            Icon::ImageFile => theme::current().image_green,
            Icon::Git => theme::current().git_orange,
            Icon::Warning => theme::current().warning,
            Icon::Error => theme::current().error,
            Icon::Info => theme::current().info,
            Icon::Success => theme::current().success,
            Icon::Play | Icon::PlayOutline => theme::current().accent_green,
            Icon::Stop => theme::current().error,
            Icon::Build | Icon::Rebuild | Icon::Clean => theme::current().accent_blue,
            Icon::Debug | Icon::Bug => theme::current().error,
            Icon::Beaker | Icon::Test => theme::current().accent_yellow,
            Icon::Android => theme::current().success,
            Icon::Windows => theme::current().accent_blue,
            Icon::Bell => theme::current().text_dim,
            _ => theme::current().text_dim,
        }
    }
}


/// Iconos monocromos de Remix Icon (https://yesicon.app/ri) usados en las acciones de inicio y en la interfaz.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaIcon {
    Plus,
    DiagramProject,
    FolderOpen,
    LayerGroup,
    CodeBranch,
    /// `code-s-slash-line` de Remix Icon: icono minimalista de código.
    Code,
    /// `file-code-line` de Remix Icon: documento con código para archivos C#.
    FileCode,
    Search,
    Folder,
    Save,
    Undo,
    Redo,
    Play,
    Stop,
    Hammer,
    Broom,
    Bug,
    Flask,
    Gear,
    Minus,
    Xmark,
    ChevronDown,
    ChevronUp,
    ChevronLeft,
    ChevronRight,
    Ellipsis,
    Pin,
    Rotate,
    Bell,
    Terminal,
    House,
    User,
    Cloud,
    Globe,
    Mobile,
    Desktop,
    TriangleExclamation,
    CircleX,
    CircleInfo,
    CircleCheck,
    CircleQuestion,
    Lightbulb,
    Clock,
    Calendar,
    Filter,
    Sort,
    Link,
    Copy,
    Scissors,
    Paste,
    Trash,
    Pen,
    Download,
    Upload,
    ShareNodes,
    Envelope,
    Users,
    Lock,
    Unlock,
    Shield,
    PuzzlePiece,
    File,
    FileLines,
    Cube,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    Expand,
}

impl FaIcon {
    /// Glifos de Remix Icon (https://yesicon.app/ri).
    pub fn glyph(self) -> &'static str {
        match self {
            FaIcon::Plus => "\u{ea13}",
            FaIcon::DiagramProject => "\u{ef90}",
            FaIcon::FolderOpen => "\u{ed70}",
            FaIcon::LayerGroup => "\u{f181}",
            FaIcon::CodeBranch => "\u{edbd}",
            FaIcon::Code => "\u{ebad}",
            FaIcon::FileCode => "\u{ecd1}",
            FaIcon::Search => "\u{f0d1}",
            FaIcon::Folder => "\u{ed6a}",
            FaIcon::Save => "\u{f0b3}",
            FaIcon::Undo => "\u{ea58}",
            FaIcon::Redo => "\u{ea5a}",
            FaIcon::Play => "\u{f00a}",
            FaIcon::Stop => "\u{f1a0}",
            FaIcon::Hammer => "\u{edef}",
            FaIcon::Broom => "\u{ec9f}",
            FaIcon::Bug => "\u{eb07}",
            FaIcon::Flask => "\u{ed3f}",
            FaIcon::Gear => "\u{f0e6}",
            FaIcon::Minus => "\u{f1af}",
            FaIcon::Xmark => "\u{eb99}",
            FaIcon::ChevronDown => "\u{ea4e}",
            FaIcon::ChevronUp => "\u{ea78}",
            FaIcon::ChevronLeft => "\u{ea64}",
            FaIcon::ChevronRight => "\u{ea6e}",
            FaIcon::Ellipsis => "\u{ef79}",
            FaIcon::Pin => "\u{f039}",
            FaIcon::Rotate => "\u{f33f}",
            FaIcon::Bell => "\u{ef94}",
            FaIcon::Terminal => "\u{f1f6}",
            FaIcon::House => "\u{ee2b}",
            FaIcon::User => "\u{f264}",
            FaIcon::Cloud => "\u{eb9d}",
            FaIcon::Globe => "\u{edcf}",
            FaIcon::Mobile => "\u{f15a}",
            FaIcon::Desktop => "\u{ebca}",
            FaIcon::TriangleExclamation => "\u{eca1}",
            FaIcon::CircleX => "\u{eb97}",
            FaIcon::CircleInfo => "\u{ee59}",
            FaIcon::CircleCheck => "\u{eb81}",
            FaIcon::CircleQuestion => "\u{f045}",
            FaIcon::Lightbulb => "\u{eea9}",
            FaIcon::Clock => "\u{f20f}",
            FaIcon::Calendar => "\u{eb27}",
            FaIcon::Filter => "\u{ed25}",
            FaIcon::Sort => "\u{f15f}",
            FaIcon::Link => "\u{eeb2}",
            FaIcon::Copy => "\u{ecd5}",
            FaIcon::Scissors => "\u{f0c3}",
            FaIcon::Paste => "\u{eb91}",
            FaIcon::Trash => "\u{ec2a}",
            FaIcon::Pen => "\u{ec86}",
            FaIcon::Download => "\u{ec5a}",
            FaIcon::Upload => "\u{f250}",
            FaIcon::ShareNodes => "\u{f0fe}",
            FaIcon::Envelope => "\u{eef6}",
            FaIcon::Users => "\u{ede3}",
            FaIcon::Lock => "\u{eece}",
            FaIcon::Unlock => "\u{eed2}",
            FaIcon::Shield => "\u{f100}",
            FaIcon::PuzzlePiece => "\u{f452}",
            FaIcon::File => "\u{eceb}",
            FaIcon::FileLines => "\u{ed0f}",
            FaIcon::Cube => "\u{f2f5}",
            FaIcon::ArrowUp => "\u{ea76}",
            FaIcon::ArrowDown => "\u{ea4c}",
            FaIcon::ArrowLeft => "\u{ea60}",
            FaIcon::ArrowRight => "\u{ea6c}",
            FaIcon::WindowMinimize => "\u{f1af}",
            FaIcon::WindowMaximize => "\u{eb7f}",
            FaIcon::WindowRestore => "\u{ecd5}",
            FaIcon::Expand => "\u{ed9c}",
        }
    }
}

/// Equivalente de Remix Icon para los iconos de la interfaz; se pinta el glifo
/// monocromo de la fuente incrustada.
#[cfg(not(windows))]
fn fa_fallback(icon: Icon) -> Option<FaIcon> {
    Some(match icon {
        Icon::Search | Icon::FolderSearch => FaIcon::Search,
        Icon::Folder | Icon::FileExplorer => FaIcon::Folder,
        Icon::FolderOpen | Icon::OpenFile => FaIcon::FolderOpen,
        Icon::NewFolder => FaIcon::Plus,
        Icon::Solution => FaIcon::DiagramProject,
        Icon::Project | Icon::CsprojFile => FaIcon::DiagramProject,
        Icon::CsFile => FaIcon::FileCode,
        Icon::Code => FaIcon::Code,
        Icon::Save | Icon::SaveAll => FaIcon::Save,
        Icon::Undo => FaIcon::Undo,
        Icon::Redo => FaIcon::Redo,
        Icon::Play | Icon::PlayOutline => FaIcon::Play,
        Icon::Stop => FaIcon::Stop,
        Icon::Build | Icon::Rebuild => FaIcon::Hammer,
        Icon::Clean => FaIcon::Broom,
        Icon::Debug | Icon::Bug => FaIcon::Bug,
        Icon::Beaker | Icon::Test => FaIcon::Flask,
        Icon::Settings | Icon::Properties => FaIcon::Gear,
        Icon::Add => FaIcon::Plus,
        Icon::Remove => FaIcon::Minus,
        Icon::Close | Icon::Cancel | Icon::WindowClose => FaIcon::Xmark,
        Icon::ChevronDown => FaIcon::ChevronDown,
        Icon::ChevronUp => FaIcon::ChevronUp,
        Icon::ChevronLeft | Icon::Back | Icon::ArrowLeft => FaIcon::ChevronLeft,
        Icon::ChevronRight | Icon::Forward | Icon::ArrowRight => FaIcon::ChevronRight,
        Icon::More => FaIcon::Ellipsis,
        Icon::Pin => FaIcon::Pin,
        Icon::Refresh | Icon::Sync => FaIcon::Rotate,
        Icon::Bell => FaIcon::Bell,
        Icon::Terminal => FaIcon::Terminal,
        Icon::Home => FaIcon::House,
        Icon::User => FaIcon::User,
        Icon::Cloud => FaIcon::Cloud,
        Icon::Globe => FaIcon::Globe,
        Icon::Device | Icon::Monitor | Icon::Windows => FaIcon::Desktop,
        Icon::Phone | Icon::Tablet | Icon::Android | Icon::Apple => FaIcon::Mobile,
        Icon::Linux => FaIcon::Terminal,
        Icon::Warning => FaIcon::TriangleExclamation,
        Icon::Error => FaIcon::CircleX,
        Icon::Info => FaIcon::CircleInfo,
        Icon::Success => FaIcon::CircleCheck,
        Icon::Help => FaIcon::CircleQuestion,
        Icon::Lightbulb | Icon::Copilot => FaIcon::Lightbulb,
        Icon::History | Icon::Clock => FaIcon::Clock,
        Icon::Calendar => FaIcon::Calendar,
        Icon::Filter => FaIcon::Filter,
        Icon::Sort => FaIcon::Sort,
        Icon::Reference | Icon::Connected | Icon::Link => FaIcon::Link,
        Icon::Copy => FaIcon::Copy,
        Icon::Cut => FaIcon::Scissors,
        Icon::Paste => FaIcon::Paste,
        Icon::Delete => FaIcon::Trash,
        Icon::Edit => FaIcon::Pen,
        Icon::Download => FaIcon::Download,
        Icon::Upload => FaIcon::Upload,
        Icon::Share => FaIcon::ShareNodes,
        Icon::Mail => FaIcon::Envelope,
        Icon::People => FaIcon::Users,
        Icon::Lock => FaIcon::Lock,
        Icon::Unlock => FaIcon::Unlock,
        Icon::Shield => FaIcon::Shield,
        Icon::Extensions => FaIcon::PuzzlePiece,
        Icon::Document | Icon::Page => FaIcon::File,
        Icon::Package | Icon::Dependencies | Icon::Framework | Icon::Analyzer => {
            FaIcon::Cube
        }
        Icon::ArrowUp => FaIcon::ArrowUp,
        Icon::ArrowDown => FaIcon::ArrowDown,
        Icon::ZoomIn => FaIcon::Search,
        Icon::ZoomOut => FaIcon::Search,
        Icon::FullScreen => FaIcon::Expand,
        Icon::Minimize => FaIcon::WindowMinimize,
        Icon::Maximize => FaIcon::WindowMaximize,
        Icon::Restore => FaIcon::WindowRestore,
        _ => return None,
    })
}

pub fn paint_fa(painter: &egui::Painter, rect: Rect, icon: FaIcon, color: Color32) {
    let size = (rect.height() * 1.05).min(rect.width() * 1.05);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon.glyph(),
        FontId::new(size, egui::FontFamily::Name(theme::FONT_ICONS.into())),
        color,
    );
}

pub fn paint(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    // En Linux/Unix no hay Segoe Fluent Icons: se usa Font Awesome Free Solid
    // para los iconos que en Windows se dibujan con esa fuente.
    #[cfg(not(windows))]
    {
        let vector_icon = matches!(
            icon,
            Icon::VSLogo
                | Icon::Solution
                | Icon::RazorFile
                | Icon::XamlFile
                | Icon::JsonFile
                | Icon::XmlFile
                | Icon::TextFile
                | Icon::LogFile
                | Icon::ImageFile
                | Icon::ConfigFile
                | Icon::CsFile
                | Icon::Git
                | Icon::Windows
                | Icon::Apple
                | Icon::Linux
                | Icon::Dot
        );
        if !vector_icon {
            if let Some(fa) = fa_fallback(icon) {
                paint_fa(painter, rect, fa, color);
                return;
            }
            // Último recurso: pequeño rombo para no pintar un glifo vacío.
            let r = rect.shrink(rect.width() * 0.28);
            painter.rect_filled(r, 1.0, color);
            return;
        }
    }
    match icon {
        Icon::VSLogo => theme::draw_vs_logo(painter, rect),
        Icon::Solution => draw_solution(painter, rect, color),
        // Archivos C#: logotipo `brand-c-sharp` de Tabler Icons (https://yesicon.app/es/tabler/brand-c-sharp)
        // en verde #00bd16; proyectos con Remix Icon.
        Icon::CsFile => draw_brand_csharp(painter, rect, theme::current().csharp_green),
        Icon::Project | Icon::CsprojFile => {
            paint_fa(painter, rect, FaIcon::DiagramProject, color)
        }
        Icon::RazorFile => draw_file(painter, rect, theme::current().razor_blue, "@"),
        Icon::XamlFile => draw_file(painter, rect, theme::current().xaml_blue, "X"),
        // Archivos JSON: icono `json` de Material Icon Theme (https://yesicon.app/es/material-icon-theme/json)
        // en su amarillo #f9a825.
        Icon::JsonFile => draw_json_icon(painter, rect, theme::current().json_yellow),
        Icon::XmlFile => draw_file(painter, rect, theme::current().xml_gold, "<>"),
        Icon::TextFile => draw_text_file(painter, rect, theme::current().text_dim),
        Icon::LogFile => draw_text_file(painter, rect, theme::current().text_faint),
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
        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
    }
    let color = if enabled {
        icon.tint()
    } else {
        theme::current().text_faint.gamma_multiply(0.7)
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

/// Botón de icono compacto (18×18) con glifo de 11 px para cabeceras de panel.
pub fn compact_button(ui: &mut egui::Ui, icon: Icon, tooltip: &str, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), sense);
    let hovered = enabled && response.hovered();
    if hovered {
        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
    }
    let color = if enabled {
        icon.tint()
    } else {
        theme::current().text_faint.gamma_multiply(0.7)
    };
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(11.0));
    paint(ui.painter(), icon_rect, icon, color);
    if enabled {
        response.clone().on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
    .on_hover_text(tooltip)
}


pub fn row_icon(ui: &mut egui::Ui, icon: Icon, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui.painter(), rect, icon, icon.tint());
}

// ------------------------------------------------------------------ vectors

/// Muestra un segmento cúbico Bezier en coordenadas del viewBox 24×24.
fn cubic_points(
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for i in 1..=10 {
        let t = i as f32 / 10.0;
        let u = 1.0 - t;
        let x = u * u * u * p0.0
            + 3.0 * u * u * t * p1.0
            + 3.0 * u * t * t * p2.0
            + t * t * t * p3.0;
        let y = u * u * u * p0.1
            + 3.0 * u * u * t * p1.1
            + 3.0 * u * t * t * p2.1
            + t * t * t * p3.1;
        out.push((x, y));
    }
    out
}

/// Icono `brand-c-sharp` de Tabler Icons (https://yesicon.app/es/tabler/brand-c-sharp):
/// trazado vectorial monocromo del logotipo C#, escalado al rectángulo dado.
fn draw_brand_csharp(painter: &egui::Painter, rect: Rect, color: Color32) {
    let s = rect.width().min(rect.height()) / 24.0;
    let ox = rect.center().x - 12.0 * s;
    let oy = rect.center().y - 12.0 * s;
    let to_pos = |(x, y): (f32, f32)| Pos2::new(ox + x * s, oy + y * s);

    let mut main = vec![(10.0, 9.0)];
    main.extend(cubic_points(
        (10.0, 9.0),
        (10.0, 7.343),
        (8.657, 6.0),
        (7.0, 6.0),
    ));
    main.push((6.5, 6.0));
    main.extend(cubic_points(
        (6.5, 6.0),
        (4.567, 6.0),
        (3.0, 7.567),
        (3.0, 9.5),
    ));
    main.push((3.0, 14.5));
    main.extend(cubic_points(
        (3.0, 14.5),
        (3.0, 16.433),
        (4.567, 18.0),
        (6.5, 18.0),
    ));
    main.push((7.0, 18.0));
    main.extend(cubic_points(
        (7.0, 18.0),
        (7.0, 16.343),
        (8.343, 15.0),
        (10.0, 15.0),
    ));

    let stroke = Stroke::new(2.0 * s, color);
    let paths: Vec<Vec<(f32, f32)>> = vec![
        main,
        vec![(16.0, 7.0), (15.0, 17.0)],
        vec![(20.0, 7.0), (19.0, 17.0)],
        vec![(14.0, 10.0), (21.5, 10.0)],
        vec![(21.0, 14.0), (13.5, 14.0)],
    ];
    for path in paths {
        let points: Vec<Pos2> = path.into_iter().map(&to_pos).collect();
        painter.add(egui::Shape::Path(egui::epaint::PathShape::line(
            points, stroke,
        )));
    }
}

/// Icono `json` de Material Icon Theme (https://yesicon.app/es/material-icon-theme/json):
/// corona de triángulos precalculada del trazado SVG, escalada al rectángulo.
fn draw_json_icon(painter: &egui::Painter, rect: Rect, color: Color32) {
    let side = rect.width().min(rect.height());
    let origin = rect.center() - Vec2::splat(side * 0.5);
    let mut mesh = egui::Mesh::default();
    for tri in crate::json_icon::JSON_ICON_TRIANGLES {
        let base = mesh.vertices.len() as u32;
        for p in tri {
            mesh.colored_vertex(
                Pos2::new(origin.x + p[0] * side, origin.y + p[1] * side),
                color,
            );
        }
        mesh.add_triangle(base, base + 1, base + 2);
    }
    painter.add(egui::Shape::mesh(mesh));
}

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
        theme::current().text_faint,
    );
    painter.circle_filled(
        Pos2::new(page.center().x, page.center().y + 1.0),
        1.0,
        Color32::from_rgb(0xE6, 0xE6, 0xEE),
    );
}

/// Icono `file-type-sln` de vscode-icons
/// (https://yesicon.app/es/vscode-icons/file-type-sln): logotipo de la solución
/// en varios tonos de violeta, a partir de su trazado vectorial.
fn draw_solution(painter: &egui::Painter, rect: Rect, _color: Color32) {
    let r = fit(rect, 16.0, 16.0);
    let side = r.width().min(r.height());
    let origin = r.center() - Vec2::splat(side * 0.5);
    let mut mesh = egui::Mesh::default();
    for part in crate::sln_icon::SLN_ICON {
        for tri in part.triangles {
            let base = mesh.vertices.len() as u32;
            for p in tri {
                mesh.colored_vertex(
                    Pos2::new(origin.x + p[0] * side, origin.y + p[1] * side),
                    part.color,
                );
            }
            mesh.add_triangle(base, base + 1, base + 2);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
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
        painter.circle_filled(p, 0.8, theme::current().ide_bg);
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
    painter.circle_filled(Pos2::new(c.x - 1.4, c.y - 2.5), 0.8, theme::current().ide_bg);
    painter.circle_filled(Pos2::new(c.x + 1.4, c.y - 2.5), 0.8, theme::current().ide_bg);
}

fn fit(rect: Rect, w: f32, h: f32) -> Rect {
    Rect::from_center_size(rect.center(), Vec2::new(w.min(rect.width()), h.min(rect.height())))
}
