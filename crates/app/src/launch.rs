//! Visual Studio 2026 style launch window ("Introducción").
//!
//! Shows recent solutions grouped by date, the primary start actions and the
//! create/clone dialogs. Keyboard: Alt+U focuses search, Up/Down select a
//! recent, Enter opens it.

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};

use crate::icons::{self, FaIcon, Icon};
use crate::recents::{format_timestamp, RecentEntry, Recents};
use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectTemplate {
    Console,
    Library,
    WebApi,
    Blazor,
    Razor,
    Maui,
    Wpf,
    WinForms,
    XUnit,
}

impl ProjectTemplate {
    pub const ALL: [ProjectTemplate; 9] = [
        ProjectTemplate::Console,
        ProjectTemplate::Library,
        ProjectTemplate::WebApi,
        ProjectTemplate::Blazor,
        ProjectTemplate::Razor,
        ProjectTemplate::Maui,
        ProjectTemplate::Wpf,
        ProjectTemplate::WinForms,
        ProjectTemplate::XUnit,
    ];

    pub fn title(self) -> &'static str {
        match self {
            ProjectTemplate::Console => "Aplicación de consola",
            ProjectTemplate::Library => "Biblioteca de clases",
            ProjectTemplate::WebApi => "API web de ASP.NET Core",
            ProjectTemplate::Blazor => "Aplicación web Blazor",
            ProjectTemplate::Razor => "Aplicación web Razor Pages",
            ProjectTemplate::Maui => "Aplicación .NET MAUI",
            ProjectTemplate::Wpf => "Aplicación WPF",
            ProjectTemplate::WinForms => "Aplicación Windows Forms",
            ProjectTemplate::XUnit => "Proyecto de prueba xUnit",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            ProjectTemplate::Console => "C#, .NET · Aplicación de línea de comandos",
            ProjectTemplate::Library => "C#, .NET · Biblioteca reutilizable",
            ProjectTemplate::WebApi => "C#, ASP.NET Core · API HTTP con Swagger",
            ProjectTemplate::Blazor => "C#, Blazor · Interfaz web interactiva",
            ProjectTemplate::Razor => "C#, Razor Pages · Aplicación web del lado servidor",
            ProjectTemplate::Maui => "C#, .NET MAUI · Android, iOS, Windows y macOS",
            ProjectTemplate::Wpf => "C#, WPF · Aplicación de escritorio Windows",
            ProjectTemplate::WinForms => "C#, WinForms · Aplicación de escritorio Windows",
            ProjectTemplate::XUnit => "C#, xUnit · Pruebas unitarias",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            ProjectTemplate::Console => Icon::Terminal,
            ProjectTemplate::Library => Icon::Dependencies,
            ProjectTemplate::WebApi => Icon::Globe,
            ProjectTemplate::Blazor => Icon::Code,
            ProjectTemplate::Razor => Icon::RazorFile,
            ProjectTemplate::Maui => Icon::Phone,
            ProjectTemplate::Wpf => Icon::Monitor,
            ProjectTemplate::WinForms => Icon::Windows,
            ProjectTemplate::XUnit => Icon::Beaker,
        }
    }

    pub fn template_id(self) -> &'static str {
        match self {
            ProjectTemplate::Console => "console",
            ProjectTemplate::Library => "classlib",
            ProjectTemplate::WebApi => "webapi",
            ProjectTemplate::Blazor => "blazor",
            ProjectTemplate::Razor => "webapp",
            ProjectTemplate::Maui => "maui",
            ProjectTemplate::Wpf => "wpf",
            ProjectTemplate::WinForms => "winforms",
            ProjectTemplate::XUnit => "xunit",
        }
    }

    pub fn default_name(self) -> &'static str {
        match self {
            ProjectTemplate::Console => "AplicacionConsola",
            ProjectTemplate::Library => "BibliotecaClases",
            ProjectTemplate::WebApi => "ApiWeb",
            ProjectTemplate::Blazor => "AplicacionBlazor",
            ProjectTemplate::Razor => "AplicacionRazor",
            ProjectTemplate::Maui => "AplicacionMaui",
            ProjectTemplate::Wpf => "AplicacionWpf",
            ProjectTemplate::WinForms => "AplicacionWinForms",
            ProjectTemplate::XUnit => "PruebasUnitarias",
        }
    }

    pub fn requires_maui_workload(self) -> bool {
        self == ProjectTemplate::Maui
    }
}

#[derive(Clone, Debug)]
pub struct CreateProjectRequest {
    pub template: ProjectTemplate,
    pub name: String,
    pub location: PathBuf,
    pub solution_name: String,
    pub same_directory: bool,
    pub framework: String,
}

#[derive(Clone, Debug)]
pub struct CloneRepoRequest {
    pub url: String,
    pub path: PathBuf,
    pub recursive: bool,
}

#[derive(Clone, Debug)]
pub enum LaunchAction {
    OpenRecent(PathBuf),
    OpenProjectSolution,
    OpenFolder,
    OpenWorkspace,
    CreateProject(CreateProjectRequest),
    CloneRepo(CloneRepoRequest),
    ContinueWithoutCode,
    InstallMauiWorkload,
    UpdateNow,
    ToggleTheme,
    DownloadDotnet,
    RecheckDotnet,
}

/// Aviso cuando no se encuentra .NET 10 para el sidecar Roslyn.
pub struct DotnetNotice {
    pub reason: String,
}

/// Aviso de versión nueva en GitHub que se muestra en la barra inferior de la
/// ventana de inicio.
pub struct UpdateNotice {
    pub busy: bool,
    pub size: Option<String>,
}

pub struct CreateProjectState {
    pub template: ProjectTemplate,
    pub name: String,
    pub location: String,
    pub solution_name: String,
    pub same_directory: bool,
    pub framework: String,
    pub error: Option<String>,
}

impl Default for CreateProjectState {
    fn default() -> Self {
        let location = default_location();
        Self {
            template: ProjectTemplate::Console,
            name: ProjectTemplate::Console.default_name().into(),
            location: location.to_string_lossy().to_string(),
            solution_name: ProjectTemplate::Console.default_name().into(),
            same_directory: true,
            framework: "net10.0".into(),
            error: None,
        }
    }
}

pub struct CloneRepoState {
    pub url: String,
    pub path: String,
    pub recursive: bool,
    pub error: Option<String>,
}

impl Default for CloneRepoState {
    fn default() -> Self {
        Self {
            url: String::new(),
            path: default_location().to_string_lossy().to_string(),
            recursive: true,
            error: None,
        }
    }
}

pub struct LaunchState {
    pub query: String,
    pub selected: usize,
    pub scroll_to_selected: bool,
    pub focus_search: bool,
    pub create_open: bool,
    pub clone_open: bool,
    pub create: CreateProjectState,
    pub clone: CloneRepoState,
}

impl Default for LaunchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            selected: 0,
            scroll_to_selected: false,
            focus_search: false,
            create_open: false,
            clone_open: false,
            create: CreateProjectState::default(),
            clone: CloneRepoState::default(),
        }
    }
}

impl LaunchState {
    pub fn open_create_dialog(&mut self) {
        self.create_open = true;
        self.clone_open = false;
        self.create.error = None;
        self.create.name = self.create.template.default_name().into();
        self.create.solution_name = self.create.name.clone();
    }

    pub fn open_clone_dialog(&mut self) {
        self.clone_open = true;
        self.create_open = false;
        self.clone.error = None;
    }

    pub fn focus_search(&mut self) {
        self.focus_search = true;
    }
}

pub fn show(
    ctx: &egui::Context,
    state: &mut LaunchState,
    recents: &mut Recents,
    app_icon: Option<&egui::TextureHandle>,
    update: Option<&UpdateNotice>,
    dotnet: Option<&DotnetNotice>,
) -> Option<LaunchAction> {
    // Alt+U focuses the recent search, exactly like Visual Studio.
    if ctx.input_mut(|input| {
        input.consume_key(
            egui::Modifiers {
                alt: true,
                ..Default::default()
            },
            egui::Key::U,
        )
    }) {
        state.focus_search = true;
    }

    if state.clone_open {
        let action = show_clone_dialog(ctx, state);
        if action.is_some() {
            return action;
        }
        return None;
    }

    // ---------------------------------------------------------------- keyboard
    let mut open_selected = false;
    if !state.create_open {
        let filtered_len = recents.filtered(&state.query).len();
        if state.selected >= filtered_len {
            state.selected = filtered_len.saturating_sub(1);
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
            if filtered_len > 0 {
                state.selected = (state.selected + 1).min(filtered_len - 1);
                state.scroll_to_selected = true;
            }
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
            state.selected = state.selected.saturating_sub(1);
            state.scroll_to_selected = true;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter)) {
            open_selected = true;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            if !state.query.is_empty() {
                state.query.clear();
                state.selected = 0;
            }
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            state.open_create_dialog();
        }
    }

    let mut action: Option<LaunchAction> = None;
    if open_selected {
        if let Some(entry) = recents.filtered(&state.query).get(state.selected) {
            action = Some(LaunchAction::OpenRecent(PathBuf::from(&entry.path)));
        }
    }

    // ---------------------------------------------------------------- chrome
    egui::CentralPanel::default()
        .frame(
            egui::Frame::NONE
                .fill(theme::current().launch_bg)
                // Margen superior reducido (20 → 6) para subir el logo, el
                // nombre y la versión; el espacio inferior se compensa para
                // que el resto del contenido no se mueva.
                .inner_margin(egui::Margin {
                    left: 34,
                    right: 34,
                    top: 6,
                    bottom: 20,
                }),
        )
        .show(ctx, |ui| {
            if let Some(chosen) = top_bar(ui, app_icon) {
                action = Some(chosen);
            }
            ui.add_space(32.0);
            // Reserva la altura de la barra inferior para que «Nueva
            // actualización» quede siempre pegada al borde inferior. El
            // contenido se dibuja en un área hija recortada para que no invada
            // la barra aunque la lista de acciones sea más alta.
            let panel_w = ui.available_width();
            let bar_space = if update.is_some() { 12.0 + 46.0 } else { 0.0 };
            let content_h = (ui.available_height() - bar_space).max(160.0);
            let content_rect =
                Rect::from_min_size(ui.cursor().min, Vec2::new(panel_w, content_h));
            {
                let mut child = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(content_rect)
                        .layout(Layout::top_down(Align::LEFT)),
                );
                child.set_clip_rect(content_rect.intersect(ui.clip_rect()));
                child.allocate_ui_with_layout(
                    Vec2::new(panel_w, content_h),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.horizontal_top(|ui| {
                            let total_w = ui.available_width();
                            let gap = 40.0;
                            let left_w = ((total_w - gap) * 0.58).max(430.0);
                            let right_w = (total_w - left_w - gap).max(320.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(left_w, content_h),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    let (open, remove) = recent_list(ui, state, recents, left_w);
                                    if let Some(path) = open {
                                        action = Some(LaunchAction::OpenRecent(path));
                                    }
                                    if let Some(path) = remove {
                                        recents.remove(&path);
                                    }
                                },
                            );
                            ui.add_space(gap);
                            ui.allocate_ui_with_layout(
                                Vec2::new(right_w, content_h),
                                Layout::top_down(Align::LEFT),
                                |ui| {
                                    if let Some(chosen) = actions_panel(ui, state, dotnet) {
                                        action = Some(chosen);
                                    }
                                },
                            );
                        });
                    },
                );
            }
            ui.allocate_rect(content_rect, Sense::hover());
            if let Some(notice) = update {
                ui.add_space(12.0);
                if let Some(chosen) = update_bar(ui, notice) {
                    action = Some(chosen);
                }
            }
        });

    if state.create_open {
        return show_create_window(ctx, state);
    }
    action
}

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn top_bar(ui: &mut egui::Ui, launch_logo: Option<&egui::TextureHandle>) -> Option<LaunchAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        // Keep the icon aspect ratio at 28 px high.
        let height = 28.0;
        let width = launch_logo
            .map(|texture| {
                let size = texture.size_vec2();
                if size.y > 0.0 {
                    (height * size.x / size.y).clamp(0.0, 140.0)
                } else {
                    height
                }
            })
            .unwrap_or(0.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        if let Some(texture) = launch_logo {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new("Visual Code Sharp")
                .font(theme::semibold(15.0))
                .color(theme::current().launch_text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("v{APP_VERSION}"))
                .size(10.5)
                .color(theme::current().launch_dim),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = match theme::current_theme() {
                theme::Theme::Light => "Tema: Claro",
                theme::Theme::Dark => "Tema: Oscuro",
            };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(label)
                            .size(11.0)
                            .color(theme::current().launch_dim),
                    )
                    .frame(false),
                )
                .on_hover_text("Cambiar entre tema oscuro y tema claro")
                .clicked()
            {
                action = Some(LaunchAction::ToggleTheme);
            }
        });
    });
    action
}

fn recent_list(
    ui: &mut egui::Ui,
    state: &mut LaunchState,
    recents: &mut Recents,
    width: f32,
) -> (Option<PathBuf>, Option<String>) {
    ui.label(
        RichText::new("Introducción")
            .font(theme::semibold(26.0))
            .color(theme::current().launch_text),
    );
    ui.add_space(14.0);

    // Search field.
    let search_id = egui::Id::new("launch_recent_search");
    let search_h = 36.0;
    let (search_rect, _) = ui.allocate_exact_size(Vec2::new(width, search_h), Sense::hover());
    ui.painter()
        .rect_filled(search_rect, 7.0, theme::current().launch_search_box);
    let icon_rect = Rect::from_center_size(
        Pos2::new(search_rect.min.x + 18.0, search_rect.center().y),
        Vec2::splat(16.0),
    );
    icons::paint(
        ui.painter(),
        icon_rect,
        Icon::Search,
        theme::current().launch_dim,
    );
    let text_rect = Rect::from_min_max(
        Pos2::new(search_rect.min.x + 36.0, search_rect.min.y + 6.0),
        Pos2::new(search_rect.max.x - 64.0, search_rect.max.y - 6.0),
    );
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect).layout(
        Layout::left_to_right(Align::Center),
    ));
    child.add(
        egui::TextEdit::singleline(&mut state.query)
            .id(search_id)
            .hint_text(
                RichText::new("Buscar en recientes (Alt+U)")
                    .color(theme::current().launch_dim)
                    .size(12.5),
            )
            .frame(false)
            .desired_width(text_rect.width())
            .text_color(theme::current().launch_text),
    );
    if state.query.is_empty() {
        ui.painter().text(
            Pos2::new(search_rect.max.x - 16.0, search_rect.center().y),
            Align2::RIGHT_CENTER,
            "Alt+U",
            FontId::proportional(10.5),
            theme::current().launch_dim,
        );
    } else {
        let clear_rect = Rect::from_center_size(
            Pos2::new(search_rect.max.x - 18.0, search_rect.center().y),
            Vec2::splat(18.0),
        );
        let resp = ui.interact(clear_rect, egui::Id::new("launch_clear_search"), Sense::click());
        if resp.clicked() {
            state.query.clear();
            state.selected = 0;
        }
        icons::paint(
            ui.painter(),
            clear_rect.shrink(3.0),
            Icon::Close,
            if resp.hovered() {
                theme::current().launch_text
            } else {
                theme::current().launch_dim
            },
        );
    }
    if state.focus_search {
        child.memory_mut(|m| m.request_focus(search_id));
        state.focus_search = false;
    }

    ui.add_space(16.0);
    let groups = recents.groups(&state.query);
    if groups.is_empty() {
        empty_recents(ui);
        return (None, None);
    }

    let mut remove: Option<String> = None;
    let mut open: Option<PathBuf> = None;
    let mut running = 0usize;
    egui::ScrollArea::vertical()
        .id_salt("launch_recents")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (label, entries) in &groups {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(*label)
                        .font(theme::semibold(12.5))
                        .color(theme::current().launch_dim),
                );
                ui.add_space(2.0);
                for entry in entries {
                    let index = running;
                    running += 1;
                    let selected = index == state.selected;
                    let resp = recent_row(ui, entry, selected, width);
                    if selected && state.scroll_to_selected {
                        resp.scroll_to_me(Some(Align::Center));
                    }
                    if resp.clicked() || resp.double_clicked() {
                        state.selected = index;
                        open = Some(PathBuf::from(&entry.path));
                    }
                    resp.context_menu(|ui| {
                        if ui.button("Abrir").clicked() {
                            open = Some(PathBuf::from(&entry.path));
                            ui.close_menu();
                        }
                        if ui.button("Quitar de la lista").clicked() {
                            remove = Some(entry.path.clone());
                            ui.close_menu();
                        }
                        if ui.button("Abrir carpeta contenedora").clicked() {
                            let path = PathBuf::from(&entry.path);
                            let folder = if path.is_dir() {
                                path
                            } else {
                                path.parent().map(Path::to_path_buf).unwrap_or(path)
                            };
                            let (program, args) = crate::platform::reveal_command(&folder, false);
                            let _ = std::process::Command::new(program).args(args).spawn();
                            ui.close_menu();
                        }
                    });
                    ui.add_space(2.0);
                }
            }
        });
    state.scroll_to_selected = false;
    (open, remove)
}

fn empty_recents(ui: &mut egui::Ui) {
    ui.add_space(26.0);
    ui.label(
        RichText::new("Aún no hay soluciones recientes")
            .font(theme::semibold(15.0))
            .color(theme::current().launch_text),
    );
    ui.add_space(4.0);
    ui.label(
        RichText::new("Los proyectos y carpetas que abras aparecerán aquí para tenerlos a mano.")
            .size(12.0)
            .color(theme::current().launch_dim),
    );
    ui.add_space(14.0);
    ui.label(
        RichText::new("Sugerencia: usa Ctrl+N para crear un proyecto o Ctrl+Shift+O para abrir una solución.")
            .size(11.5)
            .color(theme::current().launch_dim),
    );
}

fn recent_row(
    ui: &mut egui::Ui,
    entry: &RecentEntry,
    selected: bool,
    width: f32,
) -> egui::Response {
    let height = 54.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = response.hovered();
    if selected {
        ui.painter()
            .rect_filled(rect, 6.0, theme::current().launch_panel_hover);
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height())),
            1.5,
            theme::current().launch_accent,
        );
    } else if hovered {
        ui.painter()
            .rect_filled(rect, 6.0, theme::current().launch_panel);
    }

    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Vec2::splat(26.0),
    );
    let icon = match entry.kind.as_str() {
        "solution" => Icon::Solution,
        "project" => Icon::Project,
        "workspace" => Icon::Extensions,
        "file" => crate::solution::icon_for_file(&entry.path),
        _ => Icon::Folder,
    };
    icons::paint(ui.painter(), icon_rect, icon, icon.tint());

    let text_x = rect.min.x + 48.0;
    let date = format_timestamp(entry.timestamp);
    let name = truncate(&entry.name, 52);
    ui.painter().text(
        Pos2::new(text_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(13.0),
        if selected || hovered {
            theme::current().launch_text
        } else {
            theme::current().launch_text.gamma_multiply(0.94)
        },
    );
    let path = truncate(&entry.path, 72);
    ui.painter().text(
        Pos2::new(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        path,
        FontId::proportional(10.8),
        theme::current().launch_dim,
    );
    if width > 620.0 {
        ui.painter().text(
            Pos2::new(rect.max.x - 12.0, rect.center().y),
            Align2::RIGHT_CENTER,
            date,
            FontId::proportional(10.5),
            theme::current().launch_dim.gamma_multiply(0.9),
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(&entry.path)
}

/// Barra inferior de ancho completo con «Nueva actualización» y un único botón
/// «Instalar».
fn update_bar(ui: &mut egui::Ui, notice: &UpdateNotice) -> Option<LaunchAction> {
    let mut action = None;
    egui::Frame::NONE
        .fill(theme::current().launch_search_box)
        .corner_radius(7.0)
        .stroke(Stroke::new(1.0_f32, theme::current().launch_accent))
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let button_area = 108.0;
                let text_w = (ui.available_width() - button_area - 12.0).max(60.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(text_w, 26.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let title = match &notice.size {
                            Some(size) => format!("Nueva actualización · {size}"),
                            None => "Nueva actualización".to_string(),
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(title)
                                    .font(theme::semibold(13.0))
                                    .color(theme::current().launch_text),
                            )
                            .truncate(),
                        );
                    },
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_enabled_ui(!notice.busy, |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Instalar")
                                        .font(theme::semibold(12.0))
                                        .color(Color32::WHITE),
                                )
                                .fill(theme::current().accent)
                                .corner_radius(4.0)
                                .min_size(Vec2::new(86.0, 28.0)),
                            )
                            .clicked()
                        {
                            action = Some(LaunchAction::UpdateNow);
                        }
                    });
                });
            });
        });
    action
}

fn actions_panel(
    ui: &mut egui::Ui,
    state: &mut LaunchState,
    dotnet: Option<&DotnetNotice>,
) -> Option<LaunchAction> {
    ui.add_space(2.0);
    let mut action = None;
    if let Some(notice) = dotnet {
        egui::Frame::NONE
            .fill(theme::current().launch_search_box)
            .corner_radius(7.0)
            .stroke(Stroke::new(1.0_f32, theme::current().warning))
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Falta .NET 10")
                        .font(theme::semibold(12.5))
                        .color(theme::current().warning),
                );
                ui.label(
                    RichText::new(&notice.reason)
                        .size(10.8)
                        .color(theme::current().launch_dim),
                );
                ui.label(
                    RichText::new("El editor funciona sin .NET, pero Roslyn, la depuración y las pruebas no estarán disponibles.")
                        .size(10.5)
                        .color(theme::current().launch_dim),
                );
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Descargar .NET 10")
                                    .font(theme::semibold(11.5))
                                    .color(Color32::WHITE),
                            )
                            .fill(theme::current().accent)
                            .corner_radius(4.0),
                        )
                        .clicked()
                    {
                        action = Some(LaunchAction::DownloadDotnet);
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Volver a comprobar")
                                    .size(11.5)
                                    .color(theme::current().launch_text),
                            )
                            .fill(theme::current().launch_panel)
                            .corner_radius(4.0),
                        )
                        .clicked()
                    {
                        action = Some(LaunchAction::RecheckDotnet);
                    }
                });
            });
        ui.add_space(10.0);
    }
    ui.label(
        RichText::new("Comenzar")
            .font(theme::semibold(15.0))
            .color(theme::current().launch_dim),
    );
    ui.add_space(12.0);

    let actions: [(&str, &str, FaIcon); 5] = [
        (
            "Crear un proyecto",
            "Elige una plantilla para empezar",
            FaIcon::Plus,
        ),
        (
            "Abrir un proyecto o solución",
            "Trabaja con una solución existente",
            FaIcon::DiagramProject,
        ),
        (
            "Abrir una carpeta",
            "Edita código sin solución ni proyecto",
            FaIcon::FolderOpen,
        ),
        (
            "Abrir un área de trabajo",
            "Abre un archivo .code-workspace",
            FaIcon::LayerGroup,
        ),
        (
            "Clonar un repositorio",
            "Obtén código desde GitHub o Azure DevOps",
            FaIcon::CodeBranch,
        ),
    ];
    for (index, (title, subtitle, icon)) in actions.iter().enumerate() {
        if action_row(ui, *icon, title, subtitle) {
            action = Some(match index {
                0 => {
                    state.open_create_dialog();
                    return None;
                }
                1 => LaunchAction::OpenProjectSolution,
                2 => LaunchAction::OpenFolder,
                3 => LaunchAction::OpenWorkspace,
                _ => {
                    state.open_clone_dialog();
                    return None;
                }
            });
        }
        ui.add_space(6.0);
    }

    ui.add_space(20.0);
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if ui
            .add(
                egui::Button::new(
                    RichText::new("Continuar sin código")
                        .size(12.5)
                        .color(theme::current().launch_accent),
                )
                .frame(false),
            )
            .clicked()
        {
            action = Some(LaunchAction::ContinueWithoutCode);
        }
    });
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(10.0);
    ui.label(
        RichText::new("¿Primera vez con .NET MAUI?")
            .size(11.5)
            .color(theme::current().launch_dim),
    );
    ui.add_space(4.0);
    if ui
        .add(
            egui::Button::new(
                RichText::new("Instalar la carga de trabajo de MAUI")
                    .size(11.5)
                    .color(theme::current().launch_accent),
            )
            .frame(false),
        )
        .clicked()
    {
        action = Some(LaunchAction::InstallMauiWorkload);
    }

    action
}

fn action_row(ui: &mut egui::Ui, icon: FaIcon, title: &str, subtitle: &str) -> bool {
    let width = ui.available_width();
    let height = 54.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let hovered = response.hovered();
    if hovered {
        ui.painter()
            .rect_filled(rect, 7.0, theme::current().launch_panel_hover);
    }
    let tile = Rect::from_center_size(
        Pos2::new(rect.min.x + 30.0, rect.center().y),
        Vec2::splat(36.0),
    );
    ui.painter()
        .rect_filled(tile, 7.0, theme::current().launch_search_box);
    icons::paint_fa(
        ui.painter(),
        tile.shrink(10.0),
        icon,
        theme::current().launch_accent,
    );
    let text_x = rect.min.x + 56.0;
    ui.painter().text(
        Pos2::new(text_x, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        FontId::proportional(13.5),
        theme::current().launch_text,
    );
    ui.painter().text(
        Pos2::new(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(10.8),
        theme::current().launch_dim,
    );
    if hovered {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                Pos2::new(rect.max.x - 20.0, rect.center().y),
                Vec2::splat(14.0),
            ),
            Icon::ChevronRight,
            theme::current().launch_accent,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

// ---------------------------------------------------------------------- dialogs

pub fn show_create_dialog(ctx: &egui::Context, state: &mut LaunchState) -> Option<LaunchAction> {
    if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        state.create_open = false;
        return None;
    }

    let mut action: Option<LaunchAction> = None;
    let mut close = false;
    let mut create = false;

    let response = egui::Modal::new(egui::Id::new("launch_create_project"))
        .frame(create_dialog_frame())
        .show(ctx, |ui| {
            ui.set_width(780.0);
            let outcome = create_dialog_content(ui, state);
            close = outcome.close;
            create = outcome.create;
        });

    if response.backdrop_response.clicked() {
        close = true;
    }

    if create {
        if let Some(request) = build_create_request(state) {
            action = Some(LaunchAction::CreateProject(request));
            close = true;
        }
    }

    if close {
        state.create_open = false;
    }
    action
}

/// Ventana nativa independiente para «Crear un proyecto» desde el inicio.
pub fn show_create_window(ctx: &egui::Context, state: &mut LaunchState) -> Option<LaunchAction> {
    let mut builder = egui::ViewportBuilder::default()
        .with_title("Crear un proyecto")
        .with_inner_size([860.0, 700.0])
        .with_min_inner_size([820.0, 640.0])
        .with_resizable(true)
        .with_app_id("visualcodesharp-create-project");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(crate::APP_ICON_PNG) {
        builder = builder.with_icon(icon);
    }
    let viewport_id = egui::ViewportId::from_hash_of("vcs_create_project_window");
    ctx.show_viewport_immediate(viewport_id, builder, |ctx, class| -> Option<LaunchAction> {
        if class == egui::ViewportClass::Embedded {
            return show_create_dialog(ctx, state);
        }
        if ctx.input(|input| input.viewport().close_requested()) {
            state.create_open = false;
            return None;
        }
        let escape = ctx
            .input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let mut action: Option<LaunchAction> = None;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::current().modal_bg)
                    .inner_margin(egui::Margin::same(22)),
            )
            .show(ctx, |ui| {
                let mut outcome = egui::ScrollArea::vertical()
                    .id_salt("create_project_window_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        create_dialog_content(ui, state)
                    })
                    .inner;
                if escape {
                    outcome.close = true;
                }
                if outcome.create {
                    if let Some(request) = build_create_request(state) {
                        action = Some(LaunchAction::CreateProject(request));
                        outcome.close = true;
                    }
                }
                if outcome.close {
                    state.create_open = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        action
    })
}

fn create_dialog_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(theme::current().modal_bg)
        .corner_radius(10.0)
        .stroke(Stroke::new(1.0_f32, theme::current().modal_border))
        .inner_margin(egui::Margin::same(22))
        .shadow(egui::epaint::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: Color32::from_black_alpha(160),
        })
}

struct CreateDialogOutcome {
    close: bool,
    create: bool,
}

fn create_dialog_content(ui: &mut egui::Ui, state: &mut LaunchState) -> CreateDialogOutcome {
    let mut outcome = CreateDialogOutcome {
        close: false,
        create: false,
    };
    ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Crear un proyecto")
                        .font(theme::semibold(19.0))
                        .color(theme::current().modal_text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::small_button(ui, Icon::Close, "Cerrar", true).clicked() {
                        outcome.close = true;
                    }
                });
            });
            ui.label(
                RichText::new("Elige una plantilla y configura las opciones del nuevo proyecto.")
                    .size(11.5)
                    .color(theme::current().modal_text_dim),
            );
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(12.0);

            ui.horizontal_top(|ui| {
                // Template list.
                ui.allocate_ui_with_layout(
                    Vec2::new(330.0, 484.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new("Plantillas")
                                .font(theme::semibold(11.5))
                                .color(theme::current().modal_text_dim),
                        );
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical()
                            .id_salt("launch_templates")
                            .max_height(456.0)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for template in ProjectTemplate::ALL {
                                    let selected = state.create.template == template;
                                    let (rect, response) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), 48.0),
                                        Sense::click(),
                                    );
                                    if selected {
                                        ui.painter().rect_filled(
                                            rect,
                                            6.0,
                                            theme::current().modal_selected_bg,
                                        );
                                        ui.painter().rect_filled(
                                            Rect::from_min_size(
                                                rect.min,
                                                Vec2::new(3.0, rect.height()),
                                            ),
                                            1.5,
                                            theme::current().launch_accent,
                                        );
                                    } else if response.hovered() {
                                        ui.painter().rect_filled(
                                            rect,
                                            6.0,
                                            theme::current().modal_hover_bg,
                                        );
                                    }
                                    let icon_rect = Rect::from_center_size(
                                        Pos2::new(rect.min.x + 24.0, rect.center().y),
                                        Vec2::splat(22.0),
                                    );
                                    icons::paint(
                                        ui.painter(),
                                        icon_rect,
                                        template.icon(),
                                        template.icon().tint(),
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.min.x + 44.0, rect.center().y - 8.0),
                                        Align2::LEFT_CENTER,
                                        template.title(),
                                        FontId::proportional(12.5),
                                        theme::current().modal_text,
                                    );
                                    ui.painter().text(
                                        Pos2::new(rect.min.x + 44.0, rect.center().y + 9.0),
                                        Align2::LEFT_CENTER,
                                        template.subtitle(),
                                        FontId::proportional(9.8),
                                        theme::current().modal_text_dim,
                                    );
                                    if response.clicked() {
                                        state.create.template = template;
                                        state.create.name = template.default_name().into();
                                        state.create.solution_name = state.create.name.clone();
                                        state.create.error = None;
                                    }
                                    ui.add_space(2.0);
                                }
                            });
                    },
                );
                ui.add_space(18.0);
                // A manual fixed-height divider: `ui.separator()` in a horizontal
                // layout would stretch to the full screen height and bloat the modal.
                let (divider, _) =
                    ui.allocate_exact_size(Vec2::new(1.0, 484.0), Sense::hover());
                ui.painter()
                    .rect_filled(divider, 0.0, theme::current().modal_border);
                ui.add_space(18.0);

                // Form.
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), 484.0),
                    Layout::top_down(Align::LEFT),
                    |ui| {
                        ui.label(
                            RichText::new("Configurar el nuevo proyecto")
                                .font(theme::semibold(11.5))
                                .color(theme::current().modal_text_dim),
                        );
                        ui.add_space(8.0);
                        field_label(ui, "Nombre del proyecto");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.create.name)
                                .desired_width(f32::INFINITY)
                                .text_color(theme::current().modal_text)
                                .background_color(theme::current().modal_field_bg)
                                .margin(egui::Margin::symmetric(8, 5)),
                        );
                        ui.add_space(10.0);
                        field_label(ui, "Ubicación");
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut state.create.location)
                                    .desired_width(ui.available_width() - 74.0)
                                    .text_color(theme::current().modal_text)
                                    .background_color(theme::current().modal_field_bg)
                                    .margin(egui::Margin::symmetric(8, 5)),
                            );
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("Examinar…")
                                            .size(11.0)
                                            .color(theme::current().modal_text),
                                    )
                                    .fill(theme::current().modal_button_bg)
                                    .corner_radius(4.0),
                                )
                                .clicked()
                            {
                                if let Some(folder) = rfd::FileDialog::new()
                                    .set_title("Seleccionar ubicación del proyecto")
                                    .pick_folder()
                                {
                                    state.create.location = folder.to_string_lossy().to_string();
                                }
                            }
                        });
                        ui.add_space(10.0);
                        field_label(ui, "Nombre de la solución");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.create.solution_name)
                                .desired_width(f32::INFINITY)
                                .text_color(theme::current().modal_text)
                                .background_color(theme::current().modal_field_bg)
                                .margin(egui::Margin::symmetric(8, 5)),
                        );
                        ui.add_space(10.0);
                        ui.checkbox(
                            &mut state.create.same_directory,
                            RichText::new("Colocar la solución y el proyecto en el mismo directorio")
                                .size(11.5)
                                .color(theme::current().modal_text),
                        );
                        ui.add_space(10.0);
                        field_label(ui, "Plataforma de destino");
                        ui.scope(|ui| {
                            let visuals = ui.visuals_mut();
                            visuals.widgets.inactive.weak_bg_fill = theme::current().modal_field_bg;
                            visuals.widgets.inactive.bg_fill = theme::current().modal_field_bg;
                            visuals.widgets.inactive.bg_stroke =
                                Stroke::new(1.0_f32, theme::current().modal_border);
                            visuals.widgets.hovered.weak_bg_fill = theme::current().modal_hover_bg;
                            visuals.widgets.hovered.bg_stroke =
                                Stroke::new(1.0_f32, theme::current().modal_border);
                            ui.add_space(0.0);
                            ui.spacing_mut().interact_size.y = 28.0;
                            egui::ComboBox::from_id_salt("launch_framework")
                                .selected_text(
                                    RichText::new(framework_label(&state.create.framework))
                                        .color(theme::current().modal_text),
                                )
                                .width(ui.available_width())
                                .show_ui(ui, |ui| {
                                    for framework in ["net10.0", "net9.0", "net8.0"] {
                                        ui.selectable_value(
                                            &mut state.create.framework,
                                            framework.to_string(),
                                            framework_label(framework),
                                        );
                                    }
                                });
                        });
                        if state.create.template.requires_maui_workload() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(
                                    "La plantilla MAUI requiere la carga de trabajo .NET MAUI. Puedes instalarla desde el inicio o desde Herramientas.",
                                )
                                .size(10.5)
                                .color(theme::current().warning),
                            );
                        }
                        if let Some(error) = &state.create.error {
                            ui.add_space(8.0);
                            ui.label(RichText::new(error).size(11.0).color(theme::current().error));
                        }
                    },
                );
            });

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Se creará un proyecto de C# con .NET 10 y una solución de Visual Studio.")
                        .size(10.8)
                        .color(theme::current().modal_text_dim),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Crear")
                                    .font(theme::semibold(12.0))
                                    .color(Color32::WHITE),
                            )
                            .fill(theme::current().accent)
                            .corner_radius(4.0)
                            .min_size(Vec2::new(92.0, 30.0)),
                        )
                        .clicked()
                    {
                        outcome.create = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Cancelar").size(12.0).color(theme::current().modal_text),
                            )
                            .fill(theme::current().modal_button_bg)
                            .corner_radius(4.0)
                            .min_size(Vec2::new(92.0, 30.0)),
                        )
                        .clicked()
                    {
                        outcome.close = true;
                    }
                });
            });
    outcome
}

fn build_create_request(state: &mut LaunchState) -> Option<CreateProjectRequest> {
    let name = state.create.name.trim().to_string();
        let solution = state.create.solution_name.trim().to_string();
        let location = PathBuf::from(state.create.location.trim());
        let mut error = None;
        if name.is_empty() {
            error = Some("Escribe un nombre para el proyecto.".to_string());
        } else if !name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.'))
        {
            error = Some("El nombre solo puede contener letras, números, '_', '-' y '.'.".to_string());
        } else if state.create.location.trim().is_empty() {
            error = Some("Selecciona una ubicación para el proyecto.".to_string());
        } else if !location.is_dir() {
            error = Some("La ubicación seleccionada no existe.".to_string());
        } else if solution.is_empty() {
            error = Some("Escribe un nombre para la solución.".to_string());
        }
        if let Some(error) = error {
            state.create.error = Some(error);
            None
        } else {
            Some(CreateProjectRequest {
                template: state.create.template,
                name,
                location,
                solution_name: solution,
                same_directory: state.create.same_directory,
                framework: state.create.framework.clone(),
            })
        }
}

fn show_clone_dialog(ctx: &egui::Context, state: &mut LaunchState) -> Option<LaunchAction> {
    if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        state.clone_open = false;
        return None;
    }

    let mut action = None;
    let mut close = false;
    let mut clone = false;

    let response = egui::Modal::new(egui::Id::new("launch_clone_repo"))
        .frame(
            egui::Frame::NONE
                .fill(theme::current().modal_bg)
                .corner_radius(10.0)
                .stroke(Stroke::new(1.0_f32, theme::current().modal_border))
                .inner_margin(egui::Margin::same(22))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 12],
                    blur: 32,
                    spread: 0,
                    color: Color32::from_black_alpha(160),
                }),
        )
        .show(ctx, |ui| {
            ui.set_width(560.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Clonar un repositorio")
                        .font(theme::semibold(18.0))
                        .color(theme::current().modal_text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icons::small_button(ui, Icon::Close, "Cerrar", true).clicked() {
                        close = true;
                    }
                });
            });
            ui.label(
                RichText::new("Escribe la dirección URL del repositorio Git que quieres clonar.")
                    .size(11.5)
                    .color(theme::current().modal_text_dim),
            );
            ui.add_space(14.0);
            field_label(ui, "Dirección URL del repositorio");
            ui.add(
                egui::TextEdit::singleline(&mut state.clone.url)
                    .hint_text("https://github.com/usuario/repositorio.git")
                    .desired_width(f32::INFINITY)
                    .text_color(theme::current().modal_text)
                    .background_color(theme::current().modal_field_bg)
                    .margin(egui::Margin::symmetric(8, 5)),
            );
            ui.add_space(10.0);
            field_label(ui, "Ruta de acceso local");
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.clone.path)
                        .desired_width(ui.available_width() - 74.0)
                        .text_color(theme::current().modal_text)
                        .background_color(theme::current().modal_field_bg)
                        .margin(egui::Margin::symmetric(8, 5)),
                );
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new("Examinar…")
                                .size(11.0)
                                .color(theme::current().modal_text),
                        )
                        .fill(theme::current().modal_button_bg)
                        .corner_radius(4.0),
                    )
                    .clicked()
                {
                    if let Some(folder) = rfd::FileDialog::new()
                        .set_title("Seleccionar carpeta de destino")
                        .pick_folder()
                    {
                        state.clone.path = folder.to_string_lossy().to_string();
                    }
                }
            });
            ui.add_space(8.0);
            ui.checkbox(
                &mut state.clone.recursive,
                RichText::new("Clonar también los submódulos")
                    .size(11.5)
                    .color(theme::current().modal_text),
            );
            if let Some(error) = &state.clone.error {
                ui.add_space(8.0);
                ui.label(RichText::new(error).size(11.0).color(theme::current().error));
            }
            ui.add_space(14.0);
            ui.separator();
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Clonar")
                                    .font(theme::semibold(12.0))
                                    .color(Color32::WHITE),
                            )
                            .fill(theme::current().accent)
                            .corner_radius(4.0)
                            .min_size(Vec2::new(92.0, 30.0)),
                        )
                        .clicked()
                    {
                        clone = true;
                    }
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Cancelar").size(12.0).color(theme::current().modal_text),
                            )
                            .fill(theme::current().modal_button_bg)
                            .corner_radius(4.0)
                            .min_size(Vec2::new(92.0, 30.0)),
                        )
                        .clicked()
                    {
                        close = true;
                    }
                });
            });
        });

    if response.backdrop_response.clicked() {
        close = true;
    }

    if clone {
        let url = state.clone.url.trim().to_string();
        let path_text = state.clone.path.trim().to_string();
        if url.is_empty() {
            state.clone.error = Some("Escribe la dirección URL del repositorio.".into());
        } else if path_text.is_empty() {
            state.clone.error = Some("Selecciona una carpeta de destino.".into());
        } else {
            let mut path = PathBuf::from(&path_text);
            // If the user selected a parent folder, append the repository name.
            if path.is_dir() {
                if let Some(name) = repo_name_from_url(&url) {
                    let candidate = path.join(&name);
                    if !candidate.exists() {
                        path = candidate;
                    }
                }
            }
            action = Some(LaunchAction::CloneRepo(CloneRepoRequest {
                url,
                path,
                recursive: state.clone.recursive,
            }));
            close = true;
        }
    }

    if close {
        state.clone_open = false;
    }
    action
}

fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .size(11.0)
            .color(theme::current().modal_text_dim),
    );
    ui.add_space(2.0);
}

fn framework_label(framework: &str) -> &'static str {
    match framework {
        "net9.0" => ".NET 9.0 (STS)",
        "net8.0" => ".NET 8.0 (LTS)",
        _ => ".NET 10.0 (LTS)",
    }
}

fn truncate(text: &str, max_chars: usize) -> String {
    let mut result: String = text.chars().take(max_chars).collect();
    if text.chars().count() > max_chars {
        result.push('…');
    }
    result
}

fn repo_name_from_url(url: &str) -> Option<String> {
    let trimmed = url.trim_end_matches('/').trim_end_matches(".git");
    let name = trimmed.rsplit(['/', '\\', ':']).next()?;
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

pub fn default_location() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let repos = PathBuf::from(&profile).join("source").join("repos");
        if repos.is_dir() {
            return repos;
        }
        let documents = PathBuf::from(&profile).join("Documents");
        if documents.is_dir() {
            return documents;
        }
        return PathBuf::from(profile);
    }
    PathBuf::from(".")
}


