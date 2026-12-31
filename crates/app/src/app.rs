//! Main application: launch window, IDE chrome, explorer, tabs, editor,
//! completion popup, build/run/NuGet/Android/Git integration and sidecar lifecycle.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Color32, FontId, Layout, Pos2, Rect, RichText, Sense, Stroke, Vec2,
};
use serde_json::{json, Value};

use vcs_core::Document;
use vcs_csharp::{
    code_lens_result, completion_items, definition_result, format_result, references_result,
    workspace_info, CodeLens, CompletionItem, DefinitionLocation, Diagnostic, DotnetStatus,
    Event as SidecarEvent, Sidecar,
};

use crate::about;
use crate::chat::{self, ChatMessage, ChatRole, ChatState, ChatUiAction};
use crate::editor::{self, CompletionAction};
use crate::explorer::{self, ExplorerState, PanelTab};
use crate::find::{self, FindAction, FindFocus, FindOptions, FindScope, FindWidget};
use crate::highlight::{HighlightState, Highlighter, COL_TEXT};
use crate::icons::{self, Icon};
use crate::launch::{
    self, CloneRepoRequest, CreateProjectRequest, DotnetNotice, LaunchAction, LaunchState,
    UpdateNotice,
};
use crate::recents::{self, Recents};
use crate::references::{ReferencesAction, ReferencesState};
use crate::run;
use crate::runner::{
    self, BuildDiagnostic, DiagnosticSeverity, JobKind, Runner, RunnerEvent, VulnerablePackage,
};
use crate::solution::{self, ExplorerNode, NodeKind, ProjectInfo, SolutionInfo};
use crate::tabs;
use crate::theme;
use crate::updater::{self, UpdateManifest, UpdateState};

// ---------------------------------------------------------------------- state types

/// Default IDE window size.
pub const IDE_WINDOW_SIZE: [f32; 2] = [1500.0, 940.0];
/// Launch screen default: 30% smaller than the IDE window (70% of 1500×940).
pub const LAUNCH_WINDOW_SIZE: [f32; 2] = [1050.0, 658.0];
/// Cada cuánto se comprueba automáticamente si hay una versión nueva en GitHub.
const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(600);
/// Separación mínima entre comprobaciones automáticas al recuperar el foco.
const UPDATE_CHECK_MIN_GAP: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Launch,
    Update,
    Ide,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    Errors,
    Output,
    Variables,
    CallStack,
    CallHierarchy,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum LogSource {
    App,
    Roslyn,
    Build,
    Run,
    Audit,
    Git,
    Android,
}

impl LogSource {
    fn label(self) -> &'static str {
        match self {
            LogSource::App => "IDE",
            LogSource::Roslyn => "Roslyn",
            LogSource::Build => "Compilación",
            LogSource::Run => "Ejecución",
            LogSource::Audit => "NuGet",
            LogSource::Git => "Git",
            LogSource::Android => "Android",
        }
    }

    fn for_job(kind: JobKind) -> Self {
        match kind {
            JobKind::Build
            | JobKind::Publish
            | JobKind::Rebuild
            | JobKind::Clean
            | JobKind::Test
            | JobKind::ProjectCreate => LogSource::Build,
            JobKind::Run => LogSource::Run,
            JobKind::Audit
            | JobKind::Restore
            | JobKind::Outdated
            | JobKind::PackageUpdate => LogSource::Audit,
            JobKind::GitClone
            | JobKind::GitInit
            | JobKind::GitStatus
            | JobKind::GitAdd
            | JobKind::GitCommit
            | JobKind::GitPull
            | JobKind::GitPush => LogSource::Git,
            JobKind::WorkloadInstall
            | JobKind::AndroidDependencies
            | JobKind::EmulatorCreate
            | JobKind::EmulatorStart
            | JobKind::AvdList => LogSource::Android,
            JobKind::UpdateCheck | JobKind::UpdateFetch | JobKind::UpdateBuild | JobKind::Other => {
                LogSource::App
            }
        }
    }
}

struct LogLine {
    source: LogSource,
    color: Color32,
    text: String,
}

/// Ajustes persistentes de la aplicación (spec 079, FR-001). Se guardan en
/// `settings.json` dentro de la carpeta de configuración.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Settings {
    #[serde(default)]
    theme: String,
}

fn load_settings() -> Settings {
    load_settings_from(&crate::platform::settings_path())
}

fn load_settings_from(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &Settings) {
    let _ = save_settings_to(&crate::platform::settings_path(), settings);
}

fn save_settings_to(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(settings)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text)?;
    if std::fs::rename(&tmp, path).is_err() {
        let _ = std::fs::remove_file(path);
        if let Err(err) = std::fs::rename(&tmp, path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(err);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialog {
    None,
    NuGet,
    Emulator,
    Git,
    GoToLine,
    About,
    Rename,
    Properties,
    RenameSymbol,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ConfirmKind {
    CloseTab(usize),
    CloseSolution,
    Exit,
}

/// Estado del diálogo de renombrar solución/proyecto (spec 076, FR-003).
struct RenameState {
    /// Ruta del elemento; `None` usa `ws.open_path` (solución sin `.sln`).
    path: Option<PathBuf>,
    kind: NodeKind,
    /// Nombre editable sin extensión (para archivos) o con ella (carpetas).
    name: String,
    error: Option<String>,
    /// Pendiente de seleccionar todo el texto al ganar el foco.
    select_pending: bool,
}

/// Datos de solo lectura del diálogo de propiedades de la solución
/// (spec 076, FR-006; para proyectos rige la spec 083).
struct PropertiesInfo {
    title: String,
    rows: Vec<(String, String)>,
}

/// Estado de la ventana de propiedades del proyecto (spec 083).
struct ProjectPropertiesState {
    props: crate::properties::ProjectProperties,
    selected_page: &'static str,
    search: String,
    save_error: Option<String>,
}

impl ProjectPropertiesState {
    fn new(props: crate::properties::ProjectProperties) -> Self {
        Self {
            props,
            selected_page: crate::properties::DEFAULT_PAGE,
            search: String::new(),
            save_error: None,
        }
    }
}

/// Solicitud de sobrescritura al agregar un archivo/carpeta existente
/// (spec 076, FR-005): se confirma antes de tocar el disco.
struct OverwriteRequest {
    src: PathBuf,
    dst: PathBuf,
    is_dir: bool,
}

struct Workspace {
    open_path: PathBuf,
    root: PathBuf,
    solution: Option<SolutionInfo>,
    tree: Vec<ExplorerNode>,
    vulnerable: Vec<VulnerablePackage>,
    has_packages: bool,
    audit_done: bool,
    audit_running: bool,
    git_is_repo: bool,
    git_branch: Option<String>,
    git_dirty: bool,
    git_status_lines: Vec<String>,
}

struct ProjectCreateChain {
    request: CreateProjectRequest,
    project_dir: PathBuf,
    solution_dir: PathBuf,
    project_file: PathBuf,
    solution_file: Option<PathBuf>,
    stage: u8,
    job: Option<u64>,
    /// Si es `true`, al terminar se abre una segunda instancia con el proyecto
    /// nuevo y no se toca el proyecto que el usuario tiene abierto.
    open_in_new_instance: bool,
}

struct CloneChain {
    request: CloneRepoRequest,
    job: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UiAction {
    NewProject,
    OpenFolder,
    OpenSolution,
    OpenFile,
    CloneRepo,
    NextTab,
    PrevTab,
    Save,
    SaveAs,
    SaveAll,
    CloseTab,
    CloseSolution,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    Find,
    Replace,
    FindNext,
    FindPrevious,
    GoToLine,
    GoToDefinition,
    FindReferences,
    FormatDocument,
    CleanupDocument,
    CodeActions,
    RenameSymbol,
    PeekDefinition,
    CallHierarchy,
    FoldAll,
    UnfoldAll,
    ToggleComment,
    DuplicateLine,
    DeleteLine,
    FocusExplorer,
    ToggleErrors,
    ToggleOutput,
    ClearOutput,
    Build,
    Publish,
    Rebuild,
    Clean,
    Run,
    Test,
    Stop,
    DebugStart,
    DebugContinue,
    DebugStepOver,
    DebugStepInto,
    DebugStepOut,
    DebugStopAll,
    ToggleBreakpoint,
    ClearAllBreakpoints,
    HotReload,
    OpenNuGet,
    RestorePackages,
    AuditPackages,
    OutdatedPackages,
    OpenEmulator,
    InstallMaui,
    OpenGit,
    GitInit,
    GitAdd,
    GitCommit,
    GitPull,
    GitPush,
    OpenStartWindow,
    InstallAndroidTools,
    RequestCompletion,
    ShowAbout,
    ShowShortcuts,
    CheckUpdates,
    ThemeDark,
    ThemeLight,
}

enum Pending {
    Initialize,
    OpenWorkspace { root: PathBuf },
    DidOpen { path: PathBuf },
    Completion { seq: u64, explicit: bool },
    Definition {
        path: PathBuf,
        line: usize,
        character: usize,
    },
    CodeLens {
        path: PathBuf,
        version: u64,
    },
    References {
        path: PathBuf,
        seq: u64,
        declaration_line: usize,
        anchor: Pos2,
    },
    Format { path: PathBuf },
    Cleanup { path: PathBuf },
    CodeActions { line: usize },
    PrepareRename { path: PathBuf, line: usize, character: usize },
    RenameSymbol,
    PeekDefinition,
    IncomingCalls,
    OutgoingCalls,
    UnusedImports {
        path: PathBuf,
        version: u64,
    },
}

/// Estado del diálogo de renombrar símbolo con Roslyn (spec 078, FR-003).
struct RenameSymbolState {
    path: PathBuf,
    line: usize,
    character: usize,
    name: String,
    error: Option<String>,
    select_pending: bool,
}

/// Estado del panel incrustado Peek Definition (spec 078, FR-006).
struct PeekState {
    title: String,
    path: PathBuf,
    line: usize,
    first_line: usize,
    lines: Vec<String>,
    highlight: Option<HighlightState>,
}

/// Estado del panel de jerarquía de llamadas (spec 078, FR-007).
#[derive(Default)]
struct CallHierarchyState {
    symbol: Option<String>,
    incoming: Vec<vcs_csharp::CallHierarchyItem>,
    outgoing: Vec<vcs_csharp::CallHierarchyItem>,
    show_outgoing: bool,
    reason: Option<String>,
}

struct CompletionState {
    items: Vec<CompletionItem>,
    /// Index into the *filtered* list.
    selected: usize,
    #[allow(dead_code)]
    explicit: bool,
    #[allow(dead_code)]
    seq: u64,
}

// ---------------------------------------------------------------------- App

/// Estado visual naranja de ejecución o depuración (spec 080, FR-003).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RunIndicator {
    #[default]
    Idle,
    Running,
    Debugging,
}

/// Decide el modo naranja a partir de la sesión de depuración y del trabajo
/// `Run` activo; la depuración tiene prioridad (spec 080, FR-003).
pub fn run_indicator_state(debugging: bool, run_active: bool) -> RunIndicator {
    if debugging {
        RunIndicator::Debugging
    } else if run_active {
        RunIndicator::Running
    } else {
        RunIndicator::Idle
    }
}

pub struct App {
    view: View,
    last_view: View,
    launch: LaunchState,
    recents: Recents,
    /// App icon texture shown in the launch window header.
    launch_logo: Option<egui::TextureHandle>,
    app_icon: Option<egui::TextureHandle>,
    /// Icono del estado vacío del editor (cuadro negro con cintas grises).
    empty_logo: Option<egui::TextureHandle>,
    started: Instant,
    initial_path: Option<PathBuf>,
    /// La ventana ya se centró en la pantalla en este arranque.
    center_done: bool,

    sidecar: Option<Sidecar>,
    sidecar_status: String,
    pending: HashMap<u64, Pending>,
    workspace: Option<Workspace>,
    workspace_loaded: bool,
    workspace_loading: bool,
    /// El proyecto se abrió antes de terminar la comprobación de .NET y hay que
    /// iniciar el sidecar en cuanto esté disponible.
    sidecar_start_pending: bool,
    docs: Vec<Document>,
    active: Option<usize>,
    /// Ruta normalizada de la pestaña de vista previa (siempre la última).
    preview: Option<PathBuf>,
    synced: HashSet<String>,
    diagnostics: HashMap<String, Vec<Diagnostic>>,
    /// Lentes de referencias por archivo (clave `path_key`).
    lenses: HashMap<String, Vec<CodeLens>>,
    /// Última versión pedida por archivo para descartar respuestas viejas.
    lens_latest: HashMap<String, u64>,
    lens_refresh_at: Option<Instant>,
    lens_logged: HashSet<String>,
    /// Directivas `using` sin usar por archivo (spec 082).
    unused_imports: HashMap<String, Vec<vcs_csharp::UnusedImport>>,
    /// Última versión pedida por archivo para descartar respuestas viejas.
    unused_latest: HashMap<String, u64>,
    unused_refresh_at: Option<Instant>,
    references: Option<ReferencesState>,
    references_seq: u64,
    editor_line_bottom: Option<Pos2>,
    editor_rect: Option<Rect>,
    completion: Option<CompletionState>,
    completion_seq: u64,
    highlighter: Highlighter,
    highlight: HighlightState,
    highlight_key: Option<(String, u64)>,

    status: String,
    /// Instante en que un aviso transitorio de `status` deja de verse
    /// (la barra solo muestra el mensaje mientras hay trabajo o dentro
    /// de esta ventana; spec 076, FR-005/FR-006).
    status_until: Option<std::time::Instant>,
    logs: Vec<LogLine>,
    bottom_tab: BottomTab,
    bottom_visible: bool,
    output_filter: Option<LogSource>,
    explorer: ExplorerState,
    chat: ChatState,
    scroll_to_cursor: bool,
    dialog: Dialog,
    dialog_focus: bool,
    pending_confirm: Option<ConfirmKind>,
    // Menú contextual de solución/proyecto (spec 076)
    rename: Option<RenameState>,
    properties: Option<PropertiesInfo>,
    project_properties: Option<ProjectPropertiesState>,
    overwrite: Option<OverwriteRequest>,
    // Depuración con DAP y Hot Reload (spec 077)
    breakpoints: std::collections::BTreeMap<PathBuf, std::collections::BTreeSet<usize>>,
    debugger: Option<crate::debugger::DebuggerSession>,
    debug_watches: Vec<String>,
    debug_watch_input: String,
    debug_build_pending: Option<ProjectInfo>,
    debug_hover_expr: Option<String>,
    debug_open_frame: Option<(PathBuf, usize)>,
    // Productividad Roslyn y plegado (spec 078)
    code_actions_menu: Option<(usize, Vec<vcs_csharp::CodeAction>)>,
    rename_symbol: Option<RenameSymbolState>,
    peek: Option<PeekState>,
    call_hierarchy: CallHierarchyState,
    call_hierarchy_anchor: Option<(PathBuf, usize, usize)>,
    call_hierarchy_refresh_at: Option<Instant>,
    folds_cache: std::collections::HashMap<String, (u64, Vec<editor::FoldRange>)>,
    folded_ranges: std::collections::HashMap<String, std::collections::BTreeSet<(usize, usize)>>,

    // NuGet dialog
    nuget_tab: u8,
    // Emulator dialog
    emulator_name: String,
    emulator_image: String,
    emulator_sdk: Option<PathBuf>,
    avds: Vec<String>,
    avd_list_job: Option<u64>,
    avd_buffer: String,
    // Git dialog
    git_commit_message: String,
    git_status_buffer: String,
    quick_search: String,
    // Buscador flotante / Ir a línea
    find: FindWidget,
    find_rx: Option<std::sync::mpsc::Receiver<find::SolutionSearchOutcome>>,
    find_search_key: Option<(String, FindOptions)>,
    goto_query: String,
    chord_prefix: Option<Instant>,

    // Runner / jobs
    runner: Runner,
    config: String,
    build_project: Option<PathBuf>,
    startup_project: Option<PathBuf>,
    build_then_run: bool,
    /// Apertura pendiente del navegador para una ejecución web (spec 074).
    run_browser: Option<run::RunBrowser>,
    build_diags: Vec<BuildDiagnostic>,
    audit_job: Option<u64>,
    audit_buffer: String,
    refresh_after_audit: bool,
    project_chain: Option<ProjectCreateChain>,
    clone_chain: Option<CloneChain>,
    // Actualizaciones desde la rama main de GitHub.
    update_state: UpdateState,
    update_available: Option<UpdateManifest>,
    update_check_job: Option<u64>,
    update_check_buffer: String,
    update_check_manual: bool,
    update_check_stage: u8,
    update_check_next: Instant,
    window_focused: bool,
    update_fetch_job: Option<u64>,
    update_fetch_buffer: String,
    update_fetch_stage: u8,
    update_confirm: bool,
    update_restart_ready: bool,
    updating: bool,
    update_download_progress: f32,
    update_install_progress: f32,
    update_error: Option<String>,
    // Comprobación de .NET para Roslyn/depuración/pruebas.
    dotnet_status: DotnetStatus,
    dotnet_check_job: Option<std::thread::JoinHandle<DotnetStatus>>,
    // Tema y publicación (spec 079).
    theme: theme::Theme,
    /// Modo naranja de ejecución o depuración (spec 080).
    run_indicator: RunIndicator,
    publish_project_dir: Option<PathBuf>,
    publish_buffer: String,
    publish_output: Option<PathBuf>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_path: Option<PathBuf>) -> Self {
        let settings = load_settings();
        let initial_theme = theme::theme_from_str(&settings.theme);
        theme::set_theme(initial_theme);
        theme::configure(&cc.egui_ctx);
        let recents = Recents::load();
        let load_texture = |name: &str, png: &[u8]| {
            eframe::icon_data::from_png_bytes(png).ok().map(|data| {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [data.width as usize, data.height as usize],
                    &data.rgba,
                );
                cc.egui_ctx.load_texture(
                    name,
                    image,
                    egui::TextureOptions::LINEAR,
                )
            })
        };
        let launch_logo = load_texture("vcs_launch_logo", crate::LAUNCH_LOGO_PNG);
        let app_icon = load_texture("vcs_app_icon", crate::APP_ICON_PNG);
        let empty_logo = load_texture("vcs_empty_logo", crate::EMPTY_LOGO_PNG);
        let mut app = Self {
            view: View::Launch,
            last_view: View::Launch,
            launch: LaunchState::default(),
            recents,
            launch_logo,
            app_icon,
            empty_logo,
            started: Instant::now(),
                        initial_path,
            center_done: false,

            sidecar: None,
            sidecar_status: "Roslyn: sin iniciar".into(),
            pending: HashMap::new(),
            workspace: None,
            workspace_loaded: false,
            workspace_loading: false,
            sidecar_start_pending: false,
            docs: Vec::new(),
            active: None,
            preview: None,
            synced: HashSet::new(),
            diagnostics: HashMap::new(),
            lenses: HashMap::new(),
            lens_latest: HashMap::new(),
            lens_refresh_at: None,
            lens_logged: HashSet::new(),
            unused_imports: HashMap::new(),
            unused_latest: HashMap::new(),
            unused_refresh_at: None,
            references: None,
            references_seq: 0,
            editor_line_bottom: None,
            editor_rect: None,
            completion: None,
            completion_seq: 0,
            highlighter: Highlighter::new(),
            highlight: HighlightState::default(),
            highlight_key: None,
            status: "Listo".into(),
            status_until: None,
            logs: vec![LogLine {
                source: LogSource::App,
                color: theme::current().text_dim,
                text: "Visual Code Sharp".into(),
            }],
            bottom_tab: BottomTab::Errors,
            bottom_visible: true,
            output_filter: None,
            explorer: ExplorerState::default(),
            chat: ChatState::default(),
            scroll_to_cursor: false,
            dialog: Dialog::None,
            dialog_focus: false,
            pending_confirm: None,
            rename: None,
            properties: None,
            project_properties: None,
            overwrite: None,
            breakpoints: std::collections::BTreeMap::new(),
            debugger: None,
            debug_watches: Vec::new(),
            debug_watch_input: String::new(),
            debug_build_pending: None,
            debug_hover_expr: None,
            debug_open_frame: None,
            code_actions_menu: None,
            rename_symbol: None,
            peek: None,
            call_hierarchy: CallHierarchyState::default(),
            call_hierarchy_anchor: None,
            call_hierarchy_refresh_at: None,
            folds_cache: std::collections::HashMap::new(),
            folded_ranges: std::collections::HashMap::new(),
            nuget_tab: 0,
            emulator_name: "Pixel_API_35".into(),
            emulator_image: "system-images;android-35;google_apis;x86_64".into(),
            emulator_sdk: find_android_sdk(),
            avds: Vec::new(),
            avd_list_job: None,
            avd_buffer: String::new(),
            git_commit_message: String::new(),
            git_status_buffer: String::new(),
            quick_search: String::new(),
            find: FindWidget::default(),
            find_rx: None,
            find_search_key: None,
            goto_query: String::new(),
            chord_prefix: None,
            runner: Runner::new(cc.egui_ctx.clone()),
            config: "Debug".into(),
            build_project: None,
            startup_project: None,
            build_then_run: false,
            run_browser: None,
            build_diags: Vec::new(),
            audit_job: None,
            audit_buffer: String::new(),
            refresh_after_audit: false,
            project_chain: None,
            clone_chain: None,
            update_state: UpdateState::load(),
            update_available: None,
            update_check_job: None,
            update_check_buffer: String::new(),
            update_check_manual: false,
            update_check_stage: 0,
            update_check_next: Instant::now() + UPDATE_CHECK_INTERVAL,
            window_focused: true,
            update_fetch_job: None,
            update_fetch_buffer: String::new(),
            update_fetch_stage: 0,
            update_confirm: false,
            update_restart_ready: false,
            updating: false,
            update_download_progress: 0.0,
            update_install_progress: 0.0,
            update_error: None,
            dotnet_status: DotnetStatus::Checking,
            dotnet_check_job: None,
            theme: initial_theme,
            run_indicator: RunIndicator::Idle,
            publish_project_dir: None,
            publish_buffer: String::new(),
            publish_output: None,
        };
        app.start_update_check(&cc.egui_ctx, false);
        app.start_dotnet_check(&cc.egui_ctx);
        app
    }

    /// Resizes the window to the default size of the new view after a view change.
    fn apply_view_window_size(&mut self, ctx: &egui::Context) {
        if self.last_view == self.view {
            return;
        }
        self.last_view = self.view;
        if ctx.input(|input| input.viewport().maximized.unwrap_or(false)) {
            return;
        }
        let size = match self.view {
            View::Launch | View::Update => LAUNCH_WINDOW_SIZE,
            View::Ide => IDE_WINDOW_SIZE,
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
            size[0], size[1],
        )));
    }

    /// Centra la primera pantalla del programa en la pantalla al arrancar,
    /// una sola vez. Espera a que el tamaño solicitado se aplique (por ejemplo
    /// al abrir un archivo directamente en el IDE) antes de mover la ventana.
    fn center_initial_window(&mut self, ctx: &egui::Context) {
        if self.center_done {
            return;
        }
        if ctx.input(|input| input.viewport().maximized.unwrap_or(false)) {
            self.center_done = true;
            return;
        }
        let target = match self.view {
            View::Launch | View::Update => LAUNCH_WINDOW_SIZE,
            View::Ide => IDE_WINDOW_SIZE,
        };
        let inner = ctx.input(|input| input.viewport().inner_rect.map(|r| r.size()));
        let size_ready = inner
            .map(|s| (s.x - target[0]).abs() <= 2.0 && (s.y - target[1]).abs() <= 2.0)
            .unwrap_or(false);
        let elapsed = self.started.elapsed();
        if size_ready || elapsed > std::time::Duration::from_millis(700) {
            if let Some(cmd) = egui::ViewportCommand::center_on_screen(ctx) {
                ctx.send_viewport_cmd(cmd);
                self.center_done = true;
            } else if elapsed > std::time::Duration::from_secs(2) {
                self.center_done = true;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(30));
            }
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        }
    }

    // ------------------------------------------------------------------ actualizaciones (main)

    fn start_dotnet_check(&mut self, ctx: &egui::Context) {
        if self.dotnet_check_job.is_some() {
            return;
        }
        self.dotnet_status = DotnetStatus::Checking;
        let repaint = ctx.clone();
        self.dotnet_check_job = Some(std::thread::spawn(move || {
            let status = vcs_csharp::detect_dotnet();
            repaint.request_repaint();
            status
        }));
    }

    fn poll_dotnet_check(&mut self, ctx: &egui::Context) {
        let done = self
            .dotnet_check_job
            .as_ref()
            .map(|job| job.is_finished())
            .unwrap_or(false);
        if !done {
            return;
        }
        if let Some(job) = self.dotnet_check_job.take() {
            if let Ok(status) = job.join() {
                match &status {
                    DotnetStatus::Available { path, version } => {
                        self.sidecar_status = format!("Roslyn: .NET {version} disponible");
                        self.log(
                            LogSource::Roslyn,
                            theme::current().text_dim,
                            format!("Se encontró .NET {version} en {path}."),
                        );
                    }
                    DotnetStatus::Missing { reason } => {
                        self.sidecar_status = "Roslyn: falta .NET 10".into();
                        self.log(LogSource::Roslyn, theme::current().warning, reason.clone());
                    }
                    DotnetStatus::Checking => {}
                }
                self.dotnet_status = status;
                if self.sidecar_start_pending
                    && !matches!(self.dotnet_status, DotnetStatus::Checking)
                {
                    self.retry_sidecar_after_dotnet(ctx);
                }
            }
        }
    }

    /// Si un proyecto se abrió antes de terminar la comprobación de .NET,
    /// inicia el sidecar y vuelve a pedir la carga del espacio de trabajo.
    fn retry_sidecar_after_dotnet(&mut self, ctx: &egui::Context) {
        self.sidecar_start_pending = false;
        let Some((open_path, root)) = self
            .workspace
            .as_ref()
            .map(|ws| (ws.open_path.clone(), ws.root.clone()))
        else {
            return;
        };
        self.workspace_loading = true;
        self.ensure_sidecar(ctx);
        let Some(sidecar) = self.sidecar.as_mut() else {
            self.workspace_loading = false;
            return;
        };
        let id = sidecar.request(
            "workspace/open",
            json!({ "path": open_path.to_string_lossy() }),
        );
        self.pending.insert(id, Pending::OpenWorkspace { root });
        self.sidecar_status = "Roslyn: cargando solución...".into();
    }

    fn update_check_throttled(&self) -> bool {
        self.update_check_next.saturating_duration_since(Instant::now())
            > UPDATE_CHECK_INTERVAL.saturating_sub(UPDATE_CHECK_MIN_GAP)
    }

    fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
        let _ = ctx;
        if self.update_check_job.is_some() {
            return;
        }
        self.update_check_next = Instant::now() + UPDATE_CHECK_INTERVAL;
        let Some(platform) = updater::platform_key() else {
            if manual {
                self.log(
                    LogSource::App,
                    theme::current().warning,
                    "Este sistema operativo no tiene paquetes de actualización disponibles",
                );
                self.set_status("Actualizaciones no disponibles en este sistema");
            }
            return;
        };
        self.update_check_buffer.clear();
        self.update_check_manual = manual;
        self.update_check_stage = 1;
        if manual {
            self.log(
                LogSource::App,
                theme::current().text_dim,
                "Buscando actualizaciones en GitHub…",
            );
        }
        let check_dir = updater::updates_root().join("check");
        let _ = std::fs::remove_dir_all(&check_dir);
        if let Err(err) = std::fs::create_dir_all(&check_dir) {
            self.update_check_job = None;
            self.update_check_stage = 0;
            if manual {
                self.log(
                    LogSource::App,
                    theme::current().warning,
                    format!("No se pudo preparar la carpeta de comprobación: {err}"),
                );
                self.set_status("No se pudo comprobar si hay actualizaciones");
            }
            return;
        }
        let target = check_dir.join("manifest.json");
        let url = format!(
            "{}?v={}",
            updater::manifest_url(platform),
            updater::now_unix()
        );
        let args = vec![
            "-fsSL".to_string(),
            "-H".to_string(),
            "Cache-Control: no-cache".to_string(),
            "--max-time".to_string(),
            "15".to_string(),
            "-o".to_string(),
            target.to_string_lossy().to_string(),
            url,
        ];
        match self.runner.spawn(
            JobKind::UpdateCheck,
            "Comprobación de actualizaciones",
            Path::new("curl"),
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => {
                self.update_check_job = Some(id);
                if manual {
                    self.set_status("Comprobando actualizaciones…");
                }
            }
            Err(_) => self.spawn_update_check_git(),
        }
    }

    fn spawn_update_check_git(&mut self) {
        let Some(platform) = updater::platform_key() else {
            return;
        };
        self.update_check_buffer.clear();
        self.update_check_stage = 2;
        let repo = updater::updates_root().join("check").join("repo");
        if repo.exists() {
            let _ = std::fs::remove_dir_all(&repo);
        }
        let args = vec![
            "clone".to_string(),
            "--depth".to_string(),
            "1".to_string(),
            "--filter".to_string(),
            "blob:none".to_string(),
            "--sparse".to_string(),
            "--branch".to_string(),
            "main".to_string(),
            updater::REPO_URL.to_string(),
            repo.to_string_lossy().to_string(),
        ];
        match self.runner.spawn(
            JobKind::UpdateCheck,
            "Comprobación de actualizaciones",
            Path::new("git"),
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => self.update_check_job = Some(id),
            Err(err) => {
                self.update_check_job = None;
                self.update_check_stage = 0;
                let _ = platform;
                if self.update_check_manual {
                    self.log(
                        LogSource::App,
                        theme::current().warning,
                        format!("No se pudo comprobar si hay actualizaciones: {err}"),
                    );
                    self.set_status("No se pudo comprobar si hay actualizaciones");
                }
            }
        }
    }

    fn spawn_update_check_sparse(&mut self) {
        let Some(platform) = updater::platform_key() else {
            return;
        };
        self.update_check_stage = 3;
        let repo = updater::updates_root().join("check").join("repo");
        let args = vec![
            "-C".to_string(),
            repo.to_string_lossy().to_string(),
            "sparse-checkout".to_string(),
            "set".to_string(),
            format!("updates/{platform}"),
        ];
        match self.runner.spawn(
            JobKind::UpdateCheck,
            "Comprobación de actualizaciones",
            Path::new("git"),
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => self.update_check_job = Some(id),
            Err(err) => {
                self.update_check_job = None;
                self.update_check_stage = 0;
                if self.update_check_manual {
                    self.log(
                        LogSource::App,
                        theme::current().warning,
                        format!("No se pudo comprobar si hay actualizaciones: {err}"),
                    );
                    self.set_status("No se pudo comprobar si hay actualizaciones");
                }
            }
        }
    }

    fn manifest_from_disk(&self) -> Option<UpdateManifest> {
        let platform = updater::platform_key()?;
        let repo = updater::updates_root().join("check").join("repo");
        let git_manifest = repo
            .join("updates")
            .join(platform)
            .join("manifest.json");
        let curl_manifest = updater::updates_root().join("check").join("manifest.json");
        let path = if git_manifest.is_file() {
            git_manifest
        } else {
            curl_manifest
        };
        let text = std::fs::read_to_string(&path).ok()?;
        updater::parse_manifest(&text)
    }

    fn finish_update_check(&mut self, success: bool, cancelled: bool) {
        self.update_check_job = None;
        let _ = std::mem::take(&mut self.update_check_buffer);
        let manual = self.update_check_manual;
        let stage = self.update_check_stage;
        if cancelled {
            self.update_check_stage = 0;
            return;
        }
        match stage {
            1 => {
                if success {
                    if let Some(manifest) = self.manifest_from_disk() {
                        self.update_check_stage = 0;
                        self.apply_update_check(manifest, manual);
                        return;
                    }
                }
                // curl no respondió o el manifiesto no es válido: se usa Git.
                self.spawn_update_check_git();
                return;
            }
            2 => {
                if !success {
                    self.update_check_stage = 0;
                    if manual {
                        self.log(
                            LogSource::App,
                            theme::current().warning,
                            "No se pudo comprobar si hay actualizaciones en GitHub",
                        );
                        self.set_status("No se pudo comprobar si hay actualizaciones");
                    }
                    return;
                }
                self.spawn_update_check_sparse();
                return;
            }
            _ => {}
        }
        self.update_check_stage = 0;
        if success {
            if let Some(manifest) = self.manifest_from_disk() {
                self.apply_update_check(manifest, manual);
                return;
            }
        }
        if manual {
            self.log(
                LogSource::App,
                theme::current().warning,
                "No se pudo comprobar si hay actualizaciones en GitHub",
            );
            self.set_status("No se pudo comprobar si hay actualizaciones");
        }
    }

    fn apply_update_check(&mut self, manifest: UpdateManifest, manual: bool) {
        self.update_state.checked_at = Some(updater::now_unix());
        let installed = updater::installed_version();
        let available = updater::version_is_newer(installed, &manifest.version);
        self.update_state.save();
        if available {
            let size_text = manifest
                .size
                .map(|size| format!(" ({})", updater::format_size(size)))
                .unwrap_or_default();
            self.log(
                LogSource::App,
                theme::current().info,
                format!("Nueva versión disponible: v{}{}", manifest.version, size_text),
            );
            if manual {
                self.set_status(format!(
                    "Nueva versión disponible: v{}{}",
                    manifest.version, size_text
                ));
            }
            self.update_available = Some(manifest);
        } else {
            self.update_available = None;
            if manual {
                self.log(
                    LogSource::App,
                    theme::current().success,
                    format!("Ya tienes la última versión (v{installed})"),
                );
                self.set_status("Ya tienes la última versión");
            }
        }
    }

    fn fail_update(&mut self, message: &str) {
        self.updating = false;
        self.update_fetch_stage = 0;
        self.update_fetch_job = None;
        self.update_error = Some(message.to_string());
        self.log(LogSource::App, theme::current().error, message);
        self.set_status("No se pudo actualizar la aplicación");
    }

    /// Closes any open solution/project and opens the update screen.
    fn begin_update_install(&mut self) {
        if self.updating || self.update_available.is_none() {
            return;
        }
        if self.workspace.is_some() || !self.docs.is_empty() {
            self.close_workspace();
        }
        self.view = View::Update;
        self.update_error = None;
        self.update_restart_ready = false;
        self.update_download_progress = 0.0;
        self.update_install_progress = 0.0;
        self.start_update_install();
    }

    fn start_update_install(&mut self) {
        if self.updating {
            return;
        }
        let Some(manifest) = self.update_available.clone() else {
            return;
        };
        let Some(platform) = updater::platform_key() else {
            self.fail_update("Este sistema operativo no tiene paquetes de actualización disponibles.");
            return;
        };
        self.update_error = None;
        self.update_download_progress = 0.0;
        self.update_install_progress = 0.0;
        let dir = updater::update_version_dir(&manifest.version);
        if dir.exists() {
            if let Err(err) = std::fs::remove_dir_all(&dir) {
                self.fail_update(&format!(
                    "No se pudo limpiar la descarga anterior ({}): {err}",
                    dir.display()
                ));
                return;
            }
        }
        if let Err(err) = std::fs::create_dir_all(&dir) {
            self.fail_update(&format!("No se pudo crear {}: {err}", dir.display()));
            return;
        }
        self.updating = true;
        self.update_fetch_buffer.clear();
        self.update_fetch_stage = 1;
        self.show_output();
        let size_text = manifest
            .size
            .map(|size| format!(" ({})", updater::format_size(size)))
            .unwrap_or_default();
        self.log(
            LogSource::App,
            theme::current().text_dim,
            format!(
                "Descargando la versión {} de Visual Code Sharp{}…",
                manifest.version, size_text
            ),
        );
        let target = dir.join(&manifest.package);
        let args = vec![
            "-fsSL".to_string(),
            "--max-time".to_string(),
            "600".to_string(),
            "-o".to_string(),
            target.to_string_lossy().to_string(),
            updater::package_url(platform, &manifest.package),
        ];
        match self.runner.spawn(
            JobKind::UpdateFetch,
            "Descarga de la actualización",
            Path::new("curl"),
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => {
                self.update_fetch_job = Some(id);
                self.set_status("Descargando actualización…");
            }
            Err(_) => self.spawn_update_git_fallback(&dir),
        }
    }

    fn spawn_update_git_fallback(&mut self, dir: &Path) {
        let repo = dir.join("repo");
        if repo.exists() {
            let _ = std::fs::remove_dir_all(&repo);
        }
        self.log(
            LogSource::App,
            theme::current().text_dim,
            "Descargando el paquete de la actualización con Git…",
        );
        self.update_fetch_stage = 2;
        let args = vec![
            "clone".to_string(),
            "--depth".to_string(),
            "1".to_string(),
            "--filter".to_string(),
            "blob:none".to_string(),
            "--sparse".to_string(),
            "--branch".to_string(),
            "main".to_string(),
            updater::REPO_URL.to_string(),
            repo.to_string_lossy().to_string(),
        ];
        match self.runner.spawn(
            JobKind::UpdateFetch,
            "Descarga de la actualización",
            Path::new("git"),
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => self.update_fetch_job = Some(id),
            Err(err) => self.fail_update(&format!(
                "No se pudo descargar la actualización: {err}"
            )),
        }
    }

    fn finish_update_fetch(&mut self, success: bool, cancelled: bool) {
        self.update_fetch_job = None;
        let stage = self.update_fetch_stage;
        let _ = std::mem::take(&mut self.update_fetch_buffer);
        if cancelled {
            if let Some(manifest) = &self.update_available {
                let dir = updater::update_version_dir(&manifest.version);
                let _ = std::fs::remove_dir_all(&dir);
            }
            self.updating = false;
            self.update_fetch_stage = 0;
            self.update_download_progress = 0.0;
            self.update_install_progress = 0.0;
            self.update_error =
                Some("Actualización cancelada. Se conserva la versión actual.".to_string());
            self.log(
                LogSource::App,
                theme::current().warning,
                "Actualización cancelada. Se conserva la versión actual.",
            );
            self.set_status("Actualización cancelada");
            return;
        }
        let Some(manifest) = self.update_available.clone() else {
            self.updating = false;
            self.update_fetch_stage = 0;
            return;
        };
        let Some(platform) = updater::platform_key() else {
            self.fail_update("Este sistema operativo no tiene paquetes de actualización disponibles.");
            return;
        };
        let dir = updater::update_version_dir(&manifest.version);
        match stage {
            1 => {
                let archive = dir.join(&manifest.package);
                if !success {
                    let _ = std::fs::remove_file(&archive);
                    self.spawn_update_git_fallback(&dir);
                    return;
                }
                if let Err(err) =
                    updater::verify_package(&archive, &manifest.sha256, manifest.size)
                {
                    let _ = std::fs::remove_file(&archive);
                    self.fail_update(&format!(
                        "La verificación de integridad del paquete falló para la versión {}: {err}",
                        manifest.version
                    ));
                    return;
                }
                self.start_update_extract(&dir, &archive);
            }
            2 => {
                if !success {
                    self.fail_update(
                        "No se pudo descargar el paquete de la actualización.",
                    );
                    return;
                }
                self.update_fetch_stage = 3;
                        let repo = dir.join("repo");
                let args = vec![
                    "-C".to_string(),
                    repo.to_string_lossy().to_string(),
                    "sparse-checkout".to_string(),
                    "set".to_string(),
                    format!("updates/{platform}"),
                ];
                match self.runner.spawn(
                    JobKind::UpdateFetch,
                    "Descarga de la actualización",
                    Path::new("git"),
                    &args,
                    None,
                    None,
                    &[],
                ) {
                    Ok(id) => self.update_fetch_job = Some(id),
                    Err(err) => self.fail_update(&format!(
                        "No se pudo descargar la actualización: {err}"
                    )),
                }
            }
            3 => {
                if !success {
                    self.fail_update(
                        "No se pudo descargar el paquete de la actualización.",
                    );
                    return;
                }
                let archive = dir
                    .join("repo")
                    .join("updates")
                    .join(platform)
                    .join(&manifest.package);
                if let Err(err) =
                    updater::verify_package(&archive, &manifest.sha256, manifest.size)
                {
                    self.fail_update(&format!(
                        "La verificación de integridad del paquete falló para la versión {}: {err}",
                        manifest.version
                    ));
                    return;
                }
                self.start_update_extract(&dir, &archive);
            }
            4 => {
                self.update_fetch_stage = 0;
                if !success {
                    self.fail_update("No se pudo extraer la actualización.");
                    return;
                }
                let package_dir = dir.join("package");
                self.update_download_progress = 1.0;
                self.update_install_progress = self.update_install_progress.max(0.9);
                match updater::install_package(&package_dir) {
                    Ok(()) => {
                        self.updating = false;
                        self.update_download_progress = 1.0;
                        self.update_install_progress = 1.0;
                        self.update_error = None;
                        if !manifest.commit.is_empty() {
                            self.update_state.installed_commit = Some(manifest.commit.clone());
                        }
                        self.update_state.installed_version = Some(manifest.version.clone());
                        self.update_state.skipped_sha = None;
                        self.update_state.checked_at = Some(updater::now_unix());
                        self.update_state.save();
                        self.update_available = None;
                        self.update_restart_ready = true;
                        self.log(
                            LogSource::App,
                            theme::current().success,
                            format!(
                                "Versión {} instalada correctamente. Reinicia la aplicación para aplicar las nuevas funciones.",
                                manifest.version
                            ),
                        );
                        self.set_status(format!(
                            "Versión {} instalada. Reinicia la aplicación",
                            manifest.version
                        ));
                    }
                    Err(err) => self.fail_update(&format!(
                        "No se pudo instalar la actualización: {err}"
                    )),
                }
            }
            _ => {}
        }
    }

    fn start_update_extract(&mut self, dir: &Path, archive: &Path) {
        self.update_fetch_buffer.clear();
        self.update_download_progress = 1.0;
        self.update_install_progress = 0.0;
        let package_dir = dir.join("package");
        if package_dir.exists() {
            let _ = std::fs::remove_dir_all(&package_dir);
        }
        if let Err(err) = std::fs::create_dir_all(&package_dir) {
            self.fail_update(&format!(
                "No se pudo crear la carpeta de extracción ({}): {err}",
                package_dir.display()
            ));
            return;
        }
        self.log(
            LogSource::App,
            theme::current().text_dim,
            "Extrayendo e instalando el paquete de la actualización…",
        );
        self.update_fetch_stage = 4;
        let (program, args) = crate::platform::extract_command(archive, &package_dir);
        match self.runner.spawn(
            JobKind::UpdateFetch,
            "Instalación de la actualización",
            &program,
            &args,
            None,
            None,
            &[],
        ) {
            Ok(id) => {
                self.update_fetch_job = Some(id);
                self.set_status("Instalando actualización…");
            }
            Err(err) => {
                let message = format!("No se pudo extraer la actualización: {err}");
                self.fail_update(&message);
            }
        }
    }

    /// Bytes descargados y tamaño total del paquete actual, si el manifiesto
    /// incluye `size`.
    fn update_download_bytes(&self) -> Option<(u64, u64)> {
        let manifest = self.update_available.as_ref()?;
        let total = manifest.size?;
        let downloaded = updater::downloaded_bytes(&manifest.version, &manifest.package);
        Some((downloaded.min(total), total))
    }

    /// Estado de las dos barras de la pantalla de actualización: `None` indica
    /// avance indeterminado (sin porcentaje ni relleno simulado).
    fn update_progress(&self) -> (Option<f32>, Option<f32>) {
        let download = Some(self.update_download_progress.clamp(0.0, 1.0));
        let install = Some(self.update_install_progress.clamp(0.0, 1.0));
        if !self.updating {
            return (download, install);
        }
        match self.update_fetch_stage {
            1 => {
                let bytes = self
                    .update_download_bytes()
                    .and_then(|(done, total)| updater::download_progress(done, Some(total)));
                (bytes, Some(0.0))
            }
            // Alternativa Git: no hay un tamaño de archivo único.
            2 | 3 => (None, Some(0.0)),
            4 => (Some(1.0), None),
            _ => (download, install),
        }
    }

    /// Dedicated download/install screen shown while an update is running.
    fn show_update_screen(&mut self, ctx: &egui::Context) {
        if self.updating {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
        let (download, install) = self.update_progress();
        let download_bytes = self.update_download_bytes();
        let download_phase = self.update_fetch_stage;
        let subtitle = if let Some(err) = &self.update_error {
            err.clone()
        } else if let Some(check) = &self.update_available {
            match check.size {
                Some(size) => format!(
                    "Versión {} de Visual Code Sharp · {}",
                    check.version,
                    updater::format_size(size)
                ),
                None => format!("Versión {} de Visual Code Sharp", check.version),
            }
        } else {
            "Actualización de Visual Code Sharp".to_string()
        };
        let error = self.update_error.clone();
        let finished = self.update_restart_ready;
        let mut restart = false;
        let mut later = false;
        let mut back = false;
        let mut cancel = false;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::current().launch_bg)
                    .inner_margin(egui::Margin::symmetric(40, 26)),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(20.0);
                    ui.label(
                        RichText::new("Actualizando Visual Code Sharp")
                            .font(theme::semibold(24.0))
                            .color(theme::current().launch_text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&subtitle)
                            .size(11.5)
                            .color(if error.is_some() {
                                theme::current().error
                            } else {
                                theme::current().launch_dim
                            }),
                    );
                    ui.add_space(30.0);
                    let bar_w = 520.0f32.min(ui.available_width().max(260.0));
                    ui.allocate_ui_with_layout(
                        Vec2::new(bar_w, 190.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.set_width(bar_w);
                            ui.label(
                                RichText::new("Descargando actualización")
                                    .font(theme::semibold(13.0))
                                    .color(theme::current().launch_text),
                            );
                            ui.add_space(6.0);
                            progress_bar(ui, download, theme::current().launch_accent);
                            ui.add_space(4.0);
                            let download_text = if download == Some(1.0) {
                                if finished || download_phase == 4 {
                                    "Descarga completada".to_string()
                                } else {
                                    "Descarga completada. Verificando integridad…".to_string()
                                }
                            } else if download_phase == 1 {
                                match download_bytes {
                                    Some((done, total)) if total > 0 => format!(
                                        "Descargando… {} de {} ({:.0} %)",
                                        updater::format_size(done),
                                        updater::format_size(total),
                                        download.unwrap_or(0.0) * 100.0
                                    ),
                                    _ => {
                                        let done = self
                                            .update_available
                                            .as_ref()
                                            .map(|manifest| {
                                                updater::downloaded_bytes(
                                                    &manifest.version,
                                                    &manifest.package,
                                                )
                                            })
                                            .unwrap_or(0);
                                        format!("Descargando… {}", updater::format_size(done))
                                    }
                                }
                            } else if download_phase == 2 || download_phase == 3 {
                                "Descargando el paquete con Git…".to_string()
                            } else {
                                "Descargando el paquete de la actualización…".to_string()
                            };
                            ui.label(
                                RichText::new(download_text)
                                    .size(11.0)
                                    .color(theme::current().launch_dim),
                            );
                            ui.add_space(22.0);
                            ui.label(
                                RichText::new("Instalando actualización")
                                    .font(theme::semibold(13.0))
                                    .color(theme::current().launch_text),
                            );
                            ui.add_space(6.0);
                            progress_bar(ui, install, theme::current().success);
                            ui.add_space(4.0);
                            let install_text = if finished {
                                "Instalación completada".to_string()
                            } else if download_phase == 4 {
                                "Extrayendo e instalando los archivos nuevos…".to_string()
                            } else {
                                "Pendiente de la descarga".to_string()
                            };
                            ui.label(
                                RichText::new(install_text)
                                    .size(11.0)
                                    .color(theme::current().launch_dim),
                            );
                        },
                    );
                    ui.add_space(24.0);
                    if finished {
                        ui.label(
                            RichText::new(
                                "La nueva versión ya está instalada. Reinicia para aplicar las nuevas funciones.",
                            )
                            .size(12.0)
                            .color(theme::current().launch_text),
                        );
                        ui.add_space(12.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(248.0, 30.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Reiniciar ahora")
                                                .font(theme::semibold(12.0))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(theme::current().accent)
                                        .corner_radius(4.0)
                                        .min_size(Vec2::new(130.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    restart = true;
                                }
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("Más tarde")
                                                .size(12.0)
                                                .color(theme::current().launch_text),
                                        )
                                        .fill(theme::current().launch_panel)
                                        .corner_radius(4.0)
                                        .min_size(Vec2::new(110.0, 30.0)),
                                    )
                                    .clicked()
                                {
                                    later = true;
                                }
                            },
                        );
                    } else if error.is_some() {
                        ui.label(
                            RichText::new(
                                "La actualización no se pudo completar. Se conserva la versión actual.",
                            )
                            .size(12.0)
                            .color(theme::current().launch_text),
                        );
                        ui.add_space(12.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Volver al inicio")
                                        .font(theme::semibold(12.0))
                                        .color(Color32::WHITE),
                                )
                                .fill(theme::current().accent)
                                .corner_radius(4.0)
                                .min_size(Vec2::new(130.0, 30.0)),
                            )
                            .clicked()
                        {
                            back = true;
                        }
                    } else {
                        ui.label(
                            RichText::new(
                                "Los proyectos abiertos se cerraron durante la actualización. No cierres este programa.",
                            )
                            .size(11.0)
                            .color(theme::current().launch_dim),
                        );
                        ui.add_space(12.0);
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Cancelar actualización")
                                        .size(11.5)
                                        .color(theme::current().launch_text),
                                )
                                .fill(theme::current().launch_panel)
                                .corner_radius(4.0),
                            )
                            .clicked()
                        {
                            cancel = true;
                        }
                    }
                });
            });
        if restart {
            self.update_restart_ready = false;
            self.relaunch_new_version(ctx);
        } else if later {
            self.update_restart_ready = false;
            self.view = View::Launch;
            self.launch.focus_search();
        } else if back {
            self.update_error = None;
            self.updating = false;
            self.view = View::Launch;
            self.launch.focus_search();
        } else if cancel {
            if let Some(job) = self.update_fetch_job {
                self.runner.stop(job);
            }
        }
    }

    fn show_update_modals(&mut self, ctx: &egui::Context) {
        if self.view == View::Update || !self.update_confirm {
            return;
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.update_confirm = false;
            return;
        }
        let (message, size) = self
            .update_available
            .as_ref()
            .map(|manifest| {
                (
                    format!("versión {}.", manifest.version),
                    manifest.size.map(updater::format_size),
                )
            })
            .unwrap_or_else(|| (String::new(), None));
        let mut confirm = false;
        let mut cancel = false;
        let response = egui::Modal::new(egui::Id::new("vcs_update_confirm"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(500.0);
                ui.label(
                    RichText::new("Actualizar Visual Code Sharp")
                        .font(theme::semibold(15.0))
                        .color(theme::current().text_bright),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(match &size {
                        Some(size) => {
                            format!("Se descargará la {message} (paquete de {size}).")
                        }
                        None => format!("Se descargará la {message}"),
                    })
                    .size(12.5)
                    .color(theme::current().text),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "La app descargará el paquete de tu sistema, comprobará su integridad (SHA-256) e instalará los binarios nuevos. Tus soluciones recientes no se tocan.",
                    )
                    .size(11.0)
                    .color(theme::current().text_dim),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Actualizar").clicked() {
                            confirm = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if confirm {
            self.update_confirm = false;
            self.begin_update_install();
        } else if cancel || response.backdrop_response.clicked() {
            self.update_confirm = false;
        }
    }

    fn relaunch_new_version(&mut self, ctx: &egui::Context) {
        let Ok(exe) = std::env::current_exe() else {
            self.log(
                LogSource::App,
                theme::current().error,
                "No se pudo localizar el ejecutable para reiniciar la aplicación",
            );
            return;
        };
        match std::process::Command::new(&exe).spawn() {
            Ok(_) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(err) => {
                self.log(
                    LogSource::App,
                    theme::current().error,
                    format!("No se pudo reiniciar la aplicación: {err}"),
                );
                self.set_status("No se pudo reiniciar la aplicación");
            }
        }
    }

    // ------------------------------------------------------------------ chat con IA

    fn build_chat_context(&self) -> (String, String) {
        let mut context = String::new();
        if let Some(ws) = &self.workspace {
            context.push_str(&format!("Raíz del proyecto: {}\n", ws.root.display()));
            if let Some(sol) = &ws.solution {
                context.push_str(&format!("Solución: {}\n", sol.name));
                let projects: Vec<String> = sol
                    .projects
                    .iter()
                    .map(|p| format!("{} ({})", p.name, p.path.display()))
                    .collect();
                if !projects.is_empty() {
                    context.push_str(&format!("Proyectos: {}\n", projects.join(", ")));
                }
            }
        }
        if !self.docs.is_empty() {
            let names: Vec<String> = self
                .docs
                .iter()
                .map(|d| d.path.display().to_string())
                .collect();
            context.push_str(&format!("Archivos abiertos: {}\n", names.join(", ")));
        }
        if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
            let doc = &self.docs[idx];
            let text = doc.text();
            let mut shown: String = text.chars().take(14000).collect();
            if text.chars().count() > 14000 {
                shown.push_str("\n… (recortado)");
            }
            context.push_str(&format!(
                "Archivo activo: {}\n```\n{}\n```\n",
                doc.path.display(),
                shown
            ));
        }
        let mut diagnostics = String::new();
        let recent: Vec<String> = self
            .build_diags
            .iter()
            .rev()
            .take(40)
            .map(|d| {
                format!(
                    "{}: {} ({})",
                    d.severity.label(),
                    d.message,
                    d.path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "sin archivo".into())
                )
            })
            .collect();
        if !recent.is_empty() {
            diagnostics.push_str("Errores de compilación recientes:\n");
            for line in recent.iter().rev() {
                diagnostics.push_str(&format!("- {line}\n"));
            }
        }
        for list in self.diagnostics.values() {
            for d in list.iter().take(20) {
                diagnostics.push_str(&format!(
                    "- Roslyn [{}] {} (línea {}, columna {})\n",
                    if d.is_error() { "error" } else { "aviso" },
                    d.message,
                    d.line + 1,
                    d.col + 1
                ));
            }
        }
        (context, diagnostics)
    }

    fn send_chat(&mut self, ctx: &egui::Context) {
        if self.chat.busy {
            return;
        }
        let prompt = self.chat.input.trim().to_string();
        if prompt.is_empty() {
            return;
        }
        if !self.chat.config.is_configured() {
            self.chat.show_config = true;
            self.chat.messages.push(ChatMessage {
                role: ChatRole::Assistant,
                text: "Configura la URL, el modelo y la clave de API de la IA para poder usar el chat."
                    .into(),
            });
            return;
        }
        let Some(root) = self.workspace_root() else {
            self.chat.messages.push(ChatMessage {
                role: ChatRole::Assistant,
                text: "Abre una solución o una carpeta para que la IA pueda trabajar con tus archivos."
                    .into(),
            });
            return;
        };
        let context_limit = chat::effective_context_limit(&self.chat.config);
        let (prompt, clipped) = chat::limit_user_message(&prompt, context_limit);
        if clipped {
            self.chat.messages.push(ChatMessage {
                role: ChatRole::Assistant,
                text: "Tu mensaje era más largo que el límite de contexto; se envió recortado. Puedes ampliar el límite en Configuración o iniciar una nueva conversación.".into(),
            });
        }
        let (context, diagnostics) = self.build_chat_context();
        self.chat.memory_notice.clear();
        self.chat.messages.push(ChatMessage {
            role: ChatRole::User,
            text: prompt,
        });
        self.chat.input.clear();
        self.chat.busy = true;
        self.chat.status = "La IA está pensando…".into();
        let history = self.chat.messages.clone();
        let summary = self.chat.summary.clone();
        let job = chat::spawn_job(
            ctx,
            self.chat.config.clone(),
            chat::ChatRequest {
                root,
                context,
                diagnostics,
                history,
                summary,
                context_limit,
            },
        );
        self.chat.job = Some(job);
    }

    fn chat_memory_root(&self) -> Option<PathBuf> {
        self.workspace.as_ref().map(|ws| ws.root.clone())
    }

    fn load_chat_memory(&mut self) {
        let root = self.chat_memory_root();
        self.chat.proposals.clear();
        self.chat.confirm_new_chat = false;
        self.chat.memory_warned = false;
        if let Some(memory) = chat::load_memory(root.as_deref()) {
            self.chat.messages = memory.messages;
            self.chat.summary = memory.summary;
            self.chat.memory_notice = "Conversación recuperada".into();
        } else {
            self.chat.messages.clear();
            self.chat.summary.clear();
            self.chat.memory_notice.clear();
        }
    }

    fn save_chat_memory(&mut self) {
        if self.chat.messages.is_empty() && self.chat.summary.trim().is_empty() {
            return;
        }
        let root = self.chat_memory_root();
        let memory = chat::ChatMemory::new(self.chat.summary.clone(), self.chat.messages.clone());
        if let Err(err) = chat::save_memory(root.as_deref(), &memory) {
            if !self.chat.memory_warned {
                self.chat.memory_warned = true;
                self.chat.memory_notice =
                    format!("No se pudo guardar la memoria del chat: {err}");
            }
        }
    }

    fn new_chat_conversation(&mut self) {
        self.stop_chat();
        let root = self.chat_memory_root();
        chat::delete_memory(root.as_deref());
        self.chat.messages.clear();
        self.chat.proposals.clear();
        self.chat.summary.clear();
        self.chat.memory_notice.clear();
        self.chat.confirm_new_chat = false;
        self.chat.status = "Conversación nueva".into();
    }

    fn stop_chat(&mut self) {
        if let Some(job) = self.chat.job.take() {
            job.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        self.chat.busy = false;
        self.chat.status = "Solicitud cancelada".into();
        self.save_chat_memory();
    }

    fn poll_chat_events(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(job) = &self.chat.job {
            while let Ok(event) = job.rx.try_recv() {
                events.push(event);
            }
        }
        if events.is_empty() {
            if self.chat.busy {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
            return;
        }
        let mut done = false;
        let mut memory_changed = false;
        let mut created: Vec<PathBuf> = Vec::new();
        let mut tool_actions: Vec<chat::ChatToolAction> = Vec::new();
        for event in events {
            match event {
                chat::ChatEvent::Assistant(text) => {
                    self.chat.messages.push(ChatMessage {
                        role: ChatRole::Assistant,
                        text,
                    });
                }
                chat::ChatEvent::Proposal(proposal) => {
                    self.chat.proposals.push(proposal);
                }
                chat::ChatEvent::FileCreated(path) => {
                    created.push(path);
                }
                chat::ChatEvent::ToolNote(note) => {
                    self.chat.status = note;
                }
                chat::ChatEvent::Action(action) => tool_actions.push(action),
                chat::ChatEvent::Compacting => {
                    self.chat.status = "Comprimiendo el contexto…".into();
                }
                chat::ChatEvent::MemoryUpdated { summary, messages } => {
                    self.chat.summary = summary;
                    self.chat.messages = messages;
                    memory_changed = true;
                }
                chat::ChatEvent::Error(err) => {
                    self.chat.status.clear();
                    self.chat.messages.push(ChatMessage {
                        role: ChatRole::Assistant,
                        text: format!("No se pudo completar la solicitud: {err}"),
                    });
                }
                chat::ChatEvent::Done => done = true,
            }
        }
        if !created.is_empty() {
            self.refresh_workspace(ctx);
            for path in created {
                self.log(
                    LogSource::App,
                    theme::current().success,
                    format!("Chat: archivo creado {}", path.display()),
                );
                self.open_file(path, ctx);
            }
        }
        for action in tool_actions {
            match action {
                chat::ChatToolAction::Build => self.start_build(JobKind::Build, None, false),
                chat::ChatToolAction::Test => self.start_build(JobKind::Test, None, false),
            }
        }
        if memory_changed {
            self.save_chat_memory();
        }
        if done {
            self.chat.job = None;
            self.chat.busy = false;
            self.chat.status.clear();
            self.save_chat_memory();
        } else {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
        ctx.request_repaint();
    }

    fn apply_chat_proposal(&mut self, id: u64, ctx: &egui::Context) {
        let Some(pos) = self.chat.proposals.iter().position(|p| p.id == id) else {
            return;
        };
        let proposal = self.chat.proposals[pos].clone();
        let key = solution::path_key(&proposal.path);
        let apply_error = |app: &mut Self, message: String| {
            app.chat.messages.push(ChatMessage {
                role: ChatRole::Assistant,
                text: message,
            });
        };
        if let Some(idx) = self.docs.iter().position(|d| solution::path_key(&d.path) == key) {
            let text = self.docs[idx].text();
            let Some(byte_pos) = text.find(&proposal.old_text) else {
                apply_error(
                    self,
                    format!(
                        "No se pudo aplicar el cambio en {}: el texto original ya no está en el archivo.",
                        proposal.display_path
                    ),
                );
                return;
            };
            let start = text[..byte_pos].chars().count();
            let end = start + proposal.old_text.chars().count();
            // Un único paso de deshacer para toda la edición propuesta.
            self.docs[idx].replace_range(start, end, &proposal.new_text);
            if let Err(err) = self.docs[idx].save() {
                apply_error(
                    self,
                    format!("No se pudo guardar {}: {err}", proposal.display_path),
                );
                return;
            }
            self.highlight_key = None;
            self.send_document(proposal.path.clone());
        } else {
            let content = match std::fs::read_to_string(&proposal.path) {
                Ok(content) => content,
                Err(err) => {
                    apply_error(
                        self,
                        format!("No se pudo leer {}: {err}", proposal.display_path),
                    );
                    return;
                }
            };
            let Some(byte_pos) = content.find(&proposal.old_text) else {
                apply_error(
                    self,
                    format!(
                        "No se pudo aplicar el cambio en {}: el texto original ya no está en el archivo.",
                        proposal.display_path
                    ),
                );
                return;
            };
            let mut updated = String::with_capacity(content.len() + proposal.new_text.len());
            updated.push_str(&content[..byte_pos]);
            updated.push_str(&proposal.new_text);
            updated.push_str(&content[byte_pos + proposal.old_text.len()..]);
            if let Err(err) = std::fs::write(&proposal.path, updated) {
                apply_error(
                    self,
                    format!("No se pudo escribir {}: {err}", proposal.display_path),
                );
                return;
            }
        }
        self.chat.proposals.remove(pos);
        self.chat.messages.push(ChatMessage {
            role: ChatRole::Assistant,
            text: format!("Cambio aplicado en {}.", proposal.display_path),
        });
        self.log(
            LogSource::App,
            theme::current().success,
            format!("Chat: cambio aplicado en {}", proposal.display_path),
        );
        self.refresh_workspace(ctx);
        self.open_file(proposal.path, ctx);
    }

    // ------------------------------------------------------------------ logging / status

    fn log(&mut self, source: LogSource, color: Color32, message: impl Into<String>) {
        let line = format!(
            "[{:7.2}s] {}",
            self.started.elapsed().as_secs_f32(),
            message.into()
        );
        eprintln!("{line}");
        self.push_log(source, color, line);
    }

    fn push_log(&mut self, source: LogSource, color: Color32, text: String) {
        self.logs.push(LogLine {
            source,
            color,
            text,
        });
        if self.logs.len() > 4000 {
            let excess = self.logs.len() - 4000;
            self.logs.drain(0..excess);
        }
    }

    fn log_process_line(&mut self, source: LogSource, color: Color32, text: &str) {
        self.push_log(source, color, text.to_string());
    }

    fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }

    /// Anuncia un mensaje en la barra de estado unos segundos aunque no
    /// haya trabajos en segundo plano (sin él la barra siempre dice
    /// «Listo»). Usado por las acciones del menú contextual (spec 076).
    fn notify_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
        self.status_until =
            Some(std::time::Instant::now() + std::time::Duration::from_secs(5));
    }

    fn show_output(&mut self) {
        self.bottom_visible = true;
        self.bottom_tab = BottomTab::Output;
    }

    fn show_errors(&mut self) {
        self.bottom_visible = true;
        self.bottom_tab = BottomTab::Errors;
    }

    // ------------------------------------------------------------------ workspace helpers

    fn workspace_root(&self) -> Option<PathBuf> {
        self.workspace.as_ref().map(|ws| ws.root.clone())
    }

    fn package_target(&self) -> Option<PathBuf> {
        let ws = self.workspace.as_ref()?;
        let sol = ws.solution.as_ref()?;
        if let Some(path) = &sol.path {
            return Some(path.clone());
        }
        sol.projects.first().map(|p| p.path.clone())
    }

    fn project_for_name(&self, name: &str) -> Option<PathBuf> {
        let ws = self.workspace.as_ref()?;
        let sol = ws.solution.as_ref()?;
        sol.projects
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| p.path.clone())
    }

    fn startup_project_info(&self) -> Option<ProjectInfo> {
        let ws = self.workspace.as_ref()?;
        let sol = ws.solution.as_ref()?;
        if let Some(path) = &self.startup_project {
            if let Some(project) = sol.project_by_path(path) {
                return Some(project.clone());
            }
        }
        if let Some(project) = sol.startup_project() {
            return Some(project.clone());
        }
        if let Some(project) = sol.project_by_path(&ws.open_path) {
            return Some(project.clone());
        }
        None
    }

    fn rebuild_tree(&mut self) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        if let Some(sol) = &ws.solution {
            ws.tree = solution::build_solution_tree(sol);
        } else {
            ws.tree = solution::build_filesystem_tree(&ws.root);
        }
        let ids: HashSet<String> = ws
            .vulnerable
            .iter()
            .map(|pkg| pkg.id.to_lowercase())
            .collect();
        solution::apply_vulnerabilities(&mut ws.tree, &ids);
    }

    fn refresh_solution_metadata(&mut self) {
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        let discovered = SolutionInfo::discover(&ws.open_path);
        if let Some(sol) = discovered {
            ws.root = sol.root.clone();
            ws.has_packages = sol.projects.iter().any(|p| !p.packages.is_empty());
            ws.solution = Some(sol);
        }
        if let Some(sol) = &ws.solution {
            ws.tree = solution::build_solution_tree(sol);
        }
        let ids: HashSet<String> = ws
            .vulnerable
            .iter()
            .map(|pkg| pkg.id.to_lowercase())
            .collect();
        solution::apply_vulnerabilities(&mut ws.tree, &ids);
    }
}

// ---------------------------------------------------------------------- launch/workspace lifecycle

impl App {
    fn handle_launch_action(&mut self, action: LaunchAction, ctx: &egui::Context) {
        match action {
            LaunchAction::OpenRecent(path) => {
                if path.exists() {
                    self.open_from_path(path, ctx);
                } else {
                    self.log(
                        LogSource::App,
                        theme::current().error,
                        format!("La ruta reciente ya no existe: {}", path.display()),
                    );
                    self.view = View::Ide;
                    self.show_output();
                    self.set_status(format!("No se encontró {}", path.display()));
                }
            }
            LaunchAction::OpenProjectSolution => {
                if let Some(file) = rfd::FileDialog::new()
                    .set_title("Abrir solución o proyecto")
                    .add_filter("Solución o proyecto C#", &["sln", "slnx", "csproj"])
                    .pick_file()
                {
                    self.open_from_path(file, ctx);
                }
            }
            LaunchAction::OpenFolder | LaunchAction::OpenWorkspace => {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title("Abrir carpeta")
                    .pick_folder()
                {
                    self.open_from_path(folder, ctx);
                }
            }
            LaunchAction::CreateProject(request) => self.start_project_create(request, false),
            LaunchAction::CloneRepo(request) => self.start_clone(request),
            LaunchAction::ContinueWithoutCode => {
                self.view = View::Ide;
                self.set_status("Listo. Abre una carpeta o un archivo para empezar.");
            }
            LaunchAction::InstallMauiWorkload => {
                self.view = View::Ide;
                self.show_output();
                self.spawn_maui_workload();
            }
            LaunchAction::UpdateNow => {
                if !self.updating && self.update_available.is_some() {
                    self.update_confirm = true;
                }
            }
            LaunchAction::ToggleTheme => self.toggle_theme(ctx),
            LaunchAction::DownloadDotnet => {
                open_external_url("https://dotnet.microsoft.com/es-es/download/dotnet/10.0");
            }
            LaunchAction::RecheckDotnet => {
                self.start_dotnet_check(ctx);
            }
        }
    }

    fn open_from_path(&mut self, path: PathBuf, ctx: &egui::Context) {
        let path = solution::normalize(&path);
        if !path.exists() {
            self.log(
                LogSource::App,
                theme::current().error,
                format!("No se encontró la ruta: {}", path.display()),
            );
            self.view = View::Ide;
            self.show_output();
            self.set_status(format!("No se encontró {}", path.display()));
            return;
        }
        let ext = solution::extension(&path);
        if path.is_file() && !matches!(ext.as_str(), "sln" | "slnx" | "csproj") {
            if let Some(parent) = path.parent() {
                self.open_workspace(parent.to_path_buf(), ctx, Some(path));
            }
        } else {
            self.open_workspace(path, ctx, None);
        }
    }

    fn open_workspace(
        &mut self,
        path: PathBuf,
        ctx: &egui::Context,
        focus_file: Option<PathBuf>,
    ) {
        let path = solution::normalize(&path);
        if !path.exists() {
            self.log(
                LogSource::App,
                theme::current().error,
                format!("No se encontró la ruta: {}", path.display()),
            );
            self.set_status(format!("No se encontró {}", path.display()));
            return;
        }
        let solution = SolutionInfo::discover(&path);
        let root = if let Some(sol) = &solution {
            sol.root.clone()
        } else if path.is_dir() {
            path.clone()
        } else {
            path.parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| path.clone())
        };
        let tree = if let Some(sol) = &solution {
            solution::build_solution_tree(sol)
        } else {
            solution::build_filesystem_tree(&root)
        };
        let has_packages = solution
            .as_ref()
            .map(|sol| sol.projects.iter().any(|p| !p.packages.is_empty()))
            .unwrap_or(false);
        let startup = solution
            .as_ref()
            .and_then(|sol| sol.startup_project())
            .map(|p| p.path.clone());

        self.close_all_docs();
        self.diagnostics.clear();
        self.startup_project = startup;
        self.build_project = None;
        self.build_then_run = false;
        self.build_diags.clear();
        self.audit_job = None;
        self.audit_buffer.clear();
        self.refresh_after_audit = false;
        self.git_status_buffer.clear();
        self.pending_confirm = None;
        self.properties = None;
        self.project_properties = None;
        self.project_chain = None;
        self.clone_chain = None;
        self.view = View::Ide;

        let workspace = Workspace {
            open_path: path.clone(),
            root: root.clone(),
            solution,
            tree,
            vulnerable: Vec::new(),
            has_packages,
            audit_done: false,
            audit_running: false,
            git_is_repo: false,
            git_branch: None,
            git_dirty: false,
            git_status_lines: Vec::new(),
        };
        self.workspace = Some(workspace);
        self.load_chat_memory();
        if let Some(ws) = &self.workspace {
            self.explorer.reset_for(&ws.tree);
        }

        self.recents.add(
            &path,
            recents::display_name(&path),
            recents::kind_for_path(&path),
        );
        self.recents.save();
        self.log(
            LogSource::App,
            theme::current().text,
            format!("Abriendo espacio de trabajo: {}", path.display()),
        );
        let solution_log = self
            .workspace
            .as_ref()
            .and_then(|ws| ws.solution.as_ref())
            .filter(|sol| !sol.projects.is_empty())
            .map(|sol| {
                format!(
                    "Solución '{}' con {} proyecto(s): {}",
                    sol.name,
                    sol.projects.len(),
                    sol.projects
                        .iter()
                        .map(|p| p.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            });
        if let Some(message) = solution_log {
            self.log(LogSource::App, theme::current().text_dim, message);
        }
        self.set_status(format!("Abriendo {}…", recents::display_name(&path)));

        self.workspace_loaded = false;
        self.workspace_loading = true;
        self.ensure_sidecar(ctx);
        let sidecar_path = if path.is_file() && solution::extension(&path) == "cs" {
            path.parent().map(Path::to_path_buf).unwrap_or_else(|| path.clone())
        } else {
            path.clone()
        };
        let request = self.sidecar.as_mut().map(|sc| {
            sc.request(
                "workspace/open",
                json!({ "path": sidecar_path.to_string_lossy() }),
            )
        });
        if let Some(id) = request {
            self.pending.insert(id, Pending::OpenWorkspace { root: root.clone() });
            self.sidecar_status = "Roslyn: cargando solución...".into();
        } else {
            self.workspace_loading = false;
        }

        self.spawn_git_status(root.clone());
        if has_packages {
            self.spawn_audit();
        }

        if let Some(file) = focus_file {
            self.open_file(file, ctx);
        }
    }

    fn close_all_docs(&mut self) {
        self.docs.clear();
        self.active = None;
        self.preview = None;
        self.synced.clear();
        self.completion = None;
        self.completion_seq += 1;
        self.highlight_key = None;
        self.scroll_to_cursor = false;
    }

    fn close_workspace(&mut self) {
        if let Some(job) = self.chat.job.take() {
            job.cancel
                .store(true, std::sync::atomic::Ordering::SeqCst);
        }
        self.chat.busy = false;
        self.chat.messages.clear();
        self.chat.proposals.clear();
        self.chat.summary.clear();
        self.chat.memory_notice.clear();
        self.chat.confirm_new_chat = false;
        self.runner.stop_all();
        self.close_all_docs();
        self.diagnostics.clear();
        self.lenses.clear();
        self.lens_latest.clear();
        self.lens_refresh_at = None;
        self.unused_imports.clear();
        self.unused_latest.clear();
        self.unused_refresh_at = None;
        self.call_hierarchy_anchor = None;
        self.call_hierarchy_refresh_at = None;
        self.call_hierarchy = CallHierarchyState::default();
        self.peek = None;
        self.code_actions_menu = None;
        self.rename_symbol = None;
        self.references = None;
        self.references_seq += 1;
        self.workspace = None;
        self.workspace_loaded = false;
        self.workspace_loading = false;
        self.sidecar_start_pending = false;
        self.startup_project = None;
        self.build_project = None;
        self.build_diags.clear();
        self.build_then_run = false;
        self.publish_project_dir = None;
        self.publish_buffer.clear();
        self.publish_output = None;
        self.run_indicator = RunIndicator::Idle;
        self.audit_job = None;
        self.audit_buffer.clear();
        self.explorer = ExplorerState::default();
        self.properties = None;
        self.project_properties = None;
        self.dialog = Dialog::None;
        self.pending_confirm = None;
        self.view = View::Launch;
        self.set_status("Listo");
        self.launch.focus_search();
    }

    fn has_dirty_docs(&self) -> bool {
        self.docs.iter().any(|doc| doc.dirty)
    }

    // ------------------------------------------------------------------ sidecar

    fn ensure_sidecar(&mut self, ctx: &egui::Context) {
        if self.sidecar.is_some() {
            self.sidecar_start_pending = false;
            return;
        }
        if let DotnetStatus::Missing { reason } = &self.dotnet_status {
            self.sidecar_start_pending = false;
            let reason = reason.clone();
            self.sidecar_status = "Roslyn: falta .NET 10".into();
            self.set_status("Falta .NET 10: Roslyn, depuración y pruebas no disponibles.");
            self.log(LogSource::Roslyn, theme::current().warning, reason);
            self.show_output();
            return;
        }
        if matches!(self.dotnet_status, DotnetStatus::Checking) {
            self.sidecar_status = "Roslyn: comprobando .NET…".into();
            self.set_status("Comprobando .NET 10…");
            self.sidecar_start_pending = true;
            return;
        }
        let Some(dll) = vcs_csharp::locate_sidecar() else {
            self.sidecar_start_pending = false;
            self.sidecar_status = "Roslyn: sidecar no encontrado".into();
            self.log(
                LogSource::Roslyn,
                theme::current().warning,
                "No se encontró RoslynBridge.dll. Compila src-dotnet/RoslynBridge o define VCS_SIDECAR.",
            );
            return;
        };
        let (dotnet, root) = vcs_csharp::find_dotnet();
        let repaint_ctx = ctx.clone();
        match Sidecar::spawn(&dotnet, &dll, root.as_deref(), move || {
            repaint_ctx.request_repaint();
        }) {
            Ok(mut sidecar) => {
                self.sidecar_start_pending = false;
                let id = sidecar.request("initialize", json!({}));
                self.pending.insert(id, Pending::Initialize);
                self.sidecar_status = "Roslyn: iniciando...".into();
                self.log(
                    LogSource::Roslyn,
                    theme::current().text_dim,
                    format!(
                        "Sidecar iniciado: {} (dotnet: {})",
                        dll.display(),
                        dotnet.display()
                    ),
                );
                self.sidecar = Some(sidecar);
            }
            Err(err) => {
                self.sidecar_start_pending = false;
                self.sidecar_status = "Roslyn: error de arranque".into();
                self.log(
                    LogSource::Roslyn,
                    theme::current().error,
                    format!("No se pudo iniciar el sidecar: {err}"),
                );
            }
        }
    }

    fn send_document(&mut self, path: PathBuf) {
        if !self.workspace_loaded {
            return;
        }
        let key = solution::path_key(&path);
        let Some(idx) = self.docs.iter().position(|d| solution::path_key(&d.path) == key) else {
            return;
        };
        let was_synced = self.synced.contains(&key);
        let norm = solution::normalize(&self.docs[idx].path);
        let method = if was_synced {
            "textDocument/didChange"
        } else {
            "textDocument/didOpen"
        };
        let params = json!({
            "path": norm.to_string_lossy(),
            "text": self.docs[idx].text(),
        });
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(method, params);
        self.pending.insert(id, Pending::DidOpen { path });
        self.synced.insert(key);
        self.unused_refresh_at = Some(Instant::now() + Duration::from_millis(250));
        if method == "textDocument/didChange" {
            self.lens_refresh_at = Some(Instant::now() + Duration::from_millis(500));
            if self.call_hierarchy_anchor.is_some() {
                self.call_hierarchy_refresh_at =
                    Some(Instant::now() + Duration::from_millis(500));
            }
        }
    }

    fn send_document_for_active(&mut self) {
        if let Some(idx) = self.active {
            if let Some(doc) = self.docs.get(idx) {
                let path = doc.path.clone();
                self.send_document(path);
            }
        }
    }

    fn sync_open_documents(&mut self) {
        let paths: Vec<PathBuf> = self.docs.iter().map(|d| d.path.clone()).collect();
        for path in paths {
            self.send_document(path);
        }
    }

    // ------------------------------------------------------------------ documents & editor

    fn preview_index(&self) -> Option<usize> {
        let preview = self.preview.as_ref()?;
        let key = solution::path_key(preview);
        self.docs
            .iter()
            .position(|doc| solution::path_key(&doc.path) == key)
    }

    fn is_preview_doc(&self, idx: usize) -> bool {
        self.preview_index() == Some(idx)
    }

    /// Fija la pestaña `idx`. Si era la vista previa deja de ser reemplazable;
    /// con `to_front` se mueve al extremo izquierdo de la barra.
    fn pin_doc(&mut self, idx: usize, to_front: bool) -> usize {
        if idx >= self.docs.len() {
            return idx;
        }
        let was_preview = self.is_preview_doc(idx);
        if was_preview {
            self.preview = None;
        }
        if !was_preview || !to_front || idx == 0 {
            return idx;
        }
        let doc = self.docs.remove(idx);
        self.docs.insert(0, doc);
        self.active = tabs::active_after_move_to_front(self.active, idx);
        0
    }

    /// Elimina el documento `idx` manteniendo el estado de vista previa,
    /// `synced` y la pestaña activa coherentes.
    fn remove_doc(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        let removed = self.docs.remove(idx);
        let removed_key = solution::path_key(&removed.path);
        let was_preview = self
            .preview
            .as_ref()
            .map(|preview| solution::path_key(preview) == removed_key)
            .unwrap_or(false);
        if was_preview {
            self.preview = None;
        }
        self.synced.remove(&removed_key);
        self.active = tabs::active_after_remove(self.active, idx, self.docs.len());
    }

    fn reset_active_editor_state(&mut self) {
        self.highlight_key = None;
        self.completion = None;
        self.completion_seq += 1;
        self.references = None;
        self.references_seq += 1;
        self.scroll_to_cursor = true;
    }

    /// Si hay una vista previa con cambios sin guardar, la fija a la izquierda
    /// para no perder el contenido al abrir otro documento.
    fn pin_dirty_preview(&mut self) {
        if let Some(idx) = self.preview_index() {
            if self.docs[idx].dirty {
                self.pin_doc(idx, true);
            }
        }
    }

    /// Abre un archivo con clic simple del Explorador como vista previa a la
    /// derecha. Si ya está abierto, solo lo activa.
    fn open_preview(&mut self, path: PathBuf, ctx: &egui::Context) {
        let norm = solution::normalize(&path);
        let key = solution::path_key(&norm);
        if let Some(idx) = self
            .docs
            .iter()
            .position(|doc| solution::path_key(&doc.path) == key)
        {
            let idx = if self.is_preview_doc(idx) {
                idx
            } else {
                self.pin_dirty_preview();
                self.docs
                    .iter()
                    .position(|doc| solution::path_key(&doc.path) == key)
                    .unwrap_or(idx)
            };
            self.switch_to(idx);
            ctx.request_repaint();
            return;
        }
        match Document::open(&norm) {
            Ok(doc) => {
                if let Some(preview_idx) = self.preview_index() {
                    if self.docs[preview_idx].dirty {
                        self.pin_doc(preview_idx, true);
                    } else {
                        self.remove_doc(preview_idx);
                    }
                }
                self.log(
                    LogSource::App,
                    theme::current().text_dim,
                    format!("Abierto: {}", norm.display()),
                );
                self.docs.push(doc);
                let idx = self.docs.len() - 1;
                self.preview = Some(norm.clone());
                self.active = Some(idx);
                self.reset_active_editor_state();
                self.send_document(norm.clone());
                if let Some(ws) = &self.workspace {
                    self.explorer.reveal(&ws.tree, &norm);
                }
            }
            Err(err) => {
                self.log(
                    LogSource::App,
                    theme::current().error,
                    format!("No se pudo abrir {}: {err}", norm.display()),
                );
                self.set_status(format!("Error al abrir {}", norm.display()));
            }
        }
        ctx.request_repaint();
    }

    fn open_file(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.open_file_pinned(path, ctx, false);
    }

    /// Apertura fijada desde el Explorador: la pestaña queda en el extremo
    /// izquierdo de la barra.
    fn open_file_pinned_left(&mut self, path: PathBuf, ctx: &egui::Context) {
        self.open_file_pinned(path, ctx, true);
    }

    fn open_file_pinned(&mut self, path: PathBuf, ctx: &egui::Context, to_front: bool) {
        let norm = solution::normalize(&path);
        let key = solution::path_key(&norm);
        if let Some(idx) = self
            .docs
            .iter()
            .position(|doc| solution::path_key(&doc.path) == key)
        {
            let idx = if self.is_preview_doc(idx) {
                self.pin_doc(idx, to_front)
            } else {
                self.pin_dirty_preview();
                self.docs
                    .iter()
                    .position(|doc| solution::path_key(&doc.path) == key)
                    .unwrap_or(idx)
            };
            self.switch_to(idx);
            ctx.request_repaint();
            return;
        }
        match Document::open(&norm) {
            Ok(doc) => {
                self.pin_dirty_preview();
                self.log(
                    LogSource::App,
                    theme::current().text_dim,
                    format!("Abierto: {}", norm.display()),
                );
                let insert_at = tabs::pinned_insert_index(
                    self.docs.len(),
                    self.preview_index(),
                    to_front,
                );
                self.docs.insert(insert_at, doc);
                self.active = Some(insert_at);
                self.reset_active_editor_state();
                self.send_document(norm.clone());
                if let Some(ws) = &self.workspace {
                    self.explorer.reveal(&ws.tree, &norm);
                }
                ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
            }
            Err(err) => {
                self.log(
                    LogSource::App,
                    theme::current().error,
                    format!("No se pudo abrir {}: {err}", norm.display()),
                );
                self.set_status(format!("Error al abrir {}", norm.display()));
            }
        }
        ctx.request_repaint();
    }

    fn switch_to(&mut self, idx: usize) {
        if Some(idx) != self.active {
            self.active = Some(idx);
            self.references = None;
            self.references_seq += 1;
            self.completion = None;
            self.completion_seq += 1;
            self.highlight_key = None;
            self.scroll_to_cursor = true;
            if let Some(doc) = self.docs.get(idx) {
                let path = doc.path.clone();
                if let Some(ws) = &self.workspace {
                    self.explorer.reveal(&ws.tree, &path);
                }
            }
        }
    }

    fn close_tab_now(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        self.remove_doc(idx);
        self.completion = None;
        self.completion_seq += 1;
        self.highlight_key = None;
        if self.docs.is_empty() {
            self.set_status("Listo");
        }
    }

    fn request_close_tab(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        if self.docs[idx].dirty {
            self.pending_confirm = Some(ConfirmKind::CloseTab(idx));
        } else {
            self.close_tab_now(idx);
        }
    }

    fn save_active(&mut self) {
        let Some(idx) = self.active else {
            return;
        };
        let path = self.docs[idx].path.clone();
        match self.docs[idx].save() {
            Ok(()) => {
                let message = format!("Guardado: {}", path.display());
                self.log(LogSource::App, theme::current().text_dim, message);
                self.set_status(format!("Guardado {}", path.display()));
                if let Some(root) = self.workspace_root() {
                    self.spawn_git_status(root);
                }
            }
            Err(err) => {
                let message = format!("Error al guardar {}: {err}", path.display());
                self.log(LogSource::App, theme::current().error, message);
                self.set_status(format!("Error al guardar {}", path.display()));
            }
        }
    }

    fn save_all(&mut self) {
        for idx in 0..self.docs.len() {
            if self.docs[idx].dirty {
                let path = self.docs[idx].path.clone();
                match self.docs[idx].save() {
                    Ok(()) => {
                        let message = format!("Guardado: {}", path.display());
                        self.log(LogSource::App, theme::current().text_dim, message);
                    }
                    Err(err) => {
                        let message = format!("Error al guardar {}: {err}", path.display());
                        self.log(LogSource::App, theme::current().error, message);
                    }
                }
            }
        }
        self.set_status("Todos los archivos guardados");
        if let Some(root) = self.workspace_root() {
            self.spawn_git_status(root);
        }
    }

    fn save_as(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.active else {
            return;
        };
        let current = self.docs[idx].path.clone();
        let file_name = current
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Archivo.cs".into());
        let Some(target) = rfd::FileDialog::new()
            .set_title("Guardar como")
            .set_file_name(&file_name)
            .save_file()
        else {
            return;
        };
        let target = solution::normalize(&target);
        let text = self.docs[idx].text();
        let was_preview = self.is_preview_doc(idx);
        match std::fs::write(&target, &text) {
            Ok(()) => {
                let old_key = solution::path_key(&current);
                self.synced.remove(&old_key);
                self.docs[idx] = Document::from_text(&target, &text);
                if was_preview {
                    self.preview = Some(target.clone());
                }
                self.highlight_key = None;
                self.completion = None;
                self.completion_seq += 1;
                self.log(
                    LogSource::App,
                    theme::current().text,
                    format!("Guardado como: {}", target.display()),
                );
                self.set_status(format!("Guardado como {}", target.display()));
                self.send_document(target.clone());
                if let Some(ws) = &self.workspace {
                    self.explorer.reveal(&ws.tree, &target);
                }
                ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
            }
            Err(err) => {
                self.log(
                    LogSource::App,
                    theme::current().error,
                    format!("Error al guardar como {}: {err}", target.display()),
                );
            }
        }
    }

    fn history(&mut self, undo: bool) {
        let Some(idx) = self.active else {
            return;
        };
        let changed = if undo {
            self.docs[idx].undo()
        } else {
            self.docs[idx].redo()
        };
        if changed {
            self.highlight_key = None;
            self.completion = None;
            self.completion_seq += 1;
            self.send_document_for_active();
            self.set_status(if undo { "Deshacer" } else { "Rehacer" });
        }
    }

    fn edit_copy(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.active else { return };
        if let Some(text) = self.docs[idx].selected_text() {
            if !text.is_empty() {
                ctx.copy_text(text);
                self.set_status("Copiado al portapapeles");
            }
        }
    }

    fn edit_cut(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.active else { return };
        let Some((start, end)) = self.docs[idx].selection() else {
            return;
        };
        if let Some(text) = self.docs[idx].selected_text() {
            if !text.is_empty() {
                ctx.copy_text(text);
            }
        }
        self.docs[idx].replace_range(start, end, "");
        self.send_document_for_active();
        self.highlight_key = None;
        self.completion = None;
        self.completion_seq += 1;
    }

    fn edit_paste(&mut self, ctx: &egui::Context) {
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
    }

    fn edit_select_all(&mut self, ctx: &egui::Context) {
        let Some(idx) = self.active else { return };
        self.docs[idx].select_all();
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
    }

    fn edit_toggle_comment(&mut self) {
        let Some(idx) = self.active else { return };
        if self.docs[idx].toggle_comment_lines() {
            self.highlight_key = None;
            self.send_document_for_active();
        }
    }

    fn edit_duplicate_line(&mut self) {
        let Some(idx) = self.active else { return };
        if self.docs[idx].duplicate_lines() {
            self.highlight_key = None;
            self.send_document_for_active();
        }
    }

    fn edit_delete_line(&mut self) {
        let Some(idx) = self.active else { return };
        if self.docs[idx].delete_current_line() {
            self.highlight_key = None;
            self.send_document_for_active();
        }
    }

    // ------------------------------------------------------------------ find / goto

    fn open_dialog(&mut self, dialog: Dialog) {
        self.dialog = dialog;
        self.dialog_focus = true;
        self.chord_prefix = None;
        self.invalidate_completion();
    }

    fn open_find_widget(&mut self, focus_replace: bool, ctx: &egui::Context) {
        self.find.open_with(focus_replace);
        self.chord_prefix = None;
        self.invalidate_completion();
        self.find_rx = None;
        self.find_search_key = None;
        self.refresh_find(ctx, true);
        self.ensure_solution_search(ctx);
        ctx.request_repaint();
    }

    fn close_find_widget(&mut self, ctx: &egui::Context) {
        self.find.close();
        self.find_rx = None;
        self.find_search_key = None;
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
    }

    fn refresh_find(&mut self, ctx: &egui::Context, select: bool) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.find.matches.clear();
            self.find.current = None;
            return;
        };
        let key = solution::path_key(&self.docs[idx].path);
        let rev = self.docs[idx].revision;
        let sig = (
            key,
            rev,
            self.find.query.clone(),
            self.find.options,
            self.find.scope,
        );
        if self.find.last_sig.as_ref() == Some(&sig) {
            return;
        }
        self.find.last_sig = Some(sig);
        self.find.error = None;
        if self.find.query.is_empty() {
            self.find.matches.clear();
            self.find.current = None;
            return;
        }
        let text = self.docs[idx].text();
        match find::find_matches(&text, &self.find.query, &self.find.options) {
            Ok(matches) => {
                self.find.matches = matches;
                if self.find.scope == FindScope::Solution {
                    // En la solución solo se resaltan las del documento activo.
                    self.find.current = None;
                } else if !select
                    && self
                        .find
                        .current
                        .map(|i| i < self.find.matches.len())
                        .unwrap_or(false)
                {
                    // Se mantiene el índice actual si sigue vigente.
                } else {
                    let anchor = self.docs[idx]
                        .selection()
                        .map(|(start, _)| start)
                        .unwrap_or(self.docs[idx].cursor);
                    match find::pick_match_from(&self.find.matches, anchor, true) {
                        Some(i) => self.select_find_match(idx, i),
                        None => self.find.current = None,
                    }
                }
            }
            Err(message) => {
                self.find.matches.clear();
                self.find.current = None;
                self.find.error = Some(message);
            }
        }
        ctx.request_repaint();
    }

    fn select_find_match(&mut self, idx: usize, match_index: usize) {
        let Some(&(start, end)) = self.find.matches.get(match_index) else {
            return;
        };
        let doc = &mut self.docs[idx];
        let len = doc.len_chars();
        let start = start.min(len);
        let end = end.min(len).max(start);
        doc.set_cursor(start, false);
        if end > start {
            doc.set_cursor(end, true);
        }
        self.scroll_to_cursor = true;
        self.find.current = Some(match_index);
        let (line, col) = doc.char_to_line_col(start);
        self.set_status(format!("Coincidencia en L{}, C{}", line + 1, col + 1));
    }

    fn open_emulator_dialog(&mut self) {
        self.emulator_sdk = find_android_sdk();
        self.open_dialog(Dialog::Emulator);
        self.spawn_avd_list();
    }

    fn find_navigate(&mut self, ctx: &egui::Context, forward: bool) {
        if self.find.query.is_empty() {
            self.open_find_widget(false, ctx);
            return;
        }
        self.refresh_find(ctx, false);
        if let Some(err) = &self.find.error {
            self.set_status(err.clone());
            return;
        }
        if self.find.scope == FindScope::Solution {
            return;
        }
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        match find::next_index(self.find.current, self.find.matches.len(), forward) {
            Some(next) => {
                self.select_find_match(idx, next);
                self.completion = None;
                self.completion_seq += 1;
            }
            None => {
                let query = self.find.query.clone();
                self.set_status(format!("No se encontró «{query}»"));
            }
        }
    }

    /// Shared bookkeeping after a programmatic edit (replace / format):
    /// invalidate cached highlighting and completion, sync with Roslyn and
    /// request a repaint.
    fn after_document_edit(&mut self, ctx: &egui::Context) {
        self.highlight_key = None;
        self.invalidate_completion();
        self.send_document_for_active();
        self.scroll_to_cursor = true;
        ctx.request_repaint();
    }

    fn replace_next(&mut self, ctx: &egui::Context) {
        if self.find.scope != FindScope::Document {
            self.set_status("El reemplazo solo está disponible en el documento actual");
            return;
        }
        let query = self.find.query.clone();
        if query.is_empty() {
            self.find.error = Some("Escribe el texto que quieres buscar".into());
            self.set_status("Escribe el texto que quieres buscar");
            return;
        }
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        self.refresh_find(ctx, false);
        if let Some(err) = &self.find.error {
            self.set_status(err.clone());
            return;
        }
        let text = self.docs[idx].text();
        let replacement = self.find.replacement.clone();
        let options = self.find.options;
        let matches = match find::find_matches(&text, &query, &options) {
            Ok(m) => m,
            Err(msg) => {
                self.find.error = Some(msg.clone());
                self.set_status(msg);
                return;
            }
        };
        if matches.is_empty() {
            self.set_status(format!("No se encontró «{query}»"));
            return;
        }
        self.find.matches = matches;
        let selected = self.docs[idx]
            .selection()
            .filter(|range| self.find.matches.contains(range));
        let Some(range) = selected else {
            let anchor = self.docs[idx].cursor;
            if let Some(i) = find::pick_match_from(&self.find.matches, anchor, true) {
                self.select_find_match(idx, i);
                self.set_status(
                    "Coincidencia seleccionada. Pulsa Reemplazar para sustituirla.",
                );
            } else {
                self.set_status(format!("No se encontró «{query}»"));
            }
            return;
        };
        let (new_text, count) =
            match find::replace_in_text(&text, &query, &replacement, &options, Some(range)) {
                Ok(v) => v,
                Err(msg) => {
                    self.find.error = Some(msg.clone());
                    self.set_status(msg);
                    return;
                }
            };
        if count == 0 {
            return;
        }
        let delta = new_text.chars().count() as isize - text.chars().count() as isize;
        let after = ((range.1 as isize) + delta).max(0) as usize;
        let len = self.docs[idx].len_chars();
        self.docs[idx].replace_range(0, len, &new_text);
        let len = self.docs[idx].len_chars();
        self.docs[idx].set_cursor(after.min(len), false);
        self.after_document_edit(ctx);
        self.invalidate_completion();
        self.find.last_sig = None;
        self.refresh_find(ctx, true);
        self.set_status("Reemplazo realizado");
    }

    fn replace_all(&mut self, ctx: &egui::Context) {
        if self.find.scope != FindScope::Document {
            self.set_status("El reemplazo solo está disponible en el documento actual");
            return;
        }
        let query = self.find.query.clone();
        if query.is_empty() {
            self.find.error = Some("Escribe el texto que quieres buscar".into());
            self.set_status("Escribe el texto que quieres buscar");
            return;
        }
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        let text = self.docs[idx].text();
        let replacement = self.find.replacement.clone();
        let options = self.find.options;
        let (new_text, count) =
            match find::replace_in_text(&text, &query, &replacement, &options, None) {
                Ok(v) => v,
                Err(msg) => {
                    self.find.error = Some(msg.clone());
                    self.set_status(msg);
                    return;
                }
            };
        if count == 0 {
            self.find.notice = Some(format!("No se encontró «{query}»"));
            self.set_status(format!("No se encontró «{query}»"));
            return;
        }
        let len = self.docs[idx].len_chars();
        self.docs[idx].replace_range(0, len, &new_text);
        let len = self.docs[idx].len_chars();
        self.docs[idx].set_cursor(len, false);
        self.after_document_edit(ctx);
        self.invalidate_completion();
        let message = format!("{count} reemplazo(s) realizados");
        self.find.error = None;
        self.find.notice = Some(message.clone());
        self.find.last_sig = None;
        self.refresh_find(ctx, true);
        self.set_status(message);
    }

    fn ensure_solution_search(&mut self, ctx: &egui::Context) {
        if self.find.scope != FindScope::Solution {
            self.find.searching = false;
            return;
        }
        if self.find.query.is_empty() || self.find.error.is_some() {
            self.find.searching = false;
            self.find.results.clear();
            self.find.results_total = 0;
            self.find.results_truncated = false;
            return;
        }
        let Some(root) = self.workspace_root() else {
            return;
        };
        let key = (self.find.query.clone(), self.find.options);
        if self.find_search_key.as_ref() == Some(&key) {
            return;
        }
        self.find_search_key = Some(key);
        self.find.generation = self.find.generation.wrapping_add(1);
        let generation = self.find.generation;
        let query = self.find.query.clone();
        let options = self.find.options;
        let (tx, rx) = std::sync::mpsc::channel();
        self.find_rx = Some(rx);
        self.find.searching = true;
        self.find.results.clear();
        self.find.results_total = 0;
        self.find.results_truncated = false;
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let outcome = find::search_solution(&root, &query, &options, generation);
            let _ = tx.send(outcome);
            ctx.request_repaint();
        });
    }

    fn poll_find_results(&mut self) {
        let mut received = None;
        if let Some(rx) = &self.find_rx {
            while let Ok(outcome) = rx.try_recv() {
                received = Some(outcome);
            }
        }
        if let Some(outcome) = received {
            if outcome.generation == self.find.generation {
                self.find.results = outcome.files;
                self.find.results_total = outcome.total;
                self.find.results_truncated = outcome.truncated;
                self.find.searching = false;
            }
            self.find_rx = None;
        }
    }

    fn open_find_result(
        &mut self,
        ctx: &egui::Context,
        path: &Path,
        line: usize,
        col: usize,
        end_col: usize,
    ) {
        self.open_file(path.to_path_buf(), ctx);
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        let start = self.docs[idx].line_col_to_char(line, col);
        let end = self.docs[idx].line_col_to_char(line, end_col).max(start);
        self.docs[idx].set_cursor(start, false);
        if end > start {
            self.docs[idx].set_cursor(end, true);
        }
        self.scroll_to_cursor = true;
        self.highlight_key = None;
        self.invalidate_completion();
        let (l, c) = self.docs[idx].char_to_line_col(start);
        self.set_status(format!("Coincidencia en L{}, C{}", l + 1, c + 1));
        self.find.focus = FindFocus::Editor;
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
        ctx.request_repaint();
    }

    fn capture_find_keys(&mut self, ctx: &egui::Context) {
        let editor_id = egui::Id::new("vcs_code_editor");
        let focus_id = ctx.memory(|m| m.focused());
        let in_editor = focus_id == Some(editor_id);
        self.find.focus = if focus_id == Some(egui::Id::new("vcs_find_search")) {
            FindFocus::Search
        } else if focus_id == Some(egui::Id::new("vcs_find_replace")) {
            FindFocus::Replace
        } else if in_editor {
            FindFocus::Editor
        } else {
            self.find.focus
        };
        if !in_editor {
            return;
        }
        let mut typed = String::new();
        let mut backspace = 0usize;
        let mut delete = 0usize;
        let mut next = false;
        let mut previous = false;
        let mut close = false;
        ctx.input_mut(|input| {
            input.events.retain(|event| match event {
                egui::Event::Text(text) => {
                    let printable: String =
                        text.chars().filter(|c| !c.is_control()).collect();
                    typed.push_str(&printable);
                    false
                }
                egui::Event::Paste(text) => {
                    typed.push_str(&text.replace(['\n', '\r'], " "));
                    false
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.command && !modifiers.ctrl && !modifiers.alt => match key {
                    egui::Key::Escape => {
                        close = true;
                        false
                    }
                    egui::Key::Enter => {
                        if modifiers.shift {
                            previous = true;
                        } else {
                            next = true;
                        }
                        false
                    }
                    egui::Key::Backspace => {
                        backspace += 1;
                        false
                    }
                    egui::Key::Delete => {
                        delete += 1;
                        false
                    }
                    _ => true,
                },
                _ => true,
            });
        });
        if !typed.is_empty() || backspace > 0 || delete > 0 {
            if !typed.is_empty() {
                self.find.query.push_str(&typed);
            }
            for _ in 0..backspace {
                self.find.query.pop();
            }
            for _ in 0..delete {
                self.find.query.pop();
            }
            self.find.error = None;
            self.find.notice = None;
            self.find.last_sig = None;
            self.refresh_find(ctx, true);
            self.ensure_solution_search(ctx);
        }
        if next {
            self.find_navigate(ctx, true);
        }
        if previous {
            self.find_navigate(ctx, false);
        }
        if close {
            self.close_find_widget(ctx);
        }
    }

    fn go_to_definition(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.set_status("Roslyn aún no está listo para ir a la definición");
            return;
        }
        let key = solution::path_key(&self.docs[idx].path);
        if !self.synced.contains(&key) {
            self.set_status("El documento no está sincronizado con Roslyn");
            return;
        }
        let (line, character) = {
            let doc = &self.docs[idx];
            doc.char_to_roslyn_pos(doc.cursor)
        };
        let norm = solution::normalize(&self.docs[idx].path);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/definition",
            json!({
                "path": norm.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(
            id,
            Pending::Definition {
                path: norm,
                line,
                character,
            },
        );
        self.set_status("Buscando definición…");
    }

    fn request_code_lens(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            return;
        }
        let path = self.docs[idx].path.clone();
        let is_cs = path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("cs"))
            .unwrap_or(false);
        if !is_cs {
            return;
        }
        let key = solution::path_key(&path);
        if !self.synced.contains(&key) {
            return;
        }
        let version = self.docs[idx].revision;
        let norm = solution::normalize(&path);
        self.lens_latest.insert(key, version);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/codeLens",
            json!({
                "path": norm.to_string_lossy(),
                "version": version,
            }),
        );
        self.pending.insert(
            id,
            Pending::CodeLens {
                path: norm,
                version,
            },
        );
    }

    fn request_unused_imports(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            return;
        }
        let path = self.docs[idx].path.clone();
        let is_cs = path
            .extension()
            .map(|e| e.eq_ignore_ascii_case("cs"))
            .unwrap_or(false);
        if !is_cs {
            return;
        }
        let key = solution::path_key(&path);
        if !self.synced.contains(&key) {
            return;
        }
        let version = self.docs[idx].revision;
        let norm = solution::normalize(&path);
        self.unused_latest.insert(key, version);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/unusedImports",
            json!({
                "path": norm.to_string_lossy(),
                "version": version,
            }),
        );
        self.pending.insert(
            id,
            Pending::UnusedImports {
                path: norm,
                version,
            },
        );
    }

    fn find_references(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.set_status("Roslyn aún no está listo para buscar referencias");
            return;
        }
        let key = solution::path_key(&self.docs[idx].path);
        if !self.synced.contains(&key) {
            self.set_status("El documento no está sincronizado con Roslyn");
            return;
        }
        let (line, character) = {
            let doc = &self.docs[idx];
            doc.char_to_roslyn_pos(doc.cursor)
        };
        let (cursor_line, _) = self.docs[idx].char_to_line_col(self.docs[idx].cursor);
        let path = self.docs[idx].path.clone();
        let anchor = self.editor_line_bottom.unwrap_or(Pos2::new(0.0, 0.0));
        self.request_references(path, line, character, cursor_line, anchor);
    }

    fn request_references(
        &mut self,
        path: PathBuf,
        line: usize,
        character: usize,
        declaration_line: usize,
        anchor: Pos2,
    ) {
        self.references_seq += 1;
        let seq = self.references_seq;
        let norm = solution::normalize(&path);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/references",
            json!({
                "path": norm.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(
            id,
            Pending::References {
                path: norm,
                seq,
                declaration_line,
                anchor,
            },
        );
        self.references = None;
        self.set_status("Buscando referencias…");
    }

    fn show_references_panel(&mut self, ctx: &egui::Context) {
        let Some(mut state) = self.references.take() else {
            return;
        };
        let outcome = crate::references::show(ctx, &mut state);
        if let Some(action) = outcome.action {
            self.references = None;
            self.references_seq += 1;
            match action {
                ReferencesAction::GoTo(location) => self.goto_location(&location, ctx),
            }
            return;
        }
        if outcome.close {
            self.references = None;
            self.references_seq += 1;
        } else {
            self.references = Some(state);
        }
    }

    fn goto_location(&mut self, location: &DefinitionLocation, ctx: &egui::Context) {
        if location.path.is_empty() {
            self.set_status("La definición no tiene una ubicación válida");
            return;
        }
        let norm = solution::normalize(Path::new(&location.path));
        let key = solution::path_key(&norm);
        self.open_file(norm, ctx);
        let Some(idx) = self
            .docs
            .iter()
            .position(|doc| solution::path_key(&doc.path) == key)
        else {
            return;
        };
        self.switch_to(idx);
        let (line, col, name) = {
            let doc = &mut self.docs[idx];
            let start = doc.roslyn_pos_to_char(location.line, location.col);
            let end = if location.end_line == location.line {
                doc.roslyn_pos_to_char(location.end_line, location.end_col)
                    .max(start)
            } else {
                start
            };
            doc.set_cursor(start, false);
            if end > start {
                doc.set_cursor(end, true);
            }
            let (line, col) = doc.char_to_line_col(start);
            let name = doc
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| doc.path.display().to_string());
            (line, col, name)
        };
        self.scroll_to_cursor = true;
        self.highlight_key = None;
        self.invalidate_completion();
        self.set_status(format!("Definición: {name} (L{}, C{})", line + 1, col + 1));
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
        ctx.request_repaint();
    }

    fn format_document(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.set_status("Roslyn aún no está listo para dar formato");
            return;
        }
        let key = solution::path_key(&self.docs[idx].path);
        if !self.synced.contains(&key) {
            self.set_status("El documento no está sincronizado con Roslyn");
            return;
        }
        let norm = solution::normalize(&self.docs[idx].path);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/formatting",
            json!({ "path": norm.to_string_lossy() }),
        );
        self.pending.insert(id, Pending::Format { path: norm });
        self.set_status("Aplicando formato al documento…");
    }

    fn goto_line(&mut self, ctx: &egui::Context) {
        let Ok(number) = self.goto_query.trim().parse::<usize>() else {
            self.set_status("Escribe un número de línea válido");
            return;
        };
        let Some(idx) = self.active else {
            self.set_status("No hay ningún documento activo");
            return;
        };
        let lines = self.docs[idx].line_count();
        if lines == 0 {
            return;
        }
        let line = number.clamp(1, lines) - 1;
        let offset = self.docs[idx].line_col_to_char(line, 0);
        self.docs[idx].set_cursor(offset, false);
        self.scroll_to_cursor = true;
        self.highlight_key = None;
        self.completion = None;
        self.completion_seq += 1;
        self.set_status(format!("Línea {}", line + 1));
        self.dialog = Dialog::None;
        ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
    }

    // ------------------------------------------------------------------ completion

    fn request_completion(&mut self, explicit: bool) {
        let Some(idx) = self.active else { return };
        if !self.workspace_loaded {
            if explicit {
                self.set_status("Roslyn aún no está listo");
            }
            return;
        }
        let key = solution::path_key(&self.docs[idx].path);
        if !self.synced.contains(&key) {
            return;
        }
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        self.completion_seq += 1;
        let seq = self.completion_seq;
        let doc = &self.docs[idx];
        let (line, character) = doc.char_to_roslyn_pos(doc.cursor);
        let norm = solution::normalize(&doc.path);
        let id = sidecar.request(
            "textDocument/completion",
            json!({
                "path": norm.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(
            id,
            Pending::Completion { seq, explicit },
        );
        if let Some(comp) = self.completion.as_mut() {
            comp.selected = 0;
            comp.explicit = explicit;
            comp.seq = seq;
        }
    }

    fn accept_completion(&mut self) {
        let Some(idx) = self.active else {
            self.completion = None;
            return;
        };
        let Some(comp) = self.completion.take() else {
            return;
        };
        self.completion_seq += 1;
        let filtered = {
            let doc = &self.docs[idx];
            filtered_completion_indices(doc, &comp)
        };
        if filtered.is_empty() {
            return;
        }
        let chosen = comp.selected.min(filtered.len() - 1);
        let insert_text = comp.items[filtered[chosen]].insert_text.clone();
        if insert_text.is_empty() {
            return;
        }
        let doc = &mut self.docs[idx];
        let cursor = doc.cursor;
        let (start, _) = doc.word_before(cursor);
        doc.replace_range(start, cursor, &insert_text);
        self.highlight_key = None;
        self.send_document_for_active();
    }

    fn invalidate_completion(&mut self) {
        self.completion = None;
        self.completion_seq += 1;
    }
}

// ---------------------------------------------------------------------- actions & process jobs

impl App {
    fn process_action(&mut self, action: UiAction, ctx: &egui::Context) {
        match action {
            UiAction::NewProject => {
                // Desde el IDE el modal se muestra encima de la pantalla actual
                // sin cerrar el proyecto ni cambiar a la ventana de inicio.
                self.launch.open_create_dialog();
            }
            UiAction::OpenFolder => {
                if let Some(folder) = rfd::FileDialog::new()
                    .set_title("Abrir carpeta")
                    .pick_folder()
                {
                    self.open_from_path(folder, ctx);
                }
            }
            UiAction::OpenSolution => {
                if let Some(file) = rfd::FileDialog::new()
                    .set_title("Abrir solución o proyecto")
                    .add_filter("Solución o proyecto C#", &["sln", "slnx", "csproj"])
                    .pick_file()
                {
                    self.open_from_path(file, ctx);
                }
            }
            UiAction::OpenFile => {
                if let Some(file) = rfd::FileDialog::new()
                    .set_title("Abrir archivo")
                    .add_filter(
                        "Archivos de código",
                        &["cs", "razor", "cshtml", "xaml", "json", "xml", "csproj", "sln", "slnx", "txt", "md"],
                    )
                    .pick_file()
                {
                    let file = solution::normalize(&file);
                    let in_workspace = self
                        .workspace
                        .as_ref()
                        .map(|ws| solution::path_key(&file).starts_with(&solution::path_key(&ws.root)))
                        .unwrap_or(false);
                    if in_workspace {
                        self.open_file(file, ctx);
                    } else {
                        self.open_from_path(file, ctx);
                    }
                }
            }
            UiAction::CloneRepo => {
                self.view = View::Launch;
                self.launch.open_clone_dialog();
            }
            UiAction::NextTab => {
                if !self.docs.is_empty() {
                    let next = match self.active {
                        Some(i) => (i + 1) % self.docs.len(),
                        None => 0,
                    };
                    self.switch_to(next);
                }
            }
            UiAction::PrevTab => {
                if !self.docs.is_empty() {
                    let prev = match self.active {
                        Some(i) => (i + self.docs.len() - 1) % self.docs.len(),
                        None => self.docs.len() - 1,
                    };
                    self.switch_to(prev);
                }
            }
            UiAction::Save => self.save_active(),
            UiAction::SaveAs => self.save_as(ctx),
            UiAction::SaveAll => self.save_all(),
            UiAction::CloseTab => {
                if let Some(idx) = self.active {
                    self.request_close_tab(idx);
                }
            }
            UiAction::CloseSolution => {
                if self.has_dirty_docs() {
                    self.pending_confirm = Some(ConfirmKind::CloseSolution);
                } else {
                    self.close_workspace();
                }
            }
            UiAction::Exit => {
                if self.pending_confirm.is_some() {
                    return;
                }
                if self.has_dirty_docs() {
                    self.pending_confirm = Some(ConfirmKind::Exit);
                } else {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            UiAction::Undo => self.history(true),
            UiAction::Redo => self.history(false),
            UiAction::Cut => self.edit_cut(ctx),
            UiAction::Copy => self.edit_copy(ctx),
            UiAction::Paste => self.edit_paste(ctx),
            UiAction::SelectAll => self.edit_select_all(ctx),
            UiAction::Find => self.open_find_widget(false, ctx),
            UiAction::Replace => self.open_find_widget(true, ctx),
            UiAction::FindNext => self.find_navigate(ctx, true),
            UiAction::FindPrevious => self.find_navigate(ctx, false),
            UiAction::GoToDefinition => self.go_to_definition(),
            UiAction::FindReferences => self.find_references(),
            UiAction::FormatDocument => self.format_document(),
            UiAction::CleanupDocument => self.request_cleanup(),
            UiAction::CodeActions => self.request_code_actions(None),
            UiAction::RenameSymbol => self.request_prepare_rename(),
            UiAction::PeekDefinition => self.request_peek_definition(),
            UiAction::CallHierarchy => self.request_call_hierarchy(),
            UiAction::FoldAll => self.fold_all_current(true),
            UiAction::UnfoldAll => self.fold_all_current(false),
            UiAction::GoToLine => {
                self.goto_query.clear();
                self.open_dialog(Dialog::GoToLine);
            }
            UiAction::ToggleComment => self.edit_toggle_comment(),
            UiAction::DuplicateLine => self.edit_duplicate_line(),
            UiAction::DeleteLine => self.edit_delete_line(),
            UiAction::FocusExplorer => {
                if self.workspace.is_some() {
                    self.explorer.focus();
                }
            }
            UiAction::ToggleErrors => {
                if self.bottom_visible && self.bottom_tab == BottomTab::Errors {
                    self.bottom_visible = false;
                } else {
                    self.show_errors();
                }
            }
            UiAction::ToggleOutput => {
                if self.bottom_visible && self.bottom_tab == BottomTab::Output {
                    self.bottom_visible = false;
                } else {
                    self.show_output();
                }
            }
            UiAction::ClearOutput => self.logs.clear(),
            UiAction::Build => self.start_build(JobKind::Build, None, false),
            UiAction::Publish => self.start_publish(),
            UiAction::ThemeDark => self.apply_theme(theme::Theme::Dark, ctx),
            UiAction::ThemeLight => self.apply_theme(theme::Theme::Light, ctx),
            UiAction::Rebuild => self.start_build(JobKind::Rebuild, None, false),
            UiAction::Clean => self.start_build(JobKind::Clean, None, false),
            UiAction::Run => self.run_project(),
            UiAction::Test => self.start_build(JobKind::Test, None, false),
            UiAction::Stop => self.stop_debug_or_run(),
            UiAction::DebugStart => self.start_debug(),
            UiAction::DebugContinue => {
                if let Some(session) = self.debugger.as_mut() {
                    session.send_continue();
                } else {
                    self.start_debug();
                }
            }
            UiAction::DebugStepOver => {
                if let Some(session) = self.debugger.as_mut() {
                    session.send_next();
                }
            }
            UiAction::DebugStepInto => {
                if let Some(session) = self.debugger.as_mut() {
                    session.send_step_in();
                }
            }
            UiAction::DebugStepOut => {
                if let Some(session) = self.debugger.as_mut() {
                    session.send_step_out();
                }
            }
            UiAction::DebugStopAll => {
                self.stop_debug();
                self.stop_run();
            }
            UiAction::ToggleBreakpoint => self.toggle_breakpoint_current_line(),
            UiAction::ClearAllBreakpoints => self.clear_all_breakpoints(),
            UiAction::HotReload => self.hot_reload(),
            UiAction::OpenNuGet => {
                self.nuget_tab = 0;
                self.open_dialog(Dialog::NuGet);
            }
            UiAction::RestorePackages => self.spawn_restore(),
            UiAction::AuditPackages => self.spawn_audit(),
            UiAction::OutdatedPackages => self.spawn_outdated(),
            UiAction::OpenEmulator => self.open_emulator_dialog(),
            UiAction::InstallMaui => self.spawn_maui_workload(),
            UiAction::OpenGit => self.open_dialog(Dialog::Git),
            UiAction::GitInit => {
                self.spawn_git_operation(JobKind::GitInit, "Inicializar repositorio Git", vec!["init".into()]);
            }
            UiAction::GitAdd => {
                self.spawn_git_operation(JobKind::GitAdd, "Preparar cambios (git add)", vec!["add".into(), "-A".into()]);
            }
            UiAction::GitCommit => {
                let message = self.git_commit_message.trim().to_string();
                if message.is_empty() {
                    self.open_dialog(Dialog::Git);
                    self.set_status("Escribe un mensaje de confirmación para el commit");
                } else {
                    self.spawn_git_operation(
                        JobKind::GitCommit,
                        "Confirmar cambios (git commit)",
                        vec!["commit".into(), "-m".into(), message],
                    );
                }
            }
            UiAction::GitPull => {
                self.spawn_git_operation(JobKind::GitPull, "Actualizar desde el remoto (git pull)", vec!["pull".into()]);
            }
            UiAction::GitPush => {
                self.spawn_git_operation(JobKind::GitPush, "Insertar cambios (git push)", vec!["push".into()]);
            }
            UiAction::OpenStartWindow => {
                self.view = View::Launch;
                self.launch.focus_search();
            }
            UiAction::InstallAndroidTools => self.spawn_install_android_tools(),
            UiAction::RequestCompletion => self.request_completion(true),
            UiAction::ShowAbout => {
                self.dialog = Dialog::About;
                self.dialog_focus = false;
            }
            UiAction::CheckUpdates => {
                self.show_output();
                self.start_update_check(ctx, true);
            }
            UiAction::ShowShortcuts => {
                self.log(
                    LogSource::App,
                    theme::current().text_dim,
                    "Atajos: Ctrl+O abrir archivo · Ctrl+Shift+O abrir solución · Ctrl+Alt+O abrir carpeta · Ctrl+S guardar · Ctrl+Shift+S guardar todo · Ctrl+Z/Ctrl+Y deshacer/rehacer · Ctrl+F buscar · Ctrl+H reemplazar · F3 buscar siguiente · F12 ir a definición · Shift+F12 buscar todas las referencias · Ctrl+K, Ctrl+D dar formato al documento · Ctrl+G ir a línea · Ctrl+Space IntelliSense · Ctrl+Shift+B compilar · Ctrl+Shift+P publicar · F5 ejecutar · Shift+F5 detener · Ctrl+Alt+L explorador · Ctrl+Tab siguiente documento",
                );
                self.show_output();
                self.set_status("Atajos de teclado mostrados en Salida");
            }
        }
    }

    /// Executes a selected save confirmation and performs the deferred action.
    fn apply_confirm(&mut self, kind: ConfirmKind, save: bool, ctx: &egui::Context) {
        if save {
            match kind {
                ConfirmKind::CloseTab(idx) => {
                    if let Some(doc) = self.docs.get_mut(idx) {
                        if let Err(err) = doc.save() {
                            self.log(LogSource::App, theme::current().error, format!("Error al guardar: {err}"));
                            return;
                        }
                    }
                }
                _ => self.save_all(),
            }
        }
        match kind {
            ConfirmKind::CloseTab(idx) => self.close_tab_now(idx),
            ConfirmKind::CloseSolution => self.close_workspace(),
            ConfirmKind::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        }
    }

    // ------------------------------------------------------------------ spawning

    fn spawn_job(
        &mut self,
        kind: JobKind,
        label: impl Into<String>,
        program: &Path,
        args: Vec<String>,
        cwd: Option<&Path>,
        stdin: Option<&str>,
    ) -> Option<u64> {
        let label = label.into();
        let source = LogSource::for_job(kind);
        let background = matches!(
            kind,
            JobKind::GitStatus | JobKind::AvdList | JobKind::UpdateCheck | JobKind::UpdateFetch
        );
        if !background {
            let command = if args.is_empty() {
                program.display().to_string()
            } else {
                format!("{} {}", program.display(), args.join(" "))
            };
            self.log(source, theme::current().accent_blue, format!("> {command}"));
        }
        match self
            .runner
            .spawn(kind, label.clone(), program, &args, cwd, stdin, &[])
        {
            Ok(id) => {
                if !background {
                    self.set_status(format!("{label}…"));
                }
                Some(id)
            }
            Err(err) => {
                self.log(
                    source,
                    theme::current().error,
                    format!("No se pudo iniciar «{label}»: {err}"),
                );
                if !background {
                    self.set_status(format!("No se pudo iniciar {label}: {err}"));
                }
                None
            }
        }
    }

    fn spawn_dotnet(
        &mut self,
        kind: JobKind,
        label: impl Into<String>,
        args: Vec<String>,
        cwd: Option<PathBuf>,
        stdin: Option<&str>,
    ) -> Option<u64> {
        let (dotnet, _) = vcs_csharp::find_dotnet();
        self.spawn_job(kind, label, &dotnet, args, cwd.as_deref(), stdin)
    }

    fn build_target(&self) -> Option<PathBuf> {
        let ws = self.workspace.as_ref()?;
        let sol = ws.solution.as_ref()?;
        if let Some(path) = &sol.path {
            return Some(path.clone());
        }
        if sol.projects.len() == 1 {
            return Some(sol.projects[0].path.clone());
        }
        sol.projects.first().map(|p| p.path.clone())
    }

    /// Aplica y guarda el tema elegido (spec 079, FR-001). Repinta toda la UI
    /// al instante, incluida la ventana de inicio.
    fn apply_theme(&mut self, theme: theme::Theme, ctx: &egui::Context) {
        self.theme = theme;
        theme::set_theme(theme);
        theme::apply_visuals(ctx);
        save_settings(&Settings {
            theme: theme.as_str().to_string(),
        });
        ctx.request_repaint();
        self.notify_status(match theme {
            theme::Theme::Light => "Tema claro aplicado",
            theme::Theme::Dark => "Tema oscuro aplicado",
        });
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        let next = if self.theme == theme::Theme::Light {
            theme::Theme::Dark
        } else {
            theme::Theme::Light
        };
        self.apply_theme(next, ctx);
    }

    /// Argumentos de `dotnet publish` para publicar el proyecto de inicio
    /// (spec 079, FR-002).
    fn publish_args(target: &Path) -> Vec<String> {
        vec![
            "publish".to_string(),
            target.to_string_lossy().to_string(),
            "-c".to_string(),
            "Release".to_string(),
            "--nologo".to_string(),
        ]
    }

    /// **Compilar -> Publicar solución** (spec 079, FR-002).
    fn start_publish(&mut self) {
        if self.workspace.is_none() {
            self.set_status("Abre una solución o proyecto para publicar");
            return;
        }
        let Some(project) = self.startup_project_info() else {
            self.log(
                LogSource::Build,
                theme::current().warning,
                "No hay proyecto de inicio para publicar",
            );
            self.set_status("No hay proyecto de inicio para publicar");
            return;
        };
        self.publish_output = None;
        self.publish_buffer.clear();
        self.publish_project_dir = Some(project.directory.clone());
        self.build_diags.clear();
        self.show_output();
        let args = Self::publish_args(&project.path);
        let cwd = self.workspace_root();
        if self
            .spawn_dotnet(JobKind::Publish, "Publicar", args, cwd, None)
            .is_none()
        {
            self.publish_project_dir = None;
        }
    }

    /// Resultado de la publicación: guarda la carpeta de salida y la muestra
    /// en Salida y en la barra de estado (spec 079, FR-002).
    fn finish_publish(&mut self, success: bool, cancelled: bool) {
        if cancelled {
            self.set_status("Publicación cancelada");
            return;
        }
        if !success {
            self.show_errors();
            self.set_status("Publicación con errores");
            return;
        }
        let dir = extract_publish_dir(&self.publish_buffer)
            .or_else(|| fallback_publish_dir(self.publish_project_dir.as_deref()));
        match dir {
            Some(dir) => {
                self.log(
                    LogSource::Build,
                    theme::current().success,
                    format!("Carpeta de publicación: {}", dir.display()),
                );
                self.show_output();
                self.publish_output = Some(dir.clone());
                self.notify_status(format!("Publicación completada: {}", dir.display()));
            }
            None => {
                self.notify_status("Publicación completada");
            }
        }
    }

    fn start_build(&mut self, kind: JobKind, target_override: Option<PathBuf>, then_run: bool) {
        if self.workspace.is_none() {
            self.set_status("Abre una solución o carpeta para compilar");
            return;
        }
        let target = target_override.or_else(|| self.build_target());
        let Some(target) = target else {
            self.log(
                LogSource::Build,
                theme::current().warning,
                "No hay ningún proyecto C# en el espacio de trabajo",
            );
            self.set_status("No hay proyectos para compilar");
            return;
        };
        let args = match kind {
            JobKind::Rebuild => vec![
                "build".to_string(),
                "--no-incremental".to_string(),
                target.to_string_lossy().to_string(),
                "-c".to_string(),
                self.config.clone(),
                "--nologo".to_string(),
            ],
            JobKind::Clean => vec![
                "clean".to_string(),
                target.to_string_lossy().to_string(),
                "-c".to_string(),
                self.config.clone(),
                "--nologo".to_string(),
            ],
            JobKind::Test => vec![
                "test".to_string(),
                target.to_string_lossy().to_string(),
                "-c".to_string(),
                self.config.clone(),
                "--nologo".to_string(),
            ],
            _ => vec![
                "build".to_string(),
                target.to_string_lossy().to_string(),
                "-c".to_string(),
                self.config.clone(),
                "--nologo".to_string(),
            ],
        };
        if matches!(kind, JobKind::Build | JobKind::Rebuild) {
            self.build_diags.clear();
        }
        self.build_then_run = then_run && kind == JobKind::Build;
        self.build_project = match kind {
            JobKind::Build => target_override_for_state(&self.build_project, &target),
            _ => None,
        };
        self.show_output();
        let cwd = self.workspace_root();
        let label = kind.label().to_string();
        if self
            .spawn_dotnet(kind, label, args, cwd, None)
            .is_none()
        {
            self.build_then_run = false;
        }
    }

    fn spawn_run_job(&mut self) {
        let Some(project) = self.startup_project_info() else {
            self.log(
                LogSource::Run,
                theme::current().warning,
                "No hay ningún proyecto de inicio ejecutable",
            );
            self.set_status("No hay proyecto de inicio");
            return;
        };
        self.startup_project = Some(project.path.clone());
        if project.use_maui && project.is_android_capable() {
            self.log(
                LogSource::Run,
                theme::current().info,
                "Proyecto MAUI Android detectado: para ejecutarlo en un emulador abre Herramientas > Emulador de Android.",
            );
        }
        self.run_browser = None;
        match run::run_mode(&project) {
            run::RunMode::Console => {
                self.show_output();
                if self.spawn_console_run(&project) {
                    return;
                }
            }
            run::RunMode::Web => {
                let launch = run::read_launch_target(&project);
                let path = run::web_browser_path(&project);
                let fallback = launch.application_url.clone();
                self.run_browser =
                    Some(run::RunBrowser::start(path, fallback, Instant::now()));
                self.log(
                    LogSource::Run,
                    theme::current().info,
                    format!(
                        "Ejecutando {} (aplicación web); el navegador se abrirá cuando el servidor esté listo.",
                        project.name
                    ),
                );
            }
            run::RunMode::Desktop => {
                self.log(
                    LogSource::Run,
                    theme::current().info,
                    format!("Iniciando {} (aplicación de escritorio)…", project.name),
                );
            }
        }
        let args = vec![
            "run".to_string(),
            "--project".to_string(),
            project.path.to_string_lossy().to_string(),
            "-c".to_string(),
            self.config.clone(),
            "--no-build".to_string(),
        ];
        self.show_output();
        self.spawn_dotnet(
            JobKind::Run,
            format!("Ejecutar {}", project.name),
            args,
            Some(project.directory.clone()),
            None,
        );
    }

    /// Lanza un proyecto de consola en una consola visible del sistema.
    /// Devuelve `true` si se lanzó; `false` para usar `dotnet run` de respaldo.
    fn spawn_console_run(&mut self, project: &ProjectInfo) -> bool {
        let Some(rel) = run::relative_executable(project, &self.config) else {
            return false;
        };
        let label = format!("Ejecutar {}", project.name);
        #[cfg(windows)]
        {
            self.log(
                LogSource::Run,
                theme::current().info,
                format!("Ejecutando {} en una consola del sistema…", project.name),
            );
            self.log(
                LogSource::Run,
                theme::current().accent_blue,
                format!("> cmd.exe /k {}", rel.display()),
            );
            let args = vec!["/k".to_string(), rel.to_string_lossy().to_string()];
            match self.runner.spawn_visible(
                JobKind::Run,
                label,
                Path::new("cmd.exe"),
                &args,
                Some(&project.directory),
                &[],
            ) {
                Ok(_) => {
                    self.set_status(format!("Ejecutando {}…", project.name));
                    true
                }
                Err(err) => {
                    self.log(
                        LogSource::Run,
                        theme::current().warning,
                        format!("No se pudo abrir la consola del sistema: {err}"),
                    );
                    false
                }
            }
        }
        #[cfg(not(windows))]
        {
            let exe = project.directory.join(&rel);
            let cwd_text = project.directory.to_string_lossy().replace('\'', "'\\''");
            let exe_text = exe.to_string_lossy().replace('\'', "'\\''");
            let command = format!(
                "cd '{}' && '{}'; echo; printf 'Presiona Enter para cerrar… '; read -r _",
                cwd_text, exe_text
            );
            let attempts: Vec<(&str, Vec<String>)> = vec![
                (
                    "x-terminal-emulator",
                    vec!["-e".into(), "sh".into(), "-c".into(), command.clone()],
                ),
                (
                    "gnome-terminal",
                    vec!["--".into(), "sh".into(), "-c".into(), command.clone()],
                ),
                (
                    "konsole",
                    vec!["-e".into(), "sh".into(), "-c".into(), command.clone()],
                ),
                (
                    "xfce4-terminal",
                    vec!["-x".into(), "sh".into(), "-c".into(), command.clone()],
                ),
            ];
            for (program, args) in &attempts {
                if self
                    .runner
                    .spawn_visible(
                        JobKind::Run,
                        label.clone(),
                        Path::new(program),
                        args,
                        Some(&project.directory),
                        &[],
                    )
                    .is_ok()
                {
                    self.log(
                        LogSource::Run,
                        theme::current().info,
                        format!("Ejecutando {} en una terminal del sistema…", project.name),
                    );
                    self.set_status(format!("Ejecutando {}…", project.name));
                    return true;
                }
            }
            false
        }
    }

    /// Analiza la salida de una ejecución web para conocer la URL de escucha.
    fn observe_run_output(&mut self, line: &str) {
        if let Some(url) = run::listening_url(line) {
            if let Some(browser) = &mut self.run_browser {
                browser.observe_listening(url, Instant::now());
            }
        }
    }

    /// Abre el navegador cuando vence el plazo de la ejecución web pendiente.
    fn poll_run_browser(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let Some(browser) = &mut self.run_browser else {
            return;
        };
        if browser.opened {
            return;
        }
        let Some(remaining) = browser.due_in(now) else {
            return;
        };
        if !remaining.is_zero() {
            ctx.request_repaint_after(remaining);
            return;
        }
        let Some(url) = browser.target_url() else {
            return;
        };
        browser.opened = true;
        self.log(
            LogSource::Run,
            theme::current().info,
            format!("Abriendo en el navegador: {url}"),
        );
        open_external_url(&url);
        self.set_status("Aplicación web iniciada en el navegador");
    }

    fn run_project(&mut self) {
        if self.workspace.is_none() {
            self.set_status("Abre una solución o proyecto para ejecutar");
            return;
        }
        if self.startup_project_info().is_none() {
            self.log(
                LogSource::Run,
                theme::current().warning,
                "No se encontró un proyecto de inicio ejecutable",
            );
            self.set_status("No hay proyecto de inicio");
            return;
        }
        self.start_build(JobKind::Build, None, true);
    }

    fn stop_run(&mut self) {
        self.run_browser = None;
        if self.runner.is_kind_active(JobKind::Run) {
            self.runner.stop_kind(JobKind::Run);
            self.set_status("Deteniendo ejecución…");
        } else if self.runner.is_kind_active(JobKind::Build) {
            self.runner.stop_kind(JobKind::Build);
            self.build_then_run = false;
            self.set_status("Compilación cancelada");
        }
    }

    fn spawn_audit(&mut self) {
        let Some(target) = self.package_target() else {
            self.set_status("No hay solución o proyecto para analizar");
            return;
        };
        if self
            .workspace
            .as_ref()
            .map(|ws| ws.audit_running)
            .unwrap_or(false)
        {
            return;
        }
        let args = vec![
            "list".to_string(),
            target.to_string_lossy().to_string(),
            "package".to_string(),
            "--vulnerable".to_string(),
            "--include-transitive".to_string(),
            "--format".to_string(),
            "json".to_string(),
        ];
        self.audit_buffer.clear();
        let cwd = self.workspace_root();
        let previous_status = self.status.clone();
        let id = self.spawn_dotnet(JobKind::Audit, "Auditoría de paquetes NuGet", args, cwd, None);
        if let Some(id) = id {
            self.audit_job = Some(id);
            if let Some(ws) = self.workspace.as_mut() {
                ws.audit_running = true;
            }
            self.status = previous_status;
            self.log(
                LogSource::Audit,
                theme::current().text_dim,
                "Analizando paquetes NuGet en busca de vulnerabilidades conocidas…",
            );
        }
    }

    fn spawn_restore(&mut self) {
        let Some(target) = self.package_target() else {
            self.set_status("No hay solución o proyecto para restaurar");
            return;
        };
        let args = vec![
            "restore".to_string(),
            target.to_string_lossy().to_string(),
            "--nologo".to_string(),
        ];
        let cwd = self.workspace_root();
        self.show_output();
        self.spawn_dotnet(JobKind::Restore, "Restaurar paquetes NuGet", args, cwd, None);
    }

    fn spawn_outdated(&mut self) {
        let Some(target) = self.package_target() else {
            self.set_status("No hay solución o proyecto para consultar");
            return;
        };
        let args = vec![
            "list".to_string(),
            target.to_string_lossy().to_string(),
            "package".to_string(),
            "--outdated".to_string(),
        ];
        let cwd = self.workspace_root();
        self.show_output();
        self.spawn_dotnet(
            JobKind::Outdated,
            "Buscar paquetes NuGet desactualizados",
            args,
            cwd,
            None,
        );
    }

    fn spawn_package_update(&mut self, project: &str, package: &str) {
        let Some(path) = self.project_for_name(project) else {
            self.log(
                LogSource::Audit,
                theme::current().error,
                format!("No se encontró el proyecto {project}"),
            );
            return;
        };
        let args = vec![
            "add".to_string(),
            path.to_string_lossy().to_string(),
            "package".to_string(),
            package.to_string(),
        ];
        let cwd = self.workspace_root();
        self.show_output();
        self.spawn_dotnet(
            JobKind::PackageUpdate,
            format!("Actualizar {package}"),
            args,
            cwd,
            None,
        );
    }

    fn spawn_maui_workload(&mut self) {
        self.show_output();
        self.log(
            LogSource::Android,
            theme::current().info,
            "Instalando la carga de trabajo .NET MAUI (puede requerir permisos de administrador)…",
        );
        let args = vec![
            "workload".to_string(),
            "install".to_string(),
            "maui".to_string(),
        ];
        let cwd = self.workspace_root();
        self.spawn_dotnet(
            JobKind::WorkloadInstall,
            "Instalar carga de trabajo MAUI",
            args,
            cwd,
            None,
        );
    }

    // ------------------------------------------------------------------ Git

    fn spawn_git_status(&mut self, root: PathBuf) {
        if self.runner.is_kind_active(JobKind::GitStatus) {
            return;
        }
        self.git_status_buffer.clear();
        self.spawn_job(
            JobKind::GitStatus,
            "Estado de Git",
            Path::new("git"),
            vec![
                "status".to_string(),
                "--short".to_string(),
                "--branch".to_string(),
            ],
            Some(&root),
            None,
        );
    }

    fn spawn_git_operation(&mut self, kind: JobKind, label: &str, args: Vec<String>) {
        let Some(root) = self.workspace_root() else {
            self.set_status("Abre una carpeta o solución para usar Git");
            return;
        };
        self.show_output();
        self.spawn_job(kind, label, Path::new("git"), args, Some(&root), None);
    }

    fn finish_git_status(&mut self, success: bool) {
        let text = std::mem::take(&mut self.git_status_buffer);
        let Some(ws) = self.workspace.as_mut() else {
            return;
        };
        if !success || text.trim().is_empty() {
            ws.git_is_repo = false;
            ws.git_branch = None;
            ws.git_dirty = false;
            ws.git_status_lines.clear();
            return;
        }
        let mut lines = Vec::new();
        let mut is_repo = false;
        for line in text.lines() {
            let line = line.trim_end_matches('\r');
            if let Some(rest) = line.strip_prefix("## ") {
                is_repo = true;
                let branch_part = rest.split("...").next().unwrap_or(rest);
                let branch = branch_part
                    .trim_start_matches("No commits yet on ")
                    .trim_start_matches("Initial commit on ")
                    .trim();
                ws.git_branch = if branch.is_empty() {
                    None
                } else {
                    Some(branch.to_string())
                };
            } else if !line.trim().is_empty() {
                lines.push(line.to_string());
            }
        }
        if is_repo {
            ws.git_is_repo = true;
            ws.git_dirty = !lines.is_empty();
            ws.git_status_lines = lines;
            if ws.git_branch.is_none() {
                ws.git_branch = Some("HEAD".into());
            }
        } else {
            ws.git_is_repo = false;
            ws.git_branch = None;
            ws.git_dirty = false;
            ws.git_status_lines.clear();
        }
    }

    // ------------------------------------------------------------------ Android / emulator

    fn spawn_avd_list(&mut self) {
        if self.avd_list_job.is_some() {
            return;
        }
        if self.emulator_sdk.is_none() {
            self.emulator_sdk = find_android_sdk();
        }
        let Some(sdk) = self.emulator_sdk.clone() else {
            self.avds.clear();
            return;
        };
        let Some(emu) = emulator_exe(&sdk) else {
            self.avds.clear();
            return;
        };
        self.avd_buffer.clear();
        let id = self.spawn_job(
            JobKind::AvdList,
            "Listar emuladores",
            &emu,
            vec!["-list-avds".to_string()],
            None,
            None,
        );
        self.avd_list_job = id;
    }

    fn spawn_create_avd(&mut self) {
        let name = self.emulator_name.trim().to_string();
        if name.is_empty() {
            self.set_status("Escribe un nombre para el emulador");
            return;
        }
        let Some(sdk) = self.emulator_sdk.clone().or_else(find_android_sdk) else {
            self.set_status("No se encontró el SDK de Android");
            return;
        };
        let Some(refresh_bat) = sdk_tool(&sdk, "avdmanager") else {
            self.log(
                LogSource::Android,
                theme::current().error,
                "avdmanager no está instalado. Instala las herramientas de línea de comandos de Android.",
            );
            self.set_status("Faltan las herramientas de Android");
            return;
        };
        let args = vec![
            "create".to_string(),
            "avd".to_string(),
            "-n".to_string(),
            name.clone(),
            "-k".to_string(),
            self.emulator_image.clone(),
            "--force".to_string(),
        ];
        let (program, full_args) = batch_invocation(&refresh_bat, &args);
        self.show_output();
        self.spawn_job(
            JobKind::EmulatorCreate,
            format!("Crear emulador {name}"),
            &program,
            full_args,
            None,
            Some("no\n"),
        );
    }

    fn spawn_start_avd(&mut self, name: &str) {
        let Some(sdk) = self.emulator_sdk.clone().or_else(find_android_sdk) else {
            self.set_status("No se encontró el SDK de Android");
            return;
        };
        let Some(emu) = emulator_exe(&sdk) else {
            self.set_status("El emulador de Android no está instalado");
            return;
        };
        self.show_output();
        self.spawn_job(
            JobKind::EmulatorStart,
            format!("Emulador {name}"),
            &emu,
            vec!["-avd".to_string(), name.to_string()],
            None,
            None,
        );
    }

    fn spawn_install_android_tools(&mut self) {
        if self.emulator_sdk.is_none() {
            self.emulator_sdk = find_android_sdk();
        }
        let Some(sdk) = self.emulator_sdk.clone() else {
            self.log(
                LogSource::Android,
                theme::current().error,
                "No se encontró el SDK de Android. Instala las herramientas de línea de comandos y define ANDROID_HOME.",
            );
            self.set_status("SDK de Android no encontrado");
            return;
        };
        let Some(bat) = sdk_tool(&sdk, "sdkmanager") else {
            self.log(
                LogSource::Android,
                theme::current().error,
                "sdkmanager no está instalado. Instala las herramientas de línea de comandos de Android.",
            );
            self.set_status("Faltan las herramientas de Android");
            return;
        };
        let args = vec![
            "emulator".to_string(),
            "platform-tools".to_string(),
            "platforms;android-35".to_string(),
            "system-images;android-35;google_apis;x86_64".to_string(),
        ];
        let (program, full_args) = batch_invocation(&bat, &args);
        self.show_output();
        self.spawn_job(
            JobKind::AndroidDependencies,
            "Instalar herramientas de Android",
            &program,
            full_args,
            None,
            Some("y\ny\ny\ny\ny\ny\ny\ny\ny\ny\n"),
        );
    }

    // ------------------------------------------------------------------ project creation / clone chains

    fn start_project_create(&mut self, request: CreateProjectRequest, open_in_new_instance: bool) {
        let base = request.location.clone();
        let solution_dir = if request.same_directory {
            base.join(&request.name)
        } else {
            base.join(&request.solution_name)
        };
        let project_dir = base.join(&request.name);
        let project_file = project_dir.join(format!("{}.csproj", request.name));
        let mut args = vec![
            "new".to_string(),
            request.template.template_id().to_string(),
            "-n".to_string(),
            request.name.clone(),
            "-o".to_string(),
            project_dir.to_string_lossy().to_string(),
        ];
        if !request.framework.is_empty() {
            args.push("--framework".to_string());
            args.push(request.framework.clone());
        }
        if !open_in_new_instance {
            self.view = View::Ide;
            self.show_output();
        }
        self.log(
            LogSource::App,
            theme::current().text,
            format!(
                "Creando proyecto '{}' ({}) en {}",
                request.name,
                request.template.title(),
                base.display()
            ),
        );
        if request.template.requires_maui_workload() {
            self.log(
                LogSource::Android,
                theme::current().info,
                "La plantilla MAUI requiere la carga de trabajo 'maui'. Si la compilación falla, instálala desde Herramientas > Emulador de Android.",
            );
        }
        let cwd = if base.is_dir() { Some(base.clone()) } else { None };
        let chain = ProjectCreateChain {
            project_dir,
            solution_dir,
            project_file,
            solution_file: None,
            stage: 0,
            job: None,
            request,
            open_in_new_instance,
        };
        match self.spawn_dotnet(JobKind::ProjectCreate, "Crear proyecto", args, cwd, None) {
            Some(id) => {
                let mut chain = chain;
                chain.job = Some(id);
                self.project_chain = Some(chain);
            }
            None => {
                self.set_status("No se pudo iniciar la creación del proyecto");
            }
        }
    }

    fn advance_project_create(&mut self, job: u64, success: bool, ctx: &egui::Context) {
        let Some(mut chain) = self.project_chain.take() else {
            return;
        };
        if chain.job != Some(job) {
            self.project_chain = Some(chain);
            return;
        }
        if !success {
            let stage = chain.stage;
            let name = chain.request.name.clone();
            let message = match stage {
                0 => format!("No se pudo crear el proyecto {name}"),
                1 => format!("No se pudo crear la solución para {name}"),
                _ => format!("No se pudo agregar el proyecto {name} a la solución"),
            };
            self.log(LogSource::App, theme::current().error, message);
            self.set_status("Error al crear el proyecto");
            self.show_output();
            return;
        }
        match chain.stage {
            0 => {
                if !chain.project_file.exists() {
                    if let Some(found) = first_file_with_ext(&chain.project_dir, "csproj") {
                        chain.project_file = found;
                    }
                }
                if !chain.project_file.exists() {
                    self.log(
                        LogSource::App,
                        theme::current().error,
                        format!(
                            "No se encontró el archivo de proyecto en {}",
                            chain.project_dir.display()
                        ),
                    );
                    self.set_status("Error al crear el proyecto");
                    return;
                }
                let args = vec![
                    "new".to_string(),
                    "sln".to_string(),
                    "-n".to_string(),
                    chain.request.solution_name.clone(),
                    "-o".to_string(),
                    chain.solution_dir.to_string_lossy().to_string(),
                ];
                let cwd = if chain.request.location.is_dir() {
                    Some(chain.request.location.clone())
                } else {
                    None
                };
                chain.stage = 1;
                chain.job = self.spawn_dotnet(JobKind::ProjectCreate, "Crear solución", args, cwd, None);
                if chain.job.is_none() {
                    self.set_status("Error al crear la solución");
                    return;
                }
                self.project_chain = Some(chain);
            }
            1 => {
                let sln = first_file_with_ext(&chain.solution_dir, "slnx")
                    .or_else(|| first_file_with_ext(&chain.solution_dir, "sln"));
                let Some(sln) = sln else {
                    self.log(
                        LogSource::App,
                        theme::current().error,
                        format!(
                            "No se encontró el archivo de solución en {}",
                            chain.solution_dir.display()
                        ),
                    );
                    self.set_status("Error al crear la solución");
                    return;
                };
                chain.solution_file = Some(sln.clone());
                let args = vec![
                    "sln".to_string(),
                    sln.to_string_lossy().to_string(),
                    "add".to_string(),
                    chain.project_file.to_string_lossy().to_string(),
                ];
                let cwd = Some(chain.solution_dir.clone());
                chain.stage = 2;
                chain.job = self.spawn_dotnet(JobKind::ProjectCreate, "Agregar proyecto a la solución", args, cwd, None);
                if chain.job.is_none() {
                    self.set_status("Error al agregar el proyecto a la solución");
                    return;
                }
                self.project_chain = Some(chain);
            }
            _ => {
                let target = chain
                    .solution_file
                    .clone()
                    .unwrap_or_else(|| chain.project_file.clone());
                let name = chain.request.name.clone();
                self.log(
                    LogSource::App,
                    theme::current().success,
                    format!("Proyecto '{name}' creado correctamente"),
                );
                if chain.open_in_new_instance {
                    // Abre el programa por segunda vez con el proyecto nuevo y
                    // deja intacto el proyecto y el código actuales.
                    match std::env::current_exe() {
                        Ok(exe) => {
                            match std::process::Command::new(exe).arg(&target).spawn() {
                                Ok(_) => {
                                    self.set_status(format!(
                                        "Proyecto {name} abierto en una nueva ventana"
                                    ));
                                }
                                Err(err) => {
                                    self.log(
                                        LogSource::App,
                                        theme::current().error,
                                        format!("No se pudo abrir la nueva ventana: {err}"),
                                    );
                                    self.set_status("No se pudo abrir el proyecto nuevo");
                                }
                            }
                        }
                        Err(err) => {
                            self.log(
                                LogSource::App,
                                theme::current().error,
                                format!("No se pudo localizar el ejecutable: {err}"),
                            );
                            self.set_status("No se pudo abrir el proyecto nuevo");
                        }
                    }
                    return;
                }
                self.open_workspace(target, ctx, None);
                self.set_status(format!("Proyecto {name} creado"));
            }
        }
    }

    fn start_clone(&mut self, request: CloneRepoRequest) {
        let mut args = vec!["clone".to_string()];
        if request.recursive {
            args.push("--recursive".to_string());
        }
        args.push(request.url.clone());
        args.push(request.path.to_string_lossy().to_string());
        self.view = View::Ide;
        self.show_output();
        self.log(
            LogSource::Git,
            theme::current().text,
            format!("Clonando {} en {}", request.url, request.path.display()),
        );
        let id = self.spawn_job(
            JobKind::GitClone,
            "Clonar repositorio",
            Path::new("git"),
            args,
            None,
            None,
        );
        if let Some(id) = id {
            self.clone_chain = Some(CloneChain {
                request,
                job: Some(id),
            });
        }
    }

    fn finish_clone(&mut self, job: u64, success: bool, ctx: &egui::Context) {
        let Some(chain) = self.clone_chain.take() else {
            return;
        };
        if chain.job != Some(job) {
            self.clone_chain = Some(chain);
            return;
        }
        if success {
            let path = chain.request.path.clone();
            self.open_workspace(path, ctx, None);
            self.log(
                LogSource::Git,
                theme::current().success,
                "Repositorio clonado y abierto en el IDE",
            );
        } else {
            self.show_output();
            self.set_status("No se pudo clonar el repositorio");
        }
    }
}

fn target_override_for_state(existing: &Option<PathBuf>, target: &Path) -> Option<PathBuf> {
    existing
        .as_ref()
        .filter(|path| solution::path_key(path) == solution::path_key(target))
        .cloned()
}

// ---------------------------------------------------------------------- sidecar & runner events

impl App {
    fn handle_sidecar_event(&mut self, event: SidecarEvent, ctx: &egui::Context) {
        match event {
            SidecarEvent::Response { id, result } => {
                let Some(pending) = self.pending.remove(&id) else {
                    return;
                };
                match pending {
                    Pending::Initialize => match result {
                        Ok(_) => {
                            self.sidecar_status = "Roslyn: listo".into();
                            self.log(LogSource::Roslyn, theme::current().text_dim, "Sidecar inicializado");
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().error, format!("initialize: {err}"));
                        }
                    },
                    Pending::OpenWorkspace { root } => {
                        self.workspace_loading = false;
                        match result {
                            Ok(value) => {
                                let info = workspace_info(&value);
                                self.workspace_loaded = true;
                                self.sidecar_status = "Roslyn: listo".into();
                                let matches = self
                                    .workspace
                                    .as_ref()
                                    .map(|ws| ws.root == root)
                                    .unwrap_or(false);
                                if matches {
                                    if let Some(message) = &info.message {
                                        self.log(
                                            LogSource::Roslyn,
                                            theme::current().text_dim,
                                            format!("Workspace: {message}"),
                                        );
                                    }
                                    self.log(
                                        LogSource::Roslyn,
                                        theme::current().text_dim,
                                        format!(
                                            "Workspace cargado: {} proyecto(s) [{}], {} documento(s)",
                                            info.projects.len(),
                                            info.projects.join(", "),
                                            info.document_count.unwrap_or(0)
                                        ),
                                    );
                                    if !self.runner.is_active() {
                                        if info.projects.is_empty() {
                                            self.set_status(
                                                "Sin proyectos C# cargados (puedes editar archivos, pero sin IntelliSense)",
                                            );
                                        } else {
                                            self.set_status(format!(
                                                "Proyectos: {} · {} archivo(s) abierto(s)",
                                                info.projects.join(", "),
                                                self.docs.len()
                                            ));
                                        }
                                    }
                                }
                                self.sync_open_documents();
                            }
                            Err(err) => {
                                self.workspace_loaded = false;
                                self.sidecar_status = "Roslyn: error".into();
                                self.log(
                                    LogSource::Roslyn,
                                    theme::current().error,
                                    format!("workspace/open: {err}"),
                                );
                                if !self.runner.is_active() {
                                    self.set_status("Error al cargar la solución");
                                }
                            }
                        }
                    }
                    Pending::DidOpen { path } => {
                        if let Err(err) = result {
                            self.log(
                                LogSource::Roslyn,
                                theme::current().warning,
                                format!("didOpen {}: {err}", path.display()),
                            );
                        } else {
                            let is_active = self
                                .active
                                .and_then(|i| self.docs.get(i))
                                .map(|doc| {
                                    solution::path_key(&doc.path) == solution::path_key(&path)
                                })
                                .unwrap_or(false);
                            if is_active {
                                self.request_code_lens();
                            }
                        }
                    }
                    Pending::Completion { seq, explicit } => {
                        if seq != self.completion_seq {
                            return;
                        }
                        match result {
                            Ok(value) => {
                                let parsed = completion_items(&value);
                                if parsed.items.is_empty() {
                                    if explicit {
                                        self.set_status("Sin sugerencias en esta posición");
                                    }
                                    self.completion = None;
                                } else {
                                    self.completion = Some(CompletionState {
                                        items: parsed.items,
                                        selected: 0,
                                        explicit,
                                        seq,
                                    });
                                }
                            }
                            Err(err) => {
                                self.log(
                                    LogSource::Roslyn,
                                    theme::current().warning,
                                    format!("completion: {err}"),
                                );
                                self.completion = None;
                            }
                        }
                    }
                    Pending::Definition {
                        path,
                        line,
                        character,
                    } => match result {
                        Ok(value) => {
                            let still_current = self
                                .active
                                .and_then(|idx| self.docs.get(idx))
                                .map(|doc| {
                                    solution::path_key(&doc.path) == solution::path_key(&path)
                                        && doc.char_to_roslyn_pos(doc.cursor) == (line, character)
                                })
                                .unwrap_or(false);
                            if !still_current {
                                return;
                            }
                            let parsed = definition_result(&value);
                            if let Some(location) = parsed.locations.first() {
                                let location = location.clone();
                                if parsed.locations.len() > 1 {
                                    self.log(
                                        LogSource::Roslyn,
                                        theme::current().text_dim,
                                        format!(
                                            "Definición con {} ubicaciones; se muestra la primera",
                                            parsed.locations.len()
                                        ),
                                    );
                                }
                                self.goto_location(&location, ctx);
                            } else if parsed.metadata {
                                let symbol = parsed
                                    .symbol
                                    .unwrap_or_else(|| "El símbolo".to_string());
                                let message = format!(
                                    "«{symbol}» está definido en metadatos; no hay un archivo fuente en la solución"
                                );
                                self.log(LogSource::Roslyn, theme::current().text_dim, message.clone());
                                self.set_status(message);
                            } else {
                                let message = match parsed.reason.as_deref() {
                                    Some("notInWorkspace") => {
                                        "El archivo no pertenece al proyecto cargado en Roslyn"
                                            .to_string()
                                    }
                                    Some(other) if other.starts_with("error:") => {
                                        format!("No se pudo ir a la definición: {other}")
                                    }
                                    Some("noSymbol") | None => {
                                        "No hay ningún símbolo en la posición del cursor"
                                            .to_string()
                                    }
                                    Some(other) => {
                                        format!("No se encontró una definición ({other})")
                                    }
                                };
                                self.set_status(message);
                            }
                        }
                        Err(err) => {
                            self.log(
                                LogSource::Roslyn,
                                theme::current().warning,
                                format!("definition: {err}"),
                            );
                            self.set_status("No se pudo obtener la definición del símbolo");
                        }
                    },
                    Pending::CodeLens { path, version } => {
                        let key = solution::path_key(&path);
                        let current_version = self
                            .docs
                            .iter()
                            .find(|doc| solution::path_key(&doc.path) == key)
                            .map(|doc| doc.revision);
                        if current_version != Some(version)
                            || self.lens_latest.get(&key).copied() != Some(version)
                        {
                            return;
                        }
                        match result {
                            Ok(value) => {
                                let parsed = code_lens_result(&value);
                                if let Some(reason) = parsed.reason.as_deref() {
                                    if self.lens_logged.insert(key.clone()) {
                                        self.log(
                                            LogSource::Roslyn,
                                            theme::current().text_dim,
                                            format!(
                                                "Sin CodeLens para {}: {reason}",
                                                path.display()
                                            ),
                                        );
                                    }
                                    self.lenses.remove(&key);
                                } else if parsed.lenses.is_empty() {
                                    self.lenses.remove(&key);
                                } else {
                                    self.lenses.insert(key, parsed.lenses);
                                }
                            }
                            Err(err) => {
                                if self.lens_logged.insert(key.clone()) {
                                    self.log(
                                        LogSource::Roslyn,
                                        theme::current().warning,
                                        format!(
                                            "codeLens {}: {err}",
                                            path.display()
                                        ),
                                    );
                                }
                                self.lenses.remove(&key);
                            }
                        }
                    }
                    Pending::UnusedImports { path, version } => {
                        let key = solution::path_key(&path);
                        let current_version = self
                            .docs
                            .iter()
                            .find(|doc| solution::path_key(&doc.path) == key)
                            .map(|doc| doc.revision);
                        if current_version != Some(version)
                            || self.unused_latest.get(&key).copied() != Some(version)
                        {
                            return;
                        }
                        match result {
                            Ok(value) => {
                                let parsed: vcs_csharp::UnusedImportsResult =
                                    serde_json::from_value(value).unwrap_or_default();
                                if parsed.reason.is_some() || parsed.ranges.is_empty() {
                                    self.unused_imports.remove(&key);
                                } else {
                                    self.unused_imports.insert(key, parsed.ranges);
                                }
                            }
                            Err(err) => {
                                eprintln!("[ui] unusedImports: {err}");
                                self.unused_imports.remove(&key);
                            }
                        }
                    }
                    Pending::References {
                        path,
                        seq,
                        declaration_line,
                        anchor,
                    } => {
                        if seq != self.references_seq {
                            return;
                        }
                        let Some(idx) = self
                            .active
                            .filter(|&i| i < self.docs.len())
                            .filter(|&i| {
                                solution::path_key(&self.docs[i].path)
                                    == solution::path_key(&path)
                            })
                        else {
                            return;
                        };
                        match result {
                            Ok(value) => {
                                let parsed = references_result(&value);
                                if parsed.groups.is_empty() {
                                    let message = match parsed.reason.as_deref() {
                                        Some("notInWorkspace") => {
                                            "El archivo no pertenece al proyecto cargado en Roslyn"
                                                .to_string()
                                        }
                                        Some("metadata") => {
                                            "El símbolo está definido en metadatos; no hay referencias en la solución"
                                                .to_string()
                                        }
                                        Some("noSolution") => {
                                            "Roslyn aún no tiene una solución cargada"
                                                .to_string()
                                        }
                                        Some(other) if other.starts_with("error:") => {
                                            format!("No se pudieron buscar las referencias: {other}")
                                        }
                                        Some("noSymbol") | None => {
                                            "No hay ningún símbolo en la posición del cursor"
                                                .to_string()
                                        }
                                        Some(other) => {
                                            format!("No se encontraron referencias ({other})")
                                        }
                                    };
                                    self.log(
                                        LogSource::Roslyn,
                                        theme::current().text_dim,
                                        message.clone(),
                                    );
                                    self.set_status(message);
                                    return;
                                }
                                let total = parsed.total;
                                let declaration_text = if declaration_line
                                    < self.docs[idx].line_count()
                                {
                                    self.docs[idx].line_text(declaration_line)
                                } else {
                                    String::new()
                                };
                                // Los grupos se muestran desplegados al abrir el
                                // panel; el usuario puede plegarlos con las
                                // flechas o con «Contraer todo».
                                let collapsed = HashSet::new();
                                let doc_key = solution::path_key(&self.docs[idx].path);
                                let cursor_at_open = self.docs[idx].cursor;
                                let editor_rect = self.editor_rect;
                                self.references = Some(ReferencesState {
                                    declaration_path: path.clone(),
                                    declaration_line,
                                    declaration_text,
                                    symbol: parsed.symbol.clone(),
                                    total,
                                    groups: parsed.groups,
                                    collapsed,
                                    truncated: parsed.truncated,
                                    anchor,
                                    editor_rect,
                                    cursor_at_open,
                                    doc_key,
                                });
                                self.set_status(format!("{total} referencias"));
                            }
                            Err(err) => {
                                self.log(
                                    LogSource::Roslyn,
                                    theme::current().warning,
                                    format!("references: {err}"),
                                );
                                self.set_status("No se pudieron obtener las referencias");
                            }
                        }
                    }
                    Pending::Format { path } => match result {
                        Ok(value) => {
                            let parsed = format_result(&value);
                            if !parsed.ok {
                                let message = match parsed.reason.as_deref() {
                                    Some("notInWorkspace") => {
                                        "El archivo no pertenece al proyecto cargado en Roslyn"
                                            .to_string()
                                    }
                                    Some(other) => {
                                        format!("No se pudo dar formato al documento: {other}")
                                    }
                                    None => "No se pudo dar formato al documento".to_string(),
                                };
                                self.set_status(message);
                                return;
                            }
                            if !parsed.changed {
                                self.set_status("El documento ya tiene el formato correcto");
                                return;
                            }
                            let Some(text) = parsed.text else {
                                self.set_status("Roslyn no devolvió el texto formateado");
                                return;
                            };
                            let key = solution::path_key(&path);
                            let Some(idx) = self
                                .docs
                                .iter()
                                .position(|doc| solution::path_key(&doc.path) == key)
                            else {
                                self.set_status("El documento ya no está abierto");
                                return;
                            };
                            if self.docs[idx].text() == text {
                                self.set_status("El documento ya tiene el formato correcto");
                                return;
                            }
                            let (line, col) = {
                                let doc = &self.docs[idx];
                                doc.char_to_line_col(doc.cursor)
                            };
                            {
                                let doc = &mut self.docs[idx];
                                let len = doc.len_chars();
                                doc.replace_range(0, len, &text);
                                let target = doc.line_col_to_char(line, col);
                                doc.set_cursor(target, false);
                            }
                            self.highlight_key = None;
                            self.invalidate_completion();
                            self.send_document(path.clone());
                            self.scroll_to_cursor = true;
                            self.set_status("Formato aplicado al documento");
                            if self.active == Some(idx) {
                                ctx.memory_mut(|m| {
                                    m.request_focus(egui::Id::new("vcs_code_editor"))
                                });
                            }
                            ctx.request_repaint();
                        }
                        Err(err) => {
                            self.log(
                                LogSource::Roslyn,
                                theme::current().warning,
                                format!("formatting: {err}"),
                            );
                            self.set_status("No se pudo dar formato al documento");
                        }
                    },
                    Pending::Cleanup { path } => match result {
                        Ok(value) => {
                            let parsed = format_result(&value);
                            if !parsed.ok {
                                let msg = parsed
                                    .reason
                                    .unwrap_or_else(|| "No se pudo limpiar el documento".into());
                                self.notify_status(msg);
                                return;
                            }
                            if !parsed.changed {
                                self.notify_status("Sin cambios que aplicar");
                                return;
                            }
                            let Some(text) = parsed.text else {
                                return;
                            };
                            let key = solution::path_key(&path);
                            if let Some(idx) = self
                                .docs
                                .iter()
                                .position(|doc| solution::path_key(&doc.path) == key)
                            {
                                let (line, col) = self.docs[idx].char_to_line_col(self.docs[idx].cursor);
                                {
                                    let doc = &mut self.docs[idx];
                                    let len = doc.len_chars();
                                    doc.replace_range(0, len, &text);
                                    let target = doc.line_col_to_char(line, col);
                                    doc.set_cursor(target, false);
                                }
                                self.highlight_key = None;
                                self.invalidate_completion();
                                self.send_document(path);
                                self.notify_status("Limpieza de código aplicada");
                            }
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("cleanup: {err}"));
                            self.notify_status("No se pudo limpiar el documento");
                        }
                    },
                    Pending::CodeActions { line } => match result {
                        Ok(value) => {
                            let parsed: vcs_csharp::CodeActionsResult =
                                serde_json::from_value(value).unwrap_or_default();
                            if parsed.actions.is_empty() {
                                self.code_actions_menu = None;
                                self.notify_status("No hay acciones rápidas en esta línea");
                            } else {
                                self.code_actions_menu = Some((line, parsed.actions));
                            }
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("codeAction: {err}"));
                            self.notify_status("No se pudieron obtener acciones rápidas");
                        }
                    },
                    Pending::PrepareRename {
                        path,
                        line,
                        character,
                    } => match result {
                        Ok(value) => {
                            let parsed: vcs_csharp::PrepareRenameResult =
                                serde_json::from_value(value).unwrap_or_default();
                            if !parsed.ok {
                                let msg = parsed
                                    .reason
                                    .unwrap_or_else(|| "No se puede renombrar este símbolo".into());
                                self.notify_status(msg);
                                return;
                            }
                            self.rename_symbol = Some(RenameSymbolState {
                                path,
                                line,
                                character,
                                name: parsed.placeholder.unwrap_or_default(),
                                error: None,
                                select_pending: true,
                            });
                            self.open_dialog(Dialog::RenameSymbol);
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("prepareRename: {err}"));
                            self.notify_status("No se pudo preparar el renombrado");
                        }
                    },
                    Pending::RenameSymbol => match result {
                        Ok(value) => {
                            let parsed: vcs_csharp::RenameResult =
                                serde_json::from_value(value).unwrap_or_default();
                            if !parsed.ok {
                                let msg = parsed
                                    .reason
                                    .unwrap_or_else(|| "No se pudo renombrar el símbolo".into());
                                self.notify_status(msg);
                                return;
                            }
                            self.apply_file_edits_batch(&parsed.files, "Renombrado de símbolo", ctx);
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("rename: {err}"));
                            self.notify_status("No se pudo renombrar el símbolo");
                        }
                    },
                    Pending::PeekDefinition => match result {
                        Ok(value) => {
                            let parsed = definition_result(&value);
                            if let Some(location) = parsed.locations.first() {
                                let path = PathBuf::from(&location.path);
                                let name = path
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| location.path.clone());
                                let content = std::fs::read_to_string(&path).unwrap_or_default();
                                let source_lines: Vec<&str> = content.lines().collect();
                                let first = location.line.saturating_sub(2).min(source_lines.len());
                                let end = (location.line + 18).min(source_lines.len());
                                let lines: Vec<String> = if first < end {
                                    source_lines[first..end]
                                        .iter()
                                        .map(|line| (*line).to_string())
                                        .collect()
                                } else {
                                    vec![String::new()]
                                };
                                let highlight = if content.is_empty() {
                                    None
                                } else {
                                    let doc = Document::from_text(path.clone(), &content);
                                    Some(self.highlighter.highlight(&doc))
                                };
                                self.peek = Some(PeekState {
                                    title: format!("{name}:{}", location.line + 1),
                                    path,
                                    line: location.line,
                                    first_line: first,
                                    lines,
                                    highlight,
                                });
                            } else if parsed.metadata {
                                let sym = parsed.symbol.unwrap_or_else(|| "El símbolo".into());
                                self.notify_status(format!("«{sym}» está definido en metadatos"));
                            } else {
                                self.notify_status("No se encontró la definición");
                            }
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("peek definition: {err}"));
                            self.notify_status("No se pudo obtener la definición");
                        }
                    },
                    Pending::IncomingCalls => match result {
                        Ok(value) => {
                            let parsed: vcs_csharp::CallHierarchyResult =
                                serde_json::from_value(value).unwrap_or_default();
                            self.call_hierarchy.symbol = parsed.symbol;
                            self.call_hierarchy.incoming = parsed.calls;
                            self.call_hierarchy.reason = parsed.reason;
                            self.bottom_tab = BottomTab::CallHierarchy;
                            self.bottom_visible = true;
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("incomingCalls: {err}"));
                        }
                    },
                    Pending::OutgoingCalls => match result {
                        Ok(value) => {
                            let parsed: vcs_csharp::CallHierarchyResult =
                                serde_json::from_value(value).unwrap_or_default();
                            if self.call_hierarchy.symbol.is_none() {
                                self.call_hierarchy.symbol = parsed.symbol;
                            }
                            self.call_hierarchy.outgoing = parsed.calls;
                        }
                        Err(err) => {
                            self.log(LogSource::Roslyn, theme::current().warning, format!("outgoingCalls: {err}"));
                        }
                    },
                }
            }
            SidecarEvent::Notification { method, params } => match method.as_str() {
                "textDocument/publishDiagnostics" => {
                    let path = params
                        .get("path")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    let diags: Vec<Diagnostic> = params
                        .get("diagnostics")
                        .and_then(|value| serde_json::from_value(value.clone()).ok())
                        .unwrap_or_default();
                    self.diagnostics.insert(solution::path_key(Path::new(path)), diags);
                }
                "window/logMessage" => {
                    let level = params
                        .get("level")
                        .and_then(Value::as_str)
                        .unwrap_or("info");
                    let message = params
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or_default();
                    self.log(
                        LogSource::Roslyn,
                        theme::current().text_dim,
                        format!("[roslyn/{level}] {message}"),
                    );
                }
                _ => {}
            },
            SidecarEvent::Exited => {
                self.sidecar_status = "Roslyn: finalizado".into();
                self.workspace_loaded = false;
                self.sidecar = None;
                self.log(
                    LogSource::Roslyn,
                    theme::current().warning,
                    "El sidecar Roslyn terminó inesperadamente",
                );
            }
        }
    }

    fn handle_runner_event(&mut self, event: RunnerEvent, ctx: &egui::Context) {
        match event {
            RunnerEvent::Started { .. } => {}
            RunnerEvent::Output {
                kind, line, stderr, ..
            } => self.handle_job_output(kind, line, stderr),
            RunnerEvent::Finished {
                job,
                kind,
                label,
                code,
                success,
                cancelled,
            } => self.handle_job_finished(job, kind, label, code, success, cancelled, ctx),
        }
    }

    fn handle_job_output(&mut self, kind: JobKind, line: String, stderr: bool) {
        let source = LogSource::for_job(kind);
        match kind {
            JobKind::Audit => {
                self.audit_buffer.push_str(&line);
                self.audit_buffer.push('\n');
                if stderr {
                    self.log_process_line(source, theme::current().warning, &line);
                }
                return;
            }
            JobKind::AvdList => {
                self.avd_buffer.push_str(&line);
                self.avd_buffer.push('\n');
                return;
            }
            JobKind::GitStatus => {
                self.git_status_buffer.push_str(&line);
                self.git_status_buffer.push('\n');
                return;
            }
            JobKind::UpdateCheck => {
                self.update_check_buffer.push_str(&line);
                self.update_check_buffer.push('\n');
                return;
            }
            JobKind::UpdateFetch => {
                self.update_fetch_buffer.push_str(&line);
                self.update_fetch_buffer.push('\n');
                return;
            }
            JobKind::Run => self.observe_run_output(&line),
            JobKind::Publish => {
                self.publish_buffer.push_str(&line);
                self.publish_buffer.push('\n');
            }
            _ => {}
        }
        if line.trim().is_empty() {
            return;
        }
        if matches!(
            kind,
            JobKind::Build | JobKind::Rebuild | JobKind::Test | JobKind::Publish
        ) {
            if let Some(diag) = runner::parse_build_line(&line) {
                self.build_diags.push(diag);
                if self.build_diags.len() > 500 {
                    self.build_diags.remove(0);
                }
            }
        }
        let color = process_line_color(kind, &line, stderr);
        self.log_process_line(source, color, &line);
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_job_finished(
        &mut self,
        job: u64,
        kind: JobKind,
        label: String,
        code: Option<i32>,
        success: bool,
        cancelled: bool,
        ctx: &egui::Context,
    ) {
        let source = LogSource::for_job(kind);
        let git_not_repo = matches!(kind, JobKind::GitStatus)
            && !cancelled
            && !success
            && is_git_not_repo_failure(code, &self.git_status_buffer);
        let quiet = matches!(
            kind,
            JobKind::UpdateCheck | JobKind::UpdateFetch | JobKind::UpdateBuild
        );
        if !quiet {
            if cancelled {
                self.log(source, theme::current().warning, format!("{label}: cancelado"));
            } else if success {
                self.log(source, theme::current().success, format!("{label}: completado correctamente"));
            } else if !git_not_repo {
                let code_text = code
                    .map(|c| format!(" (código {c})"))
                    .unwrap_or_default();
                self.log(
                    source,
                    theme::current().error,
                    format!("{label}: finalizó con errores{code_text}"),
                );
            }
        }

        match kind {
            JobKind::Build => {
                if !success {
                    self.build_then_run = false;
                    self.debug_build_pending = None;
                    if !cancelled {
                        self.show_errors();
                        self.set_status("Compilación con errores");
                    }
                } else if let Some(project) = self.debug_build_pending.take() {
                    self.launch_debug_session(project, ctx);
                } else if self.build_then_run {
                    self.build_then_run = false;
                    self.spawn_run_job();
                } else {
                    self.set_status("Compilación correcta");
                }
            }
            JobKind::Publish => self.finish_publish(success, cancelled),
            JobKind::Rebuild => {
                if success {
                    self.set_status("Recompilación correcta");
                } else if !cancelled {
                    self.show_errors();
                    self.set_status("Recompilación con errores");
                }
            }
            JobKind::Clean => {
                self.set_status(if success {
                    "Limpieza completada"
                } else {
                    "Error al limpiar la solución"
                });
            }
            JobKind::Test => {
                self.set_status(if success {
                    "Pruebas completadas correctamente"
                } else {
                    "Las pruebas detectaron errores"
                });
            }
            JobKind::Run => {
                self.run_browser = None;
                if cancelled {
                    self.set_status("Ejecución detenida");
                } else if success {
                    self.set_status("Ejecución finalizada");
                } else {
                    self.set_status(format!(
                        "La aplicación finalizó con código {}",
                        code.unwrap_or(-1)
                    ));
                }
            }
            JobKind::Audit => self.finish_audit(success, cancelled),
            JobKind::Restore => {
                if success {
                    self.set_status("Paquetes NuGet restaurados");
                    self.spawn_audit();
                } else {
                    self.set_status("Error al restaurar los paquetes NuGet");
                }
            }
            JobKind::Outdated => {
                if success {
                    self.set_status("Lista de paquetes desactualizados actualizada");
                    self.show_output();
                }
            }
            JobKind::PackageUpdate => {
                if success {
                    self.refresh_after_audit = true;
                    self.log(
                        LogSource::Audit,
                        theme::current().text_dim,
                        "Paquete actualizado. Volviendo a analizar las vulnerabilidades…",
                    );
                    self.spawn_audit();
                } else {
                    self.set_status("No se pudo actualizar el paquete");
                }
            }
            JobKind::WorkloadInstall => {
                self.set_status(if success {
                    "Carga de trabajo MAUI instalada correctamente"
                } else {
                    "No se pudo instalar la carga de trabajo MAUI"
                });
            }
            JobKind::AndroidDependencies => {
                self.set_status(if success {
                    "Herramientas de Android instaladas"
                } else {
                    "No se pudieron instalar las herramientas de Android"
                });
                if success {
                    self.spawn_avd_list();
                }
            }
            JobKind::EmulatorCreate => {
                self.set_status(if success {
                    "Emulador creado correctamente"
                } else {
                    "No se pudo crear el emulador"
                });
                if success {
                    self.spawn_avd_list();
                }
            }
            JobKind::EmulatorStart => {
                self.set_status(if cancelled {
                    "Emulador cerrado"
                } else if success {
                    "Emulador finalizado"
                } else {
                    "El emulador finalizó con errores"
                });
            }
            JobKind::AvdList => {
                self.avd_list_job = None;
                let buffer = std::mem::take(&mut self.avd_buffer);
                self.avds = buffer
                    .lines()
                    .map(str::trim)
                    .filter(|line| {
                        !line.is_empty()
                            && !line.starts_with('[')
                            && !line.starts_with("theme::current().info")
                            && !line.starts_with("theme::current().warning")
                    })
                    .map(str::to_string)
                    .collect();
            }
            JobKind::GitStatus => self.finish_git_status(success),
            JobKind::GitInit
            | JobKind::GitAdd
            | JobKind::GitCommit
            | JobKind::GitPull
            | JobKind::GitPush => {
                if success {
                    match kind {
                        JobKind::GitInit => {
                            self.set_status("Repositorio Git inicializado");
                        }
                        JobKind::GitAdd => {
                            self.set_status("Cambios preparados para confirmación");
                        }
                        JobKind::GitCommit => {
                            self.set_status("Cambios confirmados en Git");
                            self.git_commit_message.clear();
                        }
                        JobKind::GitPull => {
                            if self.workspace.is_some() {
                                self.refresh_solution_metadata();
                            }
                            self.set_status("Cambios actualizados desde el remoto");
                        }
                        JobKind::GitPush => {
                            self.set_status("Cambios insertados en el remoto");
                        }
                        _ => {}
                    }
                } else {
                    self.set_status(format!("Git: {label} falló"));
                }
                if let Some(root) = self.workspace_root() {
                    self.spawn_git_status(root);
                }
            }
            JobKind::ProjectCreate => self.advance_project_create(job, success, ctx),
            JobKind::GitClone => self.finish_clone(job, success, ctx),
            JobKind::UpdateCheck => self.finish_update_check(success, cancelled),
            JobKind::UpdateFetch => self.finish_update_fetch(success, cancelled),
            JobKind::UpdateBuild => {}
            JobKind::Other => {}
        }
    }

    fn finish_audit(&mut self, success: bool, cancelled: bool) {
        self.audit_job = None;
        let output = std::mem::take(&mut self.audit_buffer);
        if let Some(ws) = self.workspace.as_mut() {
            ws.audit_running = false;
        }
        if cancelled {
            return;
        }
        let packages = runner::parse_vulnerabilities(&output);
        let has_json = output.contains("\"projects\"");
        if !success && !has_json && packages.is_empty() {
            self.log(
                LogSource::Audit,
                theme::current().error,
                "No se pudo completar la auditoría de paquetes NuGet",
            );
            self.set_status("Error en la auditoría NuGet");
            return;
        }
        let unique_ids: HashSet<String> = packages.iter().map(|p| p.id.to_lowercase()).collect();
        let unique_count = unique_ids.len();
        if let Some(ws) = self.workspace.as_mut() {
            ws.vulnerable = packages;
            ws.audit_done = true;
        }
        let refresh = self.refresh_after_audit;
        self.refresh_after_audit = false;
        if refresh {
            self.refresh_solution_metadata();
        } else {
            self.rebuild_tree();
        }
        if unique_count == 0 {
            self.log(
                LogSource::Audit,
                theme::current().success,
                "Auditoría NuGet: no se encontraron paquetes vulnerables conocidos",
            );
            self.set_status("Auditoría NuGet completada: sin vulnerabilidades conocidas");
        } else {
            self.log(
                LogSource::Audit,
                theme::current().warning,
                format!(
                    "Auditoría NuGet: {unique_count} paquete(s) con vulnerabilidades conocidas. Revisa Herramientas > Administrar paquetes NuGet."
                ),
            );
            self.set_status(format!(
                "Atención: {unique_count} paquete(s) con vulnerabilidades conocidas"
            ));
            self.show_errors();
        }
    }
}

// ---------------------------------------------------------------------- main frame & chrome

impl App {
    fn refresh_workspace(&mut self, _ctx: &egui::Context) {
        let Some(open_path) = self.workspace.as_ref().map(|ws| ws.open_path.clone()) else {
            return;
        };
        let discovered = SolutionInfo::discover(&open_path);
        if let Some(ws) = self.workspace.as_mut() {
            if let Some(sol) = discovered {
                ws.root = sol.root.clone();
                ws.has_packages = sol.projects.iter().any(|p| !p.packages.is_empty());
                ws.solution = Some(sol);
            }
            if let Some(sol) = &ws.solution {
                ws.tree = solution::build_solution_tree(sol);
            } else {
                ws.tree = solution::build_filesystem_tree(&ws.root);
            }
            let ids: HashSet<String> = ws
                .vulnerable
                .iter()
                .map(|pkg| pkg.id.to_lowercase())
                .collect();
            solution::apply_vulnerabilities(&mut ws.tree, &ids);
        }
        if let Some(ws) = &self.workspace {
            self.explorer.reset_for(&ws.tree);
        }
        let message = self
            .workspace
            .as_ref()
            .map(|ws| format!("Explorador actualizado: {}", ws.root.display()));
        if let Some(message) = message {
            self.log(LogSource::App, theme::current().text_dim, message);
        }
        if let Some(root) = self.workspace_root() {
            self.spawn_git_status(root);
        }
        if self
            .workspace
            .as_ref()
            .map(|ws| ws.has_packages)
            .unwrap_or(false)
        {
            self.spawn_audit();
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let cmd = egui::Modifiers {
            command: true,
            ..Default::default()
        };
        let cmd_shift = egui::Modifiers {
            command: true,
            shift: true,
            ..Default::default()
        };
        let cmd_alt = egui::Modifiers {
            command: true,
            alt: true,
            ..Default::default()
        };
        let shift = egui::Modifiers {
            shift: true,
            ..Default::default()
        };
        let now = Instant::now();
        if let Some(started) = self.chord_prefix {
            if now.duration_since(started) > Duration::from_secs(3) {
                self.chord_prefix = None;
            }
        }
        let chord_active = self.chord_prefix.is_some();
        let mut chord_k = false;
        let mut chord_d = false;
        let mut chord_t = false;
        let mut other_key = false;
        let mut focus_search = false;
        let mut focus_chat = false;
        ctx.input_mut(|input| {
            let mut check = |modifiers: egui::Modifiers, key: egui::Key, action: UiAction| {
                if input.consume_shortcut(&egui::KeyboardShortcut::new(modifiers, key)) {
                    actions.push(action);
                }
            };
            check(cmd, egui::Key::O, UiAction::OpenFile);
            check(cmd_shift, egui::Key::O, UiAction::OpenSolution);
            check(cmd_alt, egui::Key::O, UiAction::OpenFolder);
            check(cmd_shift, egui::Key::N, UiAction::NewProject);
            check(cmd, egui::Key::S, UiAction::Save);
            check(cmd_alt, egui::Key::S, UiAction::SaveAs);
            check(cmd_shift, egui::Key::S, UiAction::SaveAll);
            check(cmd, egui::Key::W, UiAction::CloseTab);
            check(cmd_shift, egui::Key::W, UiAction::CloseSolution);
            check(cmd, egui::Key::F, UiAction::Find);
            check(cmd, egui::Key::H, UiAction::Replace);
            check(egui::Modifiers::NONE, egui::Key::F3, UiAction::FindNext);
            check(shift, egui::Key::F3, UiAction::FindPrevious);
            check(egui::Modifiers::NONE, egui::Key::F12, UiAction::GoToDefinition);
            check(egui::Modifiers::ALT, egui::Key::F12, UiAction::PeekDefinition);
            check(shift, egui::Key::F12, UiAction::FindReferences);
            check(cmd, egui::Key::Period, UiAction::CodeActions);
            check(egui::Modifiers::NONE, egui::Key::F2, UiAction::RenameSymbol);
            check(cmd, egui::Key::G, UiAction::GoToLine);
            check(cmd, egui::Key::Space, UiAction::RequestCompletion);
            check(cmd_shift, egui::Key::B, UiAction::Build);
            check(cmd_shift, egui::Key::P, UiAction::Publish);
            let debug_stopped = self
                .debugger
                .as_ref()
                .map(|s| s.is_stopped())
                .unwrap_or(false);
            if debug_stopped {
                check(egui::Modifiers::NONE, egui::Key::F5, UiAction::DebugContinue);
            } else {
                check(egui::Modifiers::NONE, egui::Key::F5, UiAction::DebugStart);
            }
            check(cmd, egui::Key::F5, UiAction::Run);
            check(shift, egui::Key::F5, UiAction::Stop);
            check(cmd_shift, egui::Key::F5, UiAction::DebugStopAll);
            check(egui::Modifiers::NONE, egui::Key::F9, UiAction::ToggleBreakpoint);
            if debug_stopped {
                check(egui::Modifiers::NONE, egui::Key::F10, UiAction::DebugStepOver);
                check(egui::Modifiers::NONE, egui::Key::F11, UiAction::DebugStepInto);
                check(shift, egui::Key::F11, UiAction::DebugStepOut);
            }
            check(cmd_alt, egui::Key::L, UiAction::FocusExplorer);
            check(cmd_shift, egui::Key::E, UiAction::ToggleErrors);
            check(cmd_shift, egui::Key::U, UiAction::ToggleOutput);
            check(cmd, egui::Key::Tab, UiAction::NextTab);
            check(cmd_shift, egui::Key::Tab, UiAction::PrevTab);
            check(cmd, egui::Key::PageDown, UiAction::NextTab);
            check(cmd, egui::Key::PageUp, UiAction::PrevTab);
            if input.consume_shortcut(&egui::KeyboardShortcut::new(cmd, egui::Key::Q)) {
                focus_search = true;
            }
            if input.consume_shortcut(&egui::KeyboardShortcut::new(cmd_alt, egui::Key::C)) {
                focus_chat = true;
            }
            if input.consume_shortcut(&egui::KeyboardShortcut::new(cmd, egui::Key::K)) {
                chord_k = true;
            }
            if chord_active
                && input.consume_shortcut(&egui::KeyboardShortcut::new(cmd, egui::Key::D))
            {
                chord_d = true;
            }
            if chord_active
                && input.consume_shortcut(&egui::KeyboardShortcut::new(cmd, egui::Key::T))
            {
                chord_t = true;
            }
            other_key = input
                .events
                .iter()
                .any(|event| matches!(event, egui::Event::Key { pressed: true, .. }));
        });
        if chord_k {
            self.chord_prefix = Some(now);
            self.set_status("Ctrl+K: pulsa Ctrl+D (formato) o Ctrl+T (jerarquía de llamadas)");
        } else if chord_d {
            self.chord_prefix = None;
            actions.push(UiAction::FormatDocument);
        } else if chord_t {
            self.chord_prefix = None;
            actions.push(UiAction::CallHierarchy);
        } else if chord_active && other_key {
            self.chord_prefix = None;
        }
        if focus_search {
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_toolbar_search")));
        }
        if focus_chat && self.explorer.active_tab == PanelTab::Chat {
            self.chat.focus_input = true;
        }
    }

    fn show_menu_bar(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let maximized = is_maximized(ctx);
        egui::TopBottomPanel::top("vcs_menu")
            .exact_height(MENU_BAR_HEIGHT)
            .frame(
                egui::Frame::NONE.fill(theme::current().menu_bg).inner_margin(egui::Margin {
                    left: 6,
                    right: 0,
                    top: 0,
                    bottom: 0,
                }),
            )
            .show(ctx, |ui| {
                let row_rect = ui.max_rect();
                let controls_left =
                    (row_rect.right() - TITLE_BUTTON_WIDTH * 3.0).max(row_rect.left());
                let controls_rect = Rect::from_min_max(
                    Pos2::new(controls_left, row_rect.min.y),
                    row_rect.max,
                );
                let bar_rect =
                    Rect::from_min_max(row_rect.min, Pos2::new(controls_left, row_rect.max.y));

                let mut bar_ui = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("vcs_menu_bar")
                        .max_rect(bar_rect)
                        .layout(Layout::left_to_right(Align::Center)),
                );
                bar_ui.set_clip_rect(bar_rect);
                // Opciones de menú estilo VS Code: píldora redondeada de 28 px
                // centrada en la barra, con margen entre opciones, texto tenue
                // en reposo y fondo gris suave al pasar el ratón. El relleno
                // superior e inferior del texto es el doble que antes (3 → 6 px).
                bar_ui.spacing_mut().interact_size.y = 28.0;
                bar_ui.spacing_mut().button_padding = Vec2::new(8.0, 6.0);
                {
                    let visuals = bar_ui.visuals_mut();
                    visuals.override_text_color = None;
                    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
                    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
                    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
                    visuals.widgets.inactive.fg_stroke =
                        Stroke::new(1.0_f32, theme::current().menu_text);
                    visuals.widgets.hovered.weak_bg_fill = theme::current().menu_item_hover;
                    visuals.widgets.hovered.bg_fill = theme::current().menu_item_hover;
                    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
                    visuals.widgets.hovered.fg_stroke =
                        Stroke::new(1.0_f32, theme::current().text_bright);
                    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(5);
                    visuals.widgets.open.weak_bg_fill = theme::current().menu_item_hover;
                    visuals.widgets.open.bg_stroke = Stroke::NONE;
                    visuals.widgets.open.fg_stroke =
                        Stroke::new(1.0_f32, theme::current().text_bright);
                    visuals.widgets.open.corner_radius = egui::CornerRadius::same(5);
                }

                let mut menus_right = bar_rect.left();
                egui::menu::bar(&mut bar_ui, |ui| {
                    // Icono de la app (icon.png) en la barra de menús del IDE:
                    // 40 % más pequeño que antes (11 px de alto en lugar de 18)
                    // con margen a ambos lados para que no quede pegado a «Archivo»
                    // ni al borde de la ventana.
                    let logo_h = 11.0;
                    let logo_pad = 8.0;
                    let logo_w = self
                        .launch_logo
                        .as_ref()
                        .map(|texture| {
                            let size = texture.size_vec2();
                            if size.y > 0.0 {
                                (logo_h * size.x / size.y).clamp(0.0, 60.0)
                            } else {
                                logo_h
                            }
                        })
                        .unwrap_or(logo_h);
                    let (logo_rect, _) = ui.allocate_exact_size(
                        Vec2::new(logo_w + logo_pad * 2.0, logo_h),
                        Sense::click(),
                    );
                    menus_right = menus_right.max(logo_rect.right());
                    let image_rect = Rect::from_min_size(
                        Pos2::new(logo_rect.min.x + logo_pad, logo_rect.min.y),
                        Vec2::new(logo_w, logo_h),
                    );
                    if let Some(texture) = self.launch_logo.as_ref() {
                        ui.painter().image(
                            texture.id(),
                            image_rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    } else {
                        icons::paint(ui.painter(), image_rect, Icon::VSLogo, theme::current().accent);
                    }
                    tracked_menu_button(ui, RichText::new("Archivo").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(290.0);
                        menu_action(ui, "Nuevo proyecto...", "Ctrl+Shift+N", UiAction::NewProject, actions);
                        menu_action(ui, "Abrir archivo...", "Ctrl+O", UiAction::OpenFile, actions);
                        menu_action(ui, "Abrir proyecto o solución...", "Ctrl+Shift+O", UiAction::OpenSolution, actions);
                        menu_action(ui, "Abrir carpeta local...", "Ctrl+Alt+O", UiAction::OpenFolder, actions);
                        menu_action(ui, "Clonar repositorio...", "", UiAction::CloneRepo, actions);
                        ui.separator();
                        menu_action(ui, "Guardar", "Ctrl+S", UiAction::Save, actions);
                        menu_action(ui, "Guardar como...", "Ctrl+Alt+S", UiAction::SaveAs, actions);
                        menu_action(ui, "Guardar todo", "Ctrl+Shift+S", UiAction::SaveAll, actions);
                        ui.separator();
                        menu_action(ui, "Cerrar pestaña", "Ctrl+W", UiAction::CloseTab, actions);
                        menu_action(ui, "Cerrar solución", "Ctrl+Shift+W", UiAction::CloseSolution, actions);
                        ui.separator();
                        menu_action(ui, "Salir", "Alt+F4", UiAction::Exit, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Editar").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(290.0);
                        menu_action(ui, "Deshacer", "Ctrl+Z", UiAction::Undo, actions);
                        menu_action(ui, "Rehacer", "Ctrl+Y", UiAction::Redo, actions);
                        ui.separator();
                        menu_action(ui, "Cortar", "Ctrl+X", UiAction::Cut, actions);
                        menu_action(ui, "Copiar", "Ctrl+C", UiAction::Copy, actions);
                        menu_action(ui, "Pegar", "Ctrl+V", UiAction::Paste, actions);
                        menu_action(ui, "Seleccionar todo", "Ctrl+A", UiAction::SelectAll, actions);
                        ui.separator();
                        menu_action(ui, "Buscar...", "Ctrl+F", UiAction::Find, actions);
                        menu_action(ui, "Reemplazar...", "Ctrl+H", UiAction::Replace, actions);
                        menu_action(ui, "Buscar siguiente", "F3", UiAction::FindNext, actions);
                        menu_action(ui, "Buscar anterior", "Shift+F3", UiAction::FindPrevious, actions);
                        ui.separator();
                        menu_action(ui, "Ir a definición", "F12", UiAction::GoToDefinition, actions);
                        menu_action(ui, "Ver definición (Peek)", "Alt+F12", UiAction::PeekDefinition, actions);
                        menu_action(ui, "Buscar todas las referencias", "Shift+F12", UiAction::FindReferences, actions);
                        menu_action(ui, "Jerarquía de llamadas", "Ctrl+K, Ctrl+T", UiAction::CallHierarchy, actions);
                        ui.separator();
                        menu_action(ui, "Acciones rápidas…", "Ctrl+.", UiAction::CodeActions, actions);
                        menu_action(ui, "Cambiar nombre…", "F2", UiAction::RenameSymbol, actions);
                        menu_action(ui, "Dar formato al documento", "Ctrl+K, Ctrl+D", UiAction::FormatDocument, actions);
                        menu_action(ui, "Limpieza de código", "", UiAction::CleanupDocument, actions);
                        menu_action(ui, "Ir a...", "Ctrl+G", UiAction::GoToLine, actions);
                        ui.separator();
                        menu_action(ui, "Comentar o quitar comentario", "Ctrl+/", UiAction::ToggleComment, actions);
                        menu_action(ui, "Duplicar línea", "Ctrl+D", UiAction::DuplicateLine, actions);
                        menu_action(ui, "Eliminar línea", "Ctrl+Shift+K", UiAction::DeleteLine, actions);
                        ui.separator();
                        menu_action(ui, "IntelliSense: completar palabra", "Ctrl+Space", UiAction::RequestCompletion, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Ver").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(280.0);
                        menu_action(ui, "Explorador de soluciones", "Ctrl+Alt+L", UiAction::FocusExplorer, actions);
                        menu_action(ui, "Lista de errores", "Ctrl+Shift+E", UiAction::ToggleErrors, actions);
                        menu_action(ui, "Salida", "Ctrl+Shift+U", UiAction::ToggleOutput, actions);
                        menu_action(ui, "Limpiar salida", "", UiAction::ClearOutput, actions);
                        ui.separator();
                        menu_action(
                            ui,
                            "Quitar todos los puntos de interrupción",
                            "",
                            UiAction::ClearAllBreakpoints,
                            actions,
                        );
                        ui.separator();
                        menu_action(ui, "Plegar todo", "", UiAction::FoldAll, actions);
                        menu_action(ui, "Desplegar todo", "", UiAction::UnfoldAll, actions);
                        ui.separator();
                        menu_action(ui, "Ventana de inicio", "", UiAction::OpenStartWindow, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Git").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(290.0);
                        menu_action(ui, "Cambios y estado de Git...", "", UiAction::OpenGit, actions);
                        ui.separator();
                        menu_action(ui, "Inicializar repositorio", "", UiAction::GitInit, actions);
                        menu_action(ui, "Preparar todo (git add -A)", "", UiAction::GitAdd, actions);
                        menu_action(ui, "Confirmar cambios...", "", UiAction::GitCommit, actions);
                        menu_action(ui, "Actualizar (git pull)", "", UiAction::GitPull, actions);
                        menu_action(ui, "Insertar (git push)", "", UiAction::GitPush, actions);
                        ui.separator();
                        menu_action(ui, "Clonar repositorio...", "", UiAction::CloneRepo, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Proyecto").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(300.0);
                        menu_action(ui, "Nuevo proyecto...", "Ctrl+Shift+N", UiAction::NewProject, actions);
                        ui.separator();
                        menu_action(ui, "Administrar paquetes NuGet...", "", UiAction::OpenNuGet, actions);
                        menu_action(ui, "Restaurar paquetes NuGet", "", UiAction::RestorePackages, actions);
                        menu_action(ui, "Buscar actualizaciones de paquetes", "", UiAction::OutdatedPackages, actions);
                        menu_action(ui, "Analizar vulnerabilidades NuGet", "", UiAction::AuditPackages, actions);
                        ui.separator();
                        menu_action(ui, "Instalar carga de trabajo MAUI", "", UiAction::InstallMaui, actions);
                        menu_action(ui, "Emulador de Android...", "", UiAction::OpenEmulator, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Compilar").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(280.0);
                        menu_action(ui, "Compilar solución", "Ctrl+Shift+B", UiAction::Build, actions);
                        menu_action(ui, "Recompilar solución", "", UiAction::Rebuild, actions);
                        menu_action(ui, "Limpiar solución", "", UiAction::Clean, actions);
                        ui.separator();
                        menu_action(ui, "Publicar solución", "Ctrl+Shift+P", UiAction::Publish, actions);
                        ui.separator();
                        menu_action(ui, "Ejecutar pruebas", "", UiAction::Test, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Depurar").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(300.0);
                        let debugging = self.debugger.is_some();
                        let stopped = self
                            .debugger
                            .as_ref()
                            .map(|s| s.is_stopped())
                            .unwrap_or(false);
                        menu_action(ui, "Iniciar depuración", "F5", UiAction::DebugStart, actions);
                        menu_action(ui, "Iniciar sin depurar", "Ctrl+F5", UiAction::Run, actions);
                        ui.separator();
                        ui.add_enabled_ui(stopped, |ui| {
                            menu_action(ui, "Continuar", "F5", UiAction::DebugContinue, actions);
                            menu_action(ui, "Paso sobre", "F10", UiAction::DebugStepOver, actions);
                            menu_action(ui, "Paso dentro", "F11", UiAction::DebugStepInto, actions);
                            menu_action(ui, "Paso fuera", "Shift+F11", UiAction::DebugStepOut, actions);
                        });
                        ui.add_enabled_ui(debugging, |ui| {
                            menu_action(ui, "Detener depuración", "Shift+F5", UiAction::Stop, actions);
                            menu_action(ui, "Detener todo", "Ctrl+Shift+F5", UiAction::DebugStopAll, actions);
                        });
                        ui.separator();
                        ui.add_enabled_ui(stopped, |ui| {
                            menu_action(ui, "Aplicar cambios (Hot Reload)", "", UiAction::HotReload, actions);
                        });
                        ui.separator();
                        menu_action(
                            ui,
                            "Alternar punto de interrupción",
                            "F9",
                            UiAction::ToggleBreakpoint,
                            actions,
                        );
                    });
                    tracked_menu_button(ui, RichText::new("Prueba").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(270.0);
                        menu_action(ui, "Ejecutar todas las pruebas", "", UiAction::Test, actions);
                        menu_action(ui, "Ejecutar pruebas de la solución", "", UiAction::Test, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Analizar").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(310.0);
                        menu_action(ui, "Analizar vulnerabilidades NuGet", "", UiAction::AuditPackages, actions);
                        menu_action(ui, "Ver vulnerabilidades...", "", UiAction::OpenNuGet, actions);
                        menu_action(ui, "Buscar paquetes desactualizados", "", UiAction::OutdatedPackages, actions);
                        ui.separator();
                        menu_action(ui, "Restaurar paquetes NuGet", "", UiAction::RestorePackages, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Herramientas").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(320.0);
                        menu_action(ui, "Administrar paquetes NuGet...", "", UiAction::OpenNuGet, actions);
                        ui.separator();
                        menu_action(ui, "Emulador de Android...", "", UiAction::OpenEmulator, actions);
                        menu_action(ui, "Instalar herramientas de Android (SDK)", "", UiAction::InstallAndroidTools, actions);
                        menu_action(ui, "Instalar carga de trabajo MAUI", "", UiAction::InstallMaui, actions);
                        ui.separator();
                        ui.menu_button("Configuración de compilación", |ui| {
                            if ui.selectable_label(self.config == "Debug", "Debug").clicked() {
                                self.config = "Debug".into();
                                ui.close_menu();
                            }
                            if ui.selectable_label(self.config == "Release", "Release").clicked() {
                                self.config = "Release".into();
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("Tema", |ui| {
                            if ui
                                .selectable_label(self.theme == theme::Theme::Dark, "Oscuro")
                                .clicked()
                            {
                                actions.push(UiAction::ThemeDark);
                                ui.close_menu();
                            }
                            if ui
                                .selectable_label(self.theme == theme::Theme::Light, "Claro")
                                .clicked()
                            {
                                actions.push(UiAction::ThemeLight);
                                ui.close_menu();
                            }
                        });
                        menu_action(ui, "Cambios de Git...", "", UiAction::OpenGit, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Extensiones").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(250.0);
                        ui.add_enabled(false, egui::Button::new("Administrar extensiones..."));
                        ui.add_enabled(false, egui::Button::new("Buscar extensiones..."));
                    });
                    tracked_menu_button(ui, RichText::new("Ventana").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(270.0);
                        menu_action(ui, "Ventana de inicio", "", UiAction::OpenStartWindow, actions);
                        menu_action(ui, "Siguiente documento", "Ctrl+Tab", UiAction::NextTab, actions);
                        menu_action(ui, "Documento anterior", "Ctrl+Shift+Tab", UiAction::PrevTab, actions);
                        ui.separator();
                        menu_action(ui, "Cerrar solución", "Ctrl+Shift+W", UiAction::CloseSolution, actions);
                    });
                    tracked_menu_button(ui, RichText::new("Ayuda").size(12.5), &mut menus_right, |ui| {
                        ui.set_min_width(290.0);
                        menu_action(ui, "Buscar actualizaciones", "", UiAction::CheckUpdates, actions);
                        ui.separator();
                        menu_action(ui, "Atajos de teclado", "", UiAction::ShowShortcuts, actions);
                        ui.separator();
                        menu_action(ui, "Acerca de Visual Code Sharp", "", UiAction::ShowAbout, actions);
                    });

                    // El nombre de la solución/proyecto ya no se muestra en la
                    // barra superior.
                });

                let main_left = (menus_right + 1.0).min(bar_rect.right());
                let main_right = bar_rect.right().max(main_left);
                if main_right > main_left {
                    let rect = Rect::from_min_max(
                        Pos2::new(main_left, bar_rect.min.y),
                        Pos2::new(main_right, bar_rect.max.y),
                    );
                    let drag = title_drag_zone(&mut bar_ui, rect, "vcs_title_bar_drag");
                    handle_title_drag(ctx, &drag);
                }
                if let Some(control) = window_controls_ui(ui, controls_rect, maximized) {
                    send_window_control(ctx, control, actions);
                }
            });
    }

    fn show_toolbar(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let workspace_open = self.workspace.is_some();
        let doc_open = self.active.is_some();
        let run_active = self.runner.is_kind_active(JobKind::Run);
        egui::TopBottomPanel::top("vcs_toolbar")
            .exact_height(36.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::current().toolbar_bg)
                    .inner_margin(egui::Margin::symmetric(6, 4))
                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    icons::button(ui, Icon::Back, "Atrás", false);
                    icons::button(ui, Icon::Forward, "Adelante", false);
                    toolbar_sep(ui);
                    if icons::button(ui, Icon::Undo, "Deshacer (Ctrl+Z)", doc_open).clicked() {
                        actions.push(UiAction::Undo);
                    }
                    if icons::button(ui, Icon::Redo, "Rehacer (Ctrl+Y)", doc_open).clicked() {
                        actions.push(UiAction::Redo);
                    }
                    toolbar_sep(ui);
                    if icons::button(ui, Icon::Save, "Guardar (Ctrl+S)", doc_open).clicked() {
                        actions.push(UiAction::Save);
                    }
                    if icons::button(ui, Icon::SaveAll, "Guardar todo (Ctrl+Shift+S)", !self.docs.is_empty()).clicked() {
                        actions.push(UiAction::SaveAll);
                    }
                    if icons::button(ui, Icon::Lightbulb, "Limpieza de código", doc_open).clicked() {
                        actions.push(UiAction::CleanupDocument);
                    }
                    toolbar_sep(ui);
                    if icons::button(ui, Icon::Build, "Compilar solución (Ctrl+Shift+B)", workspace_open).clicked() {
                        actions.push(UiAction::Build);
                    }
                    if icons::button(ui, Icon::Rebuild, "Recompilar solución", workspace_open).clicked() {
                        actions.push(UiAction::Rebuild);
                    }
                    if icons::button(ui, Icon::Clean, "Limpiar solución", workspace_open).clicked() {
                        actions.push(UiAction::Clean);
                    }
                    if icons::button(
                        ui,
                        Icon::Upload,
                        "Publicar solución (Ctrl+Shift+P)",
                        workspace_open,
                    )
                    .clicked()
                    {
                        actions.push(UiAction::Publish);
                    }
                    toolbar_sep(ui);
                    if icons::button(ui, Icon::Play, "Iniciar depuración (F5)", workspace_open).clicked() {
                        actions.push(UiAction::DebugStart);
                    }
                    if icons::button(
                        ui,
                        Icon::Stop,
                        "Detener depuración (Shift+F5)",
                        run_active || self.debugger.is_some(),
                    )
                    .clicked()
                    {
                        actions.push(UiAction::Stop);
                    }
                    if let Some(session) = self.debugger.as_ref() {
                        let stopped = session.is_stopped();
                        toolbar_sep(ui);
                        if ui
                            .add_enabled(stopped, egui::Button::new("Continuar (F5)"))
                            .clicked()
                        {
                            actions.push(UiAction::DebugContinue);
                        }
                        if ui
                            .add_enabled(stopped, egui::Button::new("Sobre (F10)"))
                            .clicked()
                        {
                            actions.push(UiAction::DebugStepOver);
                        }
                        if ui
                            .add_enabled(stopped, egui::Button::new("Dentro (F11)"))
                            .clicked()
                        {
                            actions.push(UiAction::DebugStepInto);
                        }
                        if ui
                            .add_enabled(stopped, egui::Button::new("Fuera (Shift+F11)"))
                            .clicked()
                        {
                            actions.push(UiAction::DebugStepOut);
                        }
                        let has_dirty = self.docs.iter().any(|d| d.dirty);
                        if ui
                            .add_enabled(
                                stopped && has_dirty,
                                egui::Button::new("Hot Reload"),
                            )
                            .clicked()
                        {
                            actions.push(UiAction::HotReload);
                        }
                    }
                    toolbar_sep(ui);
                    egui::ComboBox::from_id_salt("vcs_config_combo")
                        .width(82.0)
                        .selected_text(RichText::new(&self.config).size(11.5).color(theme::current().text))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.config, "Debug".into(), "Debug");
                            ui.selectable_value(&mut self.config, "Release".into(), "Release");
                        });
                    toolbar_sep(ui);
                    if icons::button(ui, Icon::Package, "Administrar paquetes NuGet", true).clicked() {
                        actions.push(UiAction::OpenNuGet);
                    }
                    if icons::button(ui, Icon::Android, "Emulador de Android", true).clicked() {
                        actions.push(UiAction::OpenEmulator);
                    }
                    if icons::button(ui, Icon::Git, "Cambios de Git", true).clicked() {
                        actions.push(UiAction::OpenGit);
                    }
                    if icons::button(ui, Icon::Beaker, "Ejecutar pruebas", workspace_open).clicked() {
                        actions.push(UiAction::Test);
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let response = ui.add_sized(
                            Vec2::new(210.0, 22.0),
                            egui::TextEdit::singleline(&mut self.quick_search)
                                .id(egui::Id::new("vcs_toolbar_search"))
                                .hint_text(
                                    RichText::new("Buscar (Ctrl+Q)")
                                        .size(11.0)
                                        .color(theme::current().text_faint),
                                )
                                .font(FontId::proportional(11.5))
                                .text_color(theme::current().text)
                                .background_color(theme::current().ide_bg)
                                .margin(egui::Margin::symmetric(6, 3)),
                        );
                        if response.lost_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && !self.quick_search.trim().is_empty()
                        {
                            self.find.query = self.quick_search.clone();
                            self.find.last_sig = None;
                            self.find_navigate(ctx, true);
                        }
                    });
                });
            });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(path) = self.initial_path.take() {
            self.open_from_path(path, ctx);
        }
        self.apply_view_window_size(ctx);
        self.center_initial_window(ctx);

        // Comprobación periódica de actualizaciones y al recuperar el foco.
        let focused = ctx.input(|input| input.viewport().focused.unwrap_or(true));
        let regained_focus = focused && !self.window_focused;
        self.window_focused = focused;
        if !self.updating && self.update_check_job.is_none() {
            if Instant::now() >= self.update_check_next {
                self.start_update_check(ctx, false);
            } else if regained_focus && !self.update_check_throttled() {
                self.start_update_check(ctx, false);
            }
        }

        // 1. Sidecar events.
        let mut sidecar_events = Vec::new();
        if let Some(sidecar) = &self.sidecar {
            while let Some(event) = sidecar.try_recv() {
                sidecar_events.push(event);
            }
        }
        for event in sidecar_events {
            self.handle_sidecar_event(event, ctx);
        }

        // 1b. Refresco de CodeLens tras la pausa de edición.
        if let Some(at) = self.lens_refresh_at {
            let now = Instant::now();
            if now >= at {
                self.lens_refresh_at = None;
                self.request_code_lens();
            } else {
                ctx.request_repaint_after(at - now);
            }
        }

        // 1b2. Directivas `using` sin usar (spec 082): refresco tras la pausa
        // de edición y al cambiar de pestaña.
        if let Some(at) = self.unused_refresh_at {
            let now = Instant::now();
            if now >= at {
                self.unused_refresh_at = None;
                self.request_unused_imports();
            } else {
                ctx.request_repaint_after(at - now);
            }
        }
        if self.unused_refresh_at.is_none() && self.workspace_loaded && self.sidecar.is_some() {
            if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
                let path = self.docs[idx].path.clone();
                let is_cs = path
                    .extension()
                    .map(|e| e.eq_ignore_ascii_case("cs"))
                    .unwrap_or(false);
                if is_cs {
                    let key = solution::path_key(&path);
                    let revision = self.docs[idx].revision;
                    if self.synced.contains(&key)
                        && self.unused_latest.get(&key).copied() != Some(revision)
                    {
                        let at = Instant::now() + Duration::from_millis(250);
                        self.unused_refresh_at = Some(at);
                        ctx.request_repaint_after(Duration::from_millis(250));
                    }
                }
            }
        }

        // 1c. Refresco de la jerarquía de llamadas tras la pausa de edición
        // (spec 078, FR-007).
        if let Some(at) = self.call_hierarchy_refresh_at {
            let now = Instant::now();
            if now >= at {
                self.call_hierarchy_refresh_at = None;
                if let Some((path, line, character)) = self.call_hierarchy_anchor.clone() {
                    let is_active = self
                        .active
                        .filter(|&i| i < self.docs.len())
                        .map(|i| {
                            solution::path_key(&self.docs[i].path)
                                == solution::path_key(&path)
                        })
                        .unwrap_or(false);
                    if is_active {
                        self.request_call_hierarchy_at(path, line, character);
                    }
                }
            } else {
                ctx.request_repaint_after(at - now);
            }
        }

        // 2. Runner events.
        let runner_events = self.runner.poll();
        for event in runner_events {
            self.handle_runner_event(event, ctx);
        }
        self.poll_run_browser(ctx);

        // 2b. Eventos del chat de IA.
        self.poll_chat_events(ctx);

        // 2c. Comprobación de .NET en segundo plano.
        self.poll_dotnet_check(ctx);

        let mut actions: Vec<UiAction> = Vec::new();

        if self.view == View::Update {
            show_launch_title_bar(ctx);
            self.show_update_screen(ctx);
        } else if self.view == View::Launch {
            show_launch_title_bar(ctx);
            let update_notice = self.update_available.as_ref().map(|manifest| UpdateNotice {
                busy: self.updating,
                size: manifest.size.map(updater::format_size),
            });
            let dotnet_notice = match &self.dotnet_status {
                DotnetStatus::Missing { reason } => Some(DotnetNotice {
                    reason: reason.clone(),
                }),
                _ => None,
            };
            if let Some(action) = launch::show(
                ctx,
                &mut self.launch,
                &mut self.recents,
                self.launch_logo.as_ref(),
                update_notice.as_ref(),
                dotnet_notice.as_ref(),
            ) {
                self.handle_launch_action(action, ctx);
            }
        } else {
            self.poll_debugger(ctx);
            self.run_indicator = run_indicator_state(
                self.debugger.is_some(),
                self.runner.is_kind_active(JobKind::Run),
            );
            if let Some((path, line)) = self.debug_open_frame.take() {
                self.jump_to_debug_frame(path, line, ctx);
            }
            if self.dialog == Dialog::None && self.pending_confirm.is_none() {
                self.handle_shortcuts(ctx, &mut actions);
            }
            if self.find.open {
                if self.docs.is_empty() {
                    self.find.close();
                    self.find_rx = None;
                    self.find_search_key = None;
                } else if self.dialog == Dialog::None && self.pending_confirm.is_none() {
                    self.poll_find_results();
                    self.capture_find_keys(ctx);
                    self.refresh_find(ctx, false);
                    self.ensure_solution_search(ctx);
                }
            }
            self.show_menu_bar(ctx, &mut actions);
            self.show_toolbar(ctx, &mut actions);
            self.show_status_bar(ctx, &mut actions);

            if self.bottom_visible {
                self.show_bottom_panel(ctx);
            } else if self.workspace.is_some() {
                self.show_bottom_tabs(ctx);
            }

            let mut explorer_out: Option<explorer::ExplorerOutput> = None;
            let mut chat_actions: Vec<ChatUiAction> = Vec::new();
            if self.workspace.is_some() {
                let active_path = self
                    .active
                    .and_then(|i| self.docs.get(i))
                    .map(|d| d.path.clone());
                egui::SidePanel::right("vcs_explorer")
                    .resizable(true)
                    .default_width(310.0)
                    .width_range(190.0..=560.0)
                    .frame(
                        egui::Frame::NONE
                            .fill(theme::current().panel_bg)
                            .inner_margin(egui::Margin::symmetric(6, 6)),
                    )
                    .show(ctx, |ui| {
                        // Barra de pestañas fija en la parte inferior del panel.
                        egui::TopBottomPanel::bottom("vcs_panel_tabs")
                            .exact_height(26.0)
                            .show_separator_line(false)
                            .frame(egui::Frame::NONE.fill(theme::current().tab_inactive_bg))
                            .show_inside(ui, |ui| {
                                explorer::show_tabs(ui, &mut self.explorer);
                            });
                        egui::CentralPanel::default()
                            .frame(egui::Frame::NONE.fill(theme::current().panel_bg))
                            .show_inside(ui, |ui| {
                                let tab = self.explorer.active_tab;
                                match tab {
                                    PanelTab::Explorer => {
                                        if let Some(ws) = &self.workspace {
                                            let output = explorer::show_explorer(
                                                ui,
                                                &mut self.explorer,
                                                &ws.tree,
                                                &ws.vulnerable,
                                                ws.audit_done,
                                                ws.has_packages,
                                                ws.solution.is_some(),
                                                ws.solution.as_ref().map(|sol| sol.name.as_str()),
                                                active_path.as_deref(),
                                                if ws.git_is_repo {
                                                    ws.git_branch.as_deref()
                                                } else {
                                                    None
                                                },
                                                ws.git_is_repo,
                                            );
                                            explorer_out = Some(output);
                                        }
                                    }
                                    PanelTab::Chat => {
                                        chat_actions = chat::show_chat(ui, &mut self.chat);
                                    }
                                }
                            });
                    });
            }
            if !chat_actions.is_empty() {
                for action in chat_actions {
                    match action {
                        ChatUiAction::Send => self.send_chat(ctx),
                        ChatUiAction::Stop => self.stop_chat(),
                        ChatUiAction::Apply(id) => self.apply_chat_proposal(id, ctx),
                        ChatUiAction::Dismiss(id) => {
                            self.chat.proposals.retain(|p| p.id != id);
                        }
                        ChatUiAction::NewConversation => self.new_chat_conversation(),
                    }
                }
            }

            if let Some(out) = explorer_out {
                if let Some(path) = out.preview_file {
                    self.open_preview(path, ctx);
                }
                if let Some(path) = out.open_file {
                    self.open_file_pinned_left(path, ctx);
                }
                if let Some(path) = out.startup_project {
                    let name = path
                        .file_stem()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| path.display().to_string());
                    self.startup_project = Some(path);
                    self.log(
                        LogSource::App,
                        theme::current().text_dim,
                        format!("Proyecto de inicio establecido: {name}"),
                    );
                    self.set_status(format!("Proyecto de inicio: {name}"));
                }
                if let Some(path) = out.build_project {
                    self.start_build(JobKind::Build, Some(path), false);
                }
                if let Some(path) = out.reveal_path {
                    reveal_in_file_explorer(&path);
                }
                if out.refresh {
                    self.refresh_workspace(ctx);
                }
                if out.open_vulnerabilities {
                    self.nuget_tab = 0;
                    self.open_dialog(Dialog::NuGet);
                }
                if out.audit_requested {
                    self.spawn_audit();
                }
                for action in out.context_actions {
                    match action {
                        explorer::ExplorerContextAction::BuildTarget(path) => {
                            self.start_build(JobKind::Build, path, false);
                        }
                        explorer::ExplorerContextAction::RebuildTarget(path) => {
                            self.start_build(JobKind::Rebuild, path, false);
                        }
                        explorer::ExplorerContextAction::CleanTarget(path) => {
                            self.start_build(JobKind::Clean, path, false);
                        }
                        explorer::ExplorerContextAction::NuGet => {
                            self.nuget_tab = 0;
                            self.open_dialog(Dialog::NuGet);
                        }
                        explorer::ExplorerContextAction::Restore => {
                            self.spawn_restore();
                        }
                        explorer::ExplorerContextAction::GitInit => {
                            self.spawn_git_operation(
                                JobKind::GitInit,
                                "Inicializar repositorio Git",
                                vec!["init".into()],
                            );
                        }
                        explorer::ExplorerContextAction::Rename { path, kind } => {
                            self.begin_rename(path, kind);
                        }
                        explorer::ExplorerContextAction::CopyFullPath(path) => {
                            let target = path
                                .or_else(|| self.workspace.as_ref().map(|ws| ws.open_path.clone()));
                            if let Some(target) = target {
                                let text = target.to_string_lossy().to_string();
                                ctx.copy_text(text);
                                self.notify_status(format!("Ruta copiada: {}", target.display()));
                            }
                        }
                        explorer::ExplorerContextAction::OpenTerminal(path) => {
                            let target = path
                                .or_else(|| self.workspace.as_ref().map(|ws| ws.open_path.clone()));
                            if let Some(target) = target {
                                self.open_terminal_at(target);
                            }
                        }
                        explorer::ExplorerContextAction::Properties { kind, path } => {
                            if kind == NodeKind::Project {
                                let opened = path
                                    .map(|path| self.open_project_properties(path))
                                    .unwrap_or(false);
                                if !opened {
                                    self.notify_status("No se encontró el proyecto");
                                }
                            } else if let Some(info) = self.build_properties(kind, path) {
                                self.project_properties = None;
                                self.properties = Some(info);
                                self.open_dialog(Dialog::Properties);
                            }
                        }
                        explorer::ExplorerContextAction::AddExistingFile(dir) => {
                            self.add_existing_file(ctx, dir);
                        }
                        explorer::ExplorerContextAction::AddExistingFolder(dir) => {
                            self.add_existing_folder(ctx, dir);
                        }
                    }
                }
            }

            let mut editor_out: Option<editor::EditorOutput> = None;
            self.show_central(ctx, &mut actions, &mut editor_out);

            let mut editor_row_height = 18.0f32;
            let mut popup_anchor: Option<Pos2> = None;
            if let Some(out) = editor_out {
                editor_row_height = out.row_height;
                popup_anchor = out.cursor_screen_pos;
                self.apply_editor_output(&out);
            }

            self.show_references_panel(ctx);
            self.show_code_actions_modal(ctx);
            self.show_peek_modal(ctx);

            if self.find.open
                && self.dialog == Dialog::None
                && self.pending_confirm.is_none()
                && !self.launch.create_open
            {
                let scope_label = self.workspace.as_ref().map(|ws| {
                    if ws.solution.is_some() {
                        "Toda la solución"
                    } else {
                        "Toda la carpeta"
                    }
                });
                let outcome = find::show_widget(
                    ctx,
                    self.editor_rect,
                    &mut self.find,
                    scope_label,
                );
                if outcome.changed {
                    self.find_search_key = None;
                    self.find_rx = None;
                    if self.find.scope == FindScope::Document {
                        self.find.searching = false;
                    }
                    self.find.last_sig = None;
                    self.refresh_find(ctx, true);
                    self.ensure_solution_search(ctx);
                }
                match outcome.action {
                    Some(FindAction::Close) => self.close_find_widget(ctx),
                    Some(FindAction::Next) => self.find_navigate(ctx, true),
                    Some(FindAction::Previous) => self.find_navigate(ctx, false),
                    Some(FindAction::Replace) => self.replace_next(ctx),
                    Some(FindAction::ReplaceAll) => self.replace_all(ctx),
                    Some(FindAction::OpenResult {
                        path,
                        line,
                        col,
                        end_col,
                    }) => self.open_find_result(ctx, &path, line, col, end_col),
                    None => {}
                }
            }

            self.show_dialogs(ctx, &mut actions);
            self.show_confirm_modal(ctx);
            self.show_overwrite_modal(ctx);
            // Modal «Crear un proyecto» sobre el IDE, sin cerrar el proyecto actual.
            if self.launch.create_open {
                if let Some(action) = launch::show_create_dialog(ctx, &mut self.launch) {
                    if let LaunchAction::CreateProject(request) = action {
                        self.start_project_create(request, true);
                    }
                }
            }

            if self.dialog == Dialog::None && self.pending_confirm.is_none() {
                self.show_completion_popup(ctx, popup_anchor, editor_row_height);
            }

            for action in actions {
                self.process_action(action, ctx);
            }
        }

        self.show_update_modals(ctx);

        if !is_maximized(ctx) {
            show_resize_borders(ctx);
        }

        if !self.pending.is_empty() || self.workspace_loading {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
        if self.runner.is_active() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }
}

// ---------------------------------------------------------------------- status bar, errors & output

#[derive(Clone, Copy, PartialEq, Eq)]
enum ErrSeverity {
    Error,
    Warning,
    Info,
}

#[derive(Clone)]
struct ErrorRow {
    path: Option<PathBuf>,
    line: usize,
    col: usize,
    severity: ErrSeverity,
    code: Option<String>,
    message: String,
    project: Option<String>,
    roslyn: bool,
}

impl App {
    fn collect_error_rows(&self) -> Vec<ErrorRow> {
        let mut rows = Vec::new();
        for (key, diags) in &self.diagnostics {
            for diag in diags {
                if diag.severity == "hidden" {
                    continue;
                }
                let severity = match diag.severity.as_str() {
                    "error" => ErrSeverity::Error,
                    "warning" => ErrSeverity::Warning,
                    _ => ErrSeverity::Info,
                };
                rows.push(ErrorRow {
                    path: Some(PathBuf::from(key)),
                    line: diag.line,
                    col: diag.col,
                    severity,
                    code: diag.code.clone(),
                    message: diag.message.clone(),
                    project: None,
                    roslyn: true,
                });
            }
        }
        let root = self.workspace_root();
        for diag in &self.build_diags {
            let severity = match diag.severity {
                DiagnosticSeverity::Error => ErrSeverity::Error,
                DiagnosticSeverity::Warning => ErrSeverity::Warning,
                DiagnosticSeverity::Info => ErrSeverity::Info,
            };
            let mut path = diag.path.clone();
            if let Some(p) = &path {
                if p.is_relative() {
                    if let Some(root) = &root {
                        path = Some(root.join(p));
                    }
                }
            }
            rows.push(ErrorRow {
                path,
                line: diag.line.saturating_sub(1),
                col: diag.col.saturating_sub(1),
                severity,
                code: diag.code.clone(),
                message: diag.message.clone(),
                project: diag.project.clone(),
                roslyn: false,
            });
        }
        fn rank(sev: ErrSeverity) -> u8 {
            match sev {
                ErrSeverity::Error => 0,
                ErrSeverity::Warning => 1,
                ErrSeverity::Info => 2,
            }
        }
        rows.sort_by(|a, b| {
            rank(a.severity)
                .cmp(&rank(b.severity))
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.line.cmp(&b.line))
                .then_with(|| a.col.cmp(&b.col))
                .then_with(|| a.message.cmp(&b.message))
        });
        rows.dedup_by(|a, b| {
            a.path == b.path
                && a.line == b.line
                && a.col == b.col
                && a.code == b.code
                && a.message == b.message
        });
        rows
    }

    fn show_status_bar(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        let jobs = self.runner.active_jobs();
        let mut stop_job: Option<u64> = None;
        let mut open_git = false;
        let mut git_init = false;
        let mut git_select = false;
        let has_workspace = self.workspace.is_some();
        let app_icon = self.app_icon.clone();
        let audit_running = self
            .workspace
            .as_ref()
            .map(|ws| ws.audit_running)
            .unwrap_or(false);
        // Mientras hay comprobaciones o trabajos en segundo plano se muestra su
        // texto; al terminar todo la barra dice simplemente «Listo».
        let busy = self.workspace_loading
            || !self.pending.is_empty()
            || !jobs.is_empty()
            || audit_running
            || self.dotnet_check_job.is_some()
            || self.sidecar_start_pending;
        // Un aviso transitorio (copiar ruta, renombrar…) se muestra unos
        // segundos aunque no haya nada en segundo plano.
        let transient = match self.status_until {
            Some(deadline) => {
                let left = deadline.saturating_duration_since(std::time::Instant::now());
                if left.is_zero() {
                    self.status_until = None;
                    false
                } else {
                    ctx.request_repaint_after(left);
                    true
                }
            }
            None => false,
        };
        let running = self.run_indicator != RunIndicator::Idle;
        let pal = theme::current();
        let bar_bg = if running { pal.run_status_bg } else { pal.status_bg };
        let bar_border = if running {
            pal.run_status_border
        } else {
            pal.border_soft
        };
        let bar_text = if running { pal.run_status_text } else { pal.text };
        let bar_dim = if running {
            pal.run_status_dim
        } else {
            pal.text_dim
        };
        let bar_hover = if running {
            pal.run_status_text
        } else {
            pal.text_bright
        };
        let status_text = if let Some(session) = self.debugger.as_ref() {
            format!("Depurando: {}", session.project_name)
        } else if self.run_indicator == RunIndicator::Running {
            let name = self
                .startup_project_info()
                .map(|project| project.name)
                .or_else(|| {
                    jobs.iter()
                        .find(|(_, kind, _)| *kind == JobKind::Run)
                        .map(|(_, _, label)| label.clone())
                })
                .unwrap_or_else(|| "Proyecto".to_string());
            format!("Ejecutando: {name}")
        } else if busy || transient {
            self.status.clone()
        } else {
            "Listo".to_string()
        };
        let git_info = self.workspace.as_ref().map(|ws| {
            (ws.git_is_repo, ws.git_branch.clone(), ws.git_dirty)
        });
        egui::TopBottomPanel::bottom("vcs_status")
            .exact_height(26.0)
            .frame(
                egui::Frame::NONE
                    .fill(bar_bg)
                    .inner_margin(egui::Margin::symmetric(10, 3))
                    .stroke(Stroke::new(1.0_f32, bar_border)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if let Some(texture) = &app_icon {
                        let (rect, _) = ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                        ui.painter().image(
                            texture.id(),
                            rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.add_space(5.0);
                    }
                    ui.label(
                        RichText::new(&status_text)
                            .size(11.5)
                            .color(bar_text),
                    );
                    for (id, _kind, label) in &jobs {
                        ui.label(
                            RichText::new(format!("● {label}"))
                                .size(11.0)
                                .color(if running { bar_text } else { pal.accent_yellow }),
                        );
                        let cancel = if running {
                            status_icon_button(
                                ui,
                                Icon::Close,
                                "Cancelar proceso",
                                bar_text,
                                pal.run_status_border,
                            )
                        } else {
                            icons::small_button(ui, Icon::Close, "Cancelar proceso", true)
                        };
                        if cancel.clicked() {
                            stop_job = Some(*id);
                        }
                    }
                    if let Some(dir) = self.publish_output.clone() {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Abrir carpeta")
                                        .size(11.0)
                                        .color(bar_dim),
                                )
                                .frame(false),
                            )
                            .on_hover_text(dir.display().to_string())
                            .clicked()
                        {
                            let (program, args) = crate::platform::reveal_command(&dir, false);
                            let _ = std::process::Command::new(program).args(args).spawn();
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        match &git_info {
                            Some((true, branch, dirty)) => {
                                let branch = branch.clone().unwrap_or_else(|| "HEAD".into());
                                let text = if *dirty {
                                    format!("{branch} *")
                                } else {
                                    branch
                                };
                                let resp = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(text)
                                                .size(11.0)
                                                .color(bar_text),
                                        )
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text("Cambios y estado de Git");
                                if resp.clicked() {
                                    open_git = true;
                                }
                                let git_button = if running {
                                    status_icon_button(
                                        ui,
                                        Icon::Git,
                                        "Git",
                                        bar_text,
                                        pal.run_status_border,
                                    )
                                } else {
                                    icons::small_button(ui, Icon::Git, "Git", true)
                                };
                                if git_button.clicked() {
                                    open_git = true;
                                }
                            }
                            _ => {
                                if status_link(
                                    ui,
                                    Icon::Git,
                                    "Seleccionar repositorio",
                                    Icon::ChevronDown,
                                    "Abrir el panel de Git o seleccionar un repositorio",
                                    bar_dim,
                                    bar_hover,
                                ) {
                                    git_select = true;
                                }
                                if status_link(
                                    ui,
                                    Icon::ArrowUp,
                                    "Agregar al control de código fuente",
                                    Icon::ChevronUp,
                                    "Inicializar un repositorio Git en esta carpeta",
                                    bar_dim,
                                    bar_hover,
                                ) {
                                    git_init = true;
                                }
                            }
                        }
                    });
                });
            });
        if let Some(id) = stop_job {
            if self.runner.stop(id) {
                if id == self.audit_job.unwrap_or(0) {
                    self.audit_job = None;
                    if let Some(ws) = self.workspace.as_mut() {
                        ws.audit_running = false;
                    }
                }
                self.set_status("Cancelando proceso…");
            }
        }
        if open_git || git_select {
            self.open_dialog(Dialog::Git);
        }
        if git_init {
            if has_workspace {
                actions.push(UiAction::GitInit);
            } else {
                actions.push(UiAction::OpenFolder);
            }
        }
    }

    /// Pestañas «Lista de errores» y «Salida» cuando el panel está plegado,
    /// directamente sobre la barra de estado. Un clic abre el panel en esa vista.
    fn show_bottom_tabs(&mut self, ctx: &egui::Context) {
        let mut set_tab: Option<BottomTab> = None;
        egui::TopBottomPanel::bottom("vcs_bottom_tabs")
            .exact_height(24.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::current().panel_bg)
                    .inner_margin(egui::Margin::symmetric(10, 2))
                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if bottom_tab_label(ui, "Lista de errores", false).clicked() {
                        set_tab = Some(BottomTab::Errors);
                    }
                    if bottom_tab_label(ui, "Salida", false).clicked() {
                        set_tab = Some(BottomTab::Output);
                    }
                    if bottom_tab_label(ui, "Variables", false).clicked() {
                        set_tab = Some(BottomTab::Variables);
                    }
                    if bottom_tab_label(ui, "Pila de llamadas", false).clicked() {
                        set_tab = Some(BottomTab::CallStack);
                    }
                    if bottom_tab_label(ui, "Jerarquía", false).clicked() {
                        set_tab = Some(BottomTab::CallHierarchy);
                    }
                });
            });
        if let Some(tab) = set_tab {
            self.bottom_tab = tab;
            self.bottom_visible = true;
        }
    }

    fn show_bottom_panel(&mut self, ctx: &egui::Context) {
        // `Esc` cierra el panel de jerarquía de llamadas (spec 078, FR-007).
        if self.bottom_tab == BottomTab::CallHierarchy
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.bottom_visible = false;
            return;
        }
        let rows = self.collect_error_rows();
        let mut clicked_error: Option<ErrorRow> = None;
        let mut hide_panel = false;
        let mut clear_logs = false;
        let mut set_tab: Option<BottomTab> = None;

        egui::TopBottomPanel::bottom("vcs_bottom")
            .resizable(true)
            .default_height(230.0)
            .height_range(90.0..=560.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::current().panel_bg)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let errors_selected = self.bottom_tab == BottomTab::Errors;
                    if bottom_tab_label(ui, "Lista de errores", errors_selected).clicked() {
                        if errors_selected {
                            hide_panel = true;
                        } else {
                            set_tab = Some(BottomTab::Errors);
                        }
                    }
                    let output_selected = self.bottom_tab == BottomTab::Output;
                    if bottom_tab_label(ui, "Salida", output_selected).clicked() {
                        if output_selected {
                            hide_panel = true;
                        } else {
                            set_tab = Some(BottomTab::Output);
                        }
                    }
                    let vars_selected = self.bottom_tab == BottomTab::Variables;
                    if bottom_tab_label(ui, "Variables", vars_selected).clicked() {
                        if vars_selected {
                            hide_panel = true;
                        } else {
                            set_tab = Some(BottomTab::Variables);
                        }
                    }
                    let stack_selected = self.bottom_tab == BottomTab::CallStack;
                    if bottom_tab_label(ui, "Pila de llamadas", stack_selected).clicked() {
                        if stack_selected {
                            hide_panel = true;
                        } else {
                            set_tab = Some(BottomTab::CallStack);
                        }
                    }
                    let hier_selected = self.bottom_tab == BottomTab::CallHierarchy;
                    if bottom_tab_label(ui, "Jerarquía", hier_selected).clicked() {
                        if hier_selected {
                            hide_panel = true;
                        } else {
                            set_tab = Some(BottomTab::CallHierarchy);
                        }
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.bottom_tab == BottomTab::Output {
                            if ui
                                .add(egui::Button::new(RichText::new("Limpiar").size(11.0)).frame(false))
                                .clicked()
                            {
                                clear_logs = true;
                            }
                            egui::ComboBox::from_id_salt("vcs_output_filter")
                                .width(112.0)
                                .selected_text(
                                    RichText::new(
                                        self.output_filter
                                            .map(LogSource::label)
                                            .unwrap_or("Todo"),
                                    )
                                    .size(11.0)
                                    .color(theme::current().text),
                                )
                                .show_ui(ui, |ui| {
                                    let mut current = self.output_filter;
                                    ui.selectable_value(&mut current, None, "Todo");
                                    for source in [
                                        LogSource::Build,
                                        LogSource::Run,
                                        LogSource::Audit,
                                        LogSource::Git,
                                        LogSource::Android,
                                        LogSource::App,
                                        LogSource::Roslyn,
                                    ] {
                                        ui.selectable_value(
                                            &mut current,
                                            Some(source),
                                            source.label(),
                                        );
                                    }
                                    self.output_filter = current;
                                });
                            ui.label(
                                RichText::new("Mostrar salida de:")
                                    .size(11.0)
                                    .color(theme::current().text_faint),
                            );
                        }
                    });
                });
                ui.add_space(2.0);
                ui.separator();

                match self.bottom_tab {
                    BottomTab::Errors => {
                        ui.add_space(2.0);
                        egui::ScrollArea::vertical()
                            .id_salt("vcs_errors_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if rows.is_empty() {
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new("No se detectaron errores ni advertencias.")
                                            .size(12.0)
                                            .color(theme::current().text_dim),
                                    );
                                    return;
                                }
                                let width = ui.available_width();
                                let font = FontId::proportional(12.0);
                                let mono_font = FontId::monospace(11.0);
                                for row in &rows {
                                    let (rect, response) =
                                        ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
                                    if response.hovered() {
                                        ui.painter().rect_filled(rect, 3.0, theme::current().hover);
                                    }
                                    let (sev_color, icon) = match row.severity {
                                        ErrSeverity::Error => (theme::current().error, Icon::Error),
                                        ErrSeverity::Warning => (theme::current().warning, Icon::Warning),
                                        ErrSeverity::Info => (theme::current().info, Icon::Info),
                                    };
                                    icons::paint(
                                        ui.painter(),
                                        Rect::from_center_size(
                                            Pos2::new(rect.min.x + 10.0, rect.center().y),
                                            Vec2::splat(13.0),
                                        ),
                                        icon,
                                        sev_color,
                                    );
                                    let code = row.code.clone().unwrap_or_default();
                                    let code_x = rect.min.x + 24.0;
                                    let code_max = 64.0;
                                    let code_text = fit_text(ui, &code, &mono_font, code_max);
                                    ui.painter().text(
                                        Pos2::new(code_x, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        code_text,
                                        mono_font.clone(),
                                        theme::current().text_dim,
                                    );
                                    let msg_x = code_x + code_max + 8.0;
                                    let file_w = 240.0;
                                    let msg_w = (rect.max.x - msg_x - file_w - 12.0).max(100.0);
                                    let message = fit_text(ui, &row.message, &font, msg_w);
                                    ui.painter().text(
                                        Pos2::new(msg_x, rect.center().y),
                                        Align2::LEFT_CENTER,
                                        message,
                                        font.clone(),
                                        theme::current().text,
                                    );
                                    let file_text = match &row.path {
                                        Some(path) => {
                                            let name = path
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| path.display().to_string());
                                            match &row.project {
                                                Some(project) => format!(
                                                    "{name} ({},{}) · {project}",
                                                    row.line + 1,
                                                    row.col + 1
                                                ),
                                                None => format!(
                                                    "{name} ({},{})",
                                                    row.line + 1,
                                                    row.col + 1
                                                ),
                                            }
                                        }
                                        None => row
                                            .project
                                            .clone()
                                            .unwrap_or_else(|| "—".to_string()),
                                    };
                                    let file_text = fit_text(ui, &file_text, &font, file_w);
                                    ui.painter().text(
                                        Pos2::new(rect.max.x - 6.0, rect.center().y),
                                        Align2::RIGHT_CENTER,
                                        file_text,
                                        font.clone(),
                                        theme::current().text_dim,
                                    );
                                    if response.clicked() {
                                        clicked_error = Some(row.clone());
                                    }
                                    response.on_hover_text(&row.message);
                                }
                            });
                    }
                    BottomTab::Output => {
                        ui.add_space(2.0);
                        egui::ScrollArea::vertical()
                            .id_salt("vcs_output_scroll")
                            .auto_shrink([false, false])
                            .stick_to_bottom(true)
                            .show(ui, |ui| {
                                let filter = self.output_filter;
                                for line in self
                                    .logs
                                    .iter()
                                    .filter(|l| filter.map(|f| l.source == f).unwrap_or(true))
                                {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(&line.text)
                                                .font(FontId::monospace(11.5))
                                                .color(line.color),
                                        )
                                        .selectable(true),
                                    );
                                }
                            });
                    }
                    BottomTab::Variables => {
                        self.show_variables_panel(ui);
                    }
                    BottomTab::CallStack => {
                        self.show_call_stack_panel(ui);
                    }
                    BottomTab::CallHierarchy => {
                        self.show_call_hierarchy_panel(ui, ctx);
                    }
                }
            });

        if hide_panel {
            self.bottom_visible = false;
        }
        if clear_logs {
            self.logs.clear();
        }
        if let Some(tab) = set_tab {
            self.bottom_tab = tab;
        }
        if let Some(row) = clicked_error {
            if let Some(path) = row.path.clone() {
                self.open_file(path, ctx);
                if let Some(idx) = self.active {
                    let name = {
                        let doc = &mut self.docs[idx];
                        let max_line = doc.line_count().saturating_sub(1);
                        let line = row.line.min(max_line);
                        let offset = if row.roslyn {
                            doc.roslyn_pos_to_char(line, row.col)
                        } else {
                            doc.line_col_to_char(line, row.col)
                        };
                        doc.set_cursor(offset, false);
                        doc.path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_default()
                    };
                    self.scroll_to_cursor = true;
                    self.highlight_key = None;
                    self.invalidate_completion();
                    self.set_status(format!(
                        "{name}, L{}, C{}",
                        row.line + 1,
                        row.col + 1
                    ));
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
                }
            } else {
                self.set_status(row.message.clone());
            }
        }
    }
}

// ---------------------------------------------------------------------- central area, tabs & empty state

impl App {
    fn show_central(
        &mut self,
        ctx: &egui::Context,
        actions: &mut Vec<UiAction>,
        editor_out: &mut Option<editor::EditorOutput>,
    ) {
        let run_active = self.run_indicator != RunIndicator::Idle;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme::current().editor_bg))
            .show(ctx, |ui| {
                if self.docs.is_empty() {
                    self.show_empty_state(ui, actions);
                    paint_run_frame(ui, run_active);
                    return;
                }

                let mut switch_to: Option<usize> = None;
                let mut close_tab: Option<usize> = None;
                let mut save_tab: Option<usize> = None;
                let mut save_as_tab: Option<usize> = None;
                let mut close_others: Option<usize> = None;
                let mut pin_tab: Option<usize> = None;
                let mut close_all_clean = false;
                let mut copy_path: Option<PathBuf> = None;
                let tab_h = 31.0f32;

                egui::Frame::NONE
                    .fill(theme::current().tab_inactive_bg)
                    .show(ui, |ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("vcs_tabbar")
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    let font = FontId::proportional(12.0);
                                    for (i, doc) in self.docs.iter().enumerate() {
                                        let active = Some(i) == self.active;
                                        let is_preview = self.is_preview_doc(i);
                                        let file_name = doc
                                            .path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| doc.path.display().to_string());
                                        let text_font = if active && !is_preview {
                                            theme::semibold(12.0)
                                        } else {
                                            font.clone()
                                        };
                                        let label = fit_text(ui, &file_name, &text_font, 190.0);
                                        let text_w = ui.fonts(|f| {
                                            f.layout_no_wrap(
                                                label.clone(),
                                                text_font.clone(),
                                                theme::current().text,
                                            )
                                            .size()
                                            .x
                                        });
                                        let icon = solution::icon_for_file(&file_name);
                                        let pad_l = 10.0f32;
                                        let pad_r = 8.0f32;
                                        let close_w = 20.0f32;
                                        let pin_w = 20.0f32;
                                        let dirty_w = if doc.dirty { 12.0 } else { 0.0 };
                                        let tab_w = pad_l
                                            + 15.0
                                            + 6.0
                                            + text_w
                                            + dirty_w
                                            + pin_w
                                            + 2.0
                                            + close_w
                                            + pad_r;
                                        let (rect, response) = ui.allocate_exact_size(
                                            Vec2::new(tab_w, tab_h),
                                            Sense::click(),
                                        );
                                        let hover_pos = response.hover_pos();
                                        let close_rect = Rect::from_center_size(
                                            Pos2::new(
                                                rect.max.x - pad_r - close_w * 0.5,
                                                rect.center().y,
                                            ),
                                            Vec2::splat(18.0),
                                        );
                                        let pin_rect = Rect::from_center_size(
                                            Pos2::new(
                                                close_rect.min.x - 2.0 - pin_w * 0.5,
                                                rect.center().y,
                                            ),
                                            Vec2::splat(18.0),
                                        );
                                        let close_hovered = hover_pos
                                            .map(|p| close_rect.contains(p))
                                            .unwrap_or(false);
                                        let pin_hovered = hover_pos
                                            .map(|p| pin_rect.contains(p))
                                            .unwrap_or(false);
                                        // Pestañas con esquinas superiores redondeadas,
                                        // estilo VS Code: la activa se funde con el fondo
                                        // del editor y las inactivas quedan un poco más
                                        // claras sobre la barra. La pestaña fijada activa
                                        // se resalta con borde morado; la vista previa no.
                                        let fill = if active {
                                            theme::current().tab_active_bg
                                        } else if response.hovered() {
                                            theme::current().hover
                                        } else {
                                            theme::current().tab_idle_bg
                                        };
                                        let tab_radius = egui::CornerRadius {
                                            nw: 7,
                                            ne: 7,
                                            sw: 0,
                                            se: 0,
                                        };
                                        ui.painter().rect_filled(rect, tab_radius, fill);
                                        if active && !is_preview {
                                            ui.painter().rect_stroke(
                                                rect.shrink(0.5),
                                                tab_radius,
                                                Stroke::new(1.0_f32, theme::current().accent),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                        let icon_rect = Rect::from_center_size(
                                            Pos2::new(rect.min.x + pad_l + 7.0, rect.center().y),
                                            Vec2::splat(15.0),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            icon,
                                            icon.tint(),
                                        );
                                        ui.painter().text(
                                            Pos2::new(
                                                rect.min.x + pad_l + 15.0 + 6.0,
                                                rect.center().y,
                                            ),
                                            Align2::LEFT_CENTER,
                                            &label,
                                            text_font.clone(),
                                            if active {
                                                theme::current().text_bright
                                            } else {
                                                theme::current().text_dim
                                            },
                                        );
                                        if doc.dirty {
                                            let dot = Pos2::new(
                                                pin_rect.min.x - dirty_w * 0.5,
                                                rect.center().y,
                                            );
                                            ui.painter().circle_filled(
                                                dot,
                                                3.0,
                                                theme::current().accent_yellow,
                                            );
                                        }
                                        if pin_hovered && is_preview {
                                            ui.painter().rect_filled(
                                                pin_rect,
                                                3.0,
                                                theme::current().hover,
                                            );
                                        }
                                        let pin_color = if (is_preview && pin_hovered)
                                            || (active && !is_preview)
                                        {
                                            theme::current().accent
                                        } else if active {
                                            theme::current().text_bright
                                        } else {
                                            theme::current().text_dim
                                        };
                                        icons::paint(
                                            ui.painter(),
                                            Rect::from_center_size(
                                                pin_rect.center(),
                                                Vec2::splat(11.0),
                                            ),
                                            Icon::Pin,
                                            pin_color,
                                        );
                                        if close_hovered {
                                            ui.painter().rect_filled(close_rect, 3.0, theme::current().hover);
                                        }
                                        icons::paint(
                                            ui.painter(),
                                            Rect::from_center_size(
                                                close_rect.center(),
                                                Vec2::splat(10.0),
                                            ),
                                            Icon::Close,
                                            if close_hovered || active {
                                                theme::current().text_bright
                                            } else {
                                                theme::current().text_dim
                                            },
                                        );

                                        if response.clicked_by(egui::PointerButton::Middle) {
                                            close_tab = Some(i);
                                        } else if response.clicked() {
                                            if close_hovered {
                                                close_tab = Some(i);
                                            } else if pin_hovered && is_preview {
                                                pin_tab = Some(i);
                                            } else {
                                                switch_to = Some(i);
                                            }
                                        }

                                        let path = doc.path.clone();
                                        let tip = if is_preview {
                                            format!(
                                                "{}\nVista previa: pulsa el icono de fijar o haz doble clic en el Explorador para fijarla",
                                                path.display()
                                            )
                                        } else {
                                            path.display().to_string()
                                        };
                                        let response = response.on_hover_text(tip);
                                        response.context_menu(|ui| {
                                            ui.set_min_width(220.0);
                                            if is_preview {
                                                if ui.button("Fijar pestaña").clicked() {
                                                    pin_tab = Some(i);
                                                    ui.close_menu();
                                                }
                                                ui.separator();
                                            }
                                            if ui.button("Guardar").clicked() {
                                                save_tab = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button("Guardar como…").clicked() {
                                                save_as_tab = Some(i);
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button("Cerrar").clicked() {
                                                close_tab = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button("Cerrar las demás").clicked() {
                                                close_others = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui
                                                .button("Cerrar todas las guardadas")
                                                .clicked()
                                            {
                                                close_all_clean = true;
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button("Copiar ruta de acceso").clicked() {
                                                copy_path = Some(path.clone());
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                });
                            });
                    });

                let mut focus_editor = false;
                if let Some(i) = pin_tab {
                    let idx = self.pin_doc(i, true);
                    self.switch_to(idx);
                    focus_editor = true;
                }
                if let Some(i) = switch_to {
                    self.switch_to(i);
                    focus_editor = true;
                }
                if let Some(i) = save_tab {
                    self.switch_to(i);
                    self.save_active();
                }
                if let Some(i) = save_as_tab {
                    self.switch_to(i);
                    self.save_as(ctx);
                }
                if let Some(keep) = close_others {
                    let keep_key = self.docs.get(keep).map(|d| solution::path_key(&d.path));
                    if let Some(keep_key) = keep_key {
                        let mut idx = self.docs.len();
                        while idx > 0 {
                            idx -= 1;
                            if solution::path_key(&self.docs[idx].path) != keep_key
                                && !self.docs[idx].dirty
                            {
                                self.close_tab_now(idx);
                            }
                        }
                        if let Some(new_idx) = self
                            .docs
                            .iter()
                            .position(|d| solution::path_key(&d.path) == keep_key)
                        {
                            self.switch_to(new_idx);
                            self.active = Some(new_idx);
                        }
                    }
                }
                if close_all_clean {
                    let mut idx = self.docs.len();
                    while idx > 0 {
                        idx -= 1;
                        if !self.docs[idx].dirty {
                            self.close_tab_now(idx);
                        }
                    }
                }
                if let Some(i) = close_tab {
                    self.request_close_tab(i);
                }
                if let Some(path) = copy_path {
                    ctx.copy_text(path.to_string_lossy().to_string());
                    self.set_status("Ruta copiada al portapapeles");
                }
                if focus_editor && self.active.is_some() {
                    ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
                }

                if self.docs.is_empty() {
                    self.show_empty_state(ui, actions);
                    paint_run_frame(ui, run_active);
                    return;
                }

                // Breadcrumb / navigation bar.
                if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
                    let path = self.docs[idx].path.clone();
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let icon = solution::icon_for_file(&name);
                    let relative = self
                        .workspace
                        .as_ref()
                        .and_then(|ws| path.strip_prefix(&ws.root).ok().map(|p| p.to_path_buf()))
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| path.display().to_string());
                    egui::Frame::NONE
                        .fill(theme::current().editor_bg)
                        .inner_margin(egui::Margin::symmetric(12, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let (icon_rect, _) =
                                    ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                icons::paint(ui.painter(), icon_rect, icon, icon.tint());
                                let parts: Vec<&str> = relative
                                    .split(['\\', '/'])
                                    .filter(|part| !part.is_empty())
                                    .collect();
                                for (n, part) in parts.iter().enumerate() {
                                    if n > 0 {
                                        ui.label(
                                            RichText::new("›")
                                                .size(11.0)
                                                .color(theme::current().text_faint),
                                        );
                                    }
                                    let last = n + 1 == parts.len();
                                    ui.label(
                                        RichText::new(*part)
                                            .size(11.0)
                                            .color(if last { theme::current().text } else { theme::current().text_dim }),
                                    );
                                }
                            });
                        });
                }
                ui.painter().line_segment(
                    [
                        Pos2::new(ui.min_rect().min.x, ui.cursor().top()),
                        Pos2::new(ui.max_rect().max.x, ui.cursor().top()),
                    ],
                    Stroke::new(1.0_f32, theme::current().border_soft),
                );

                if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
                    let key = solution::path_key(&self.docs[idx].path);
                    let rev = self.docs[idx].revision;
                    let needs_highlight = match &self.highlight_key {
                        Some((k, r)) => *k != key || *r != rev,
                        None => true,
                    };
                    if needs_highlight {
                        let highlight = self.highlighter.highlight(&self.docs[idx]);
                        self.highlight = highlight;
                        self.highlight_key = Some((key.clone(), rev));
                    }
                    let diags = self.diagnostics.get(&key).cloned().unwrap_or_default();
                    let unused = self
                        .unused_imports
                        .get(&key)
                        .cloned()
                        .unwrap_or_default();
                    let popup_active = match &self.completion {
                        Some(comp) => {
                            !filtered_completion_indices(&self.docs[idx], comp).is_empty()
                        }
                        None => false,
                    };
                    let lenses = self.lenses.get(&key).cloned().unwrap_or_default();
                    let scroll = self.scroll_to_cursor;
                    let (match_ranges, current_range) = if self.find.open {
                        let current = self
                            .find
                            .current
                            .and_then(|i| self.find.matches.get(i).copied());
                        (self.find.matches.clone(), current)
                    } else {
                        (Vec::new(), None)
                    };
                    let empty_bps = std::collections::BTreeSet::new();
                    let doc_key = solution::path_key(&self.docs[idx].path);
                    let bps = self.breakpoints.get(&PathBuf::from(&doc_key)).unwrap_or(&empty_bps);
                    let stopped_line = self.debugger.as_ref().and_then(|s| {
                        let (file, line) = s.stopped_location()?;
                        if solution::path_key(file) == doc_key {
                            Some(line)
                        } else {
                            None
                        }
                    });
                    let is_stopped = self
                        .debugger
                        .as_ref()
                        .map(|s| s.is_stopped())
                        .unwrap_or(false);
                    let hover_value = self.debugger.as_ref().and_then(|s| {
                        let word = self.debug_hover_expr.as_deref()?;
                        s.hover_cache.get(word).map(|val| (word, val.as_str()))
                    });
                    let doc_version = self.docs[idx].revision;
                    let needs_recalc = self
                        .folds_cache
                        .get(&doc_key)
                        .map(|(version, _)| *version != doc_version)
                        .unwrap_or(true);
                    if needs_recalc {
                        let ranges = editor::compute_fold_ranges(&self.docs[idx].text());
                        // Descarta plegados cuyo rango ya no existe tras la edición.
                        if let Some(set) = self.folded_ranges.get_mut(&doc_key) {
                            let valid: std::collections::BTreeSet<(usize, usize)> = ranges
                                .iter()
                                .map(|r| (r.start_line, r.end_line))
                                .collect();
                            set.retain(|r| valid.contains(r));
                        }
                        self.folds_cache.insert(doc_key.clone(), (doc_version, ranges));
                    }
                    let fold_ranges_slice = self
                        .folds_cache
                        .get(&doc_key)
                        .map(|(_, ranges)| ranges.clone())
                        .unwrap_or_default();
                    let empty_folds = std::collections::BTreeSet::new();
                    let folded = self.folded_ranges.get(&doc_key).unwrap_or(&empty_folds);
                    let diag_lines: std::collections::BTreeSet<usize> = diags
                        .iter()
                        .filter(|d| d.severity != "hidden")
                        .map(|d| d.line)
                        .collect();
                    let out = editor::show(
                        ui,
                        &mut self.docs[idx],
                        &self.highlight,
                        &diags,
                        &unused,
                        &lenses,
                        &match_ranges,
                        current_range,
                        popup_active,
                        scroll,
                        editor::DebugEditorState {
                            breakpoints: bps,
                            stopped_line,
                            is_stopped,
                            hover_value,
                            fold_ranges: &fold_ranges_slice,
                            folded,
                            diagnostic_lines: &diag_lines,
                        },
                    );
                    self.scroll_to_cursor = false;
                    *editor_out = Some(out);
                }
                paint_run_frame(ui, run_active);
            });
    }

    fn apply_editor_output(&mut self, out: &editor::EditorOutput) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        self.editor_line_bottom = out.cursor_line_bottom;
        self.editor_rect = out.editor_rect;
        if let Some(line) = out.toggle_breakpoint {
            let path = self.docs[idx].path.clone();
            self.toggle_breakpoint_at(&path, line);
        }
        if let Some(expr) = &out.add_watch {
            self.add_watch_expression(expr.clone());
        }
        self.debug_hover_expr = out.hovered_debug_word.clone();
        if let Some(word) = &out.hovered_debug_word {
            if let Some(session) = self.debugger.as_mut() {
                session.request_hover(word);
            }
        }
        if let Some(line) = out.lightbulb_clicked {
            self.request_code_actions(Some(line));
        }
        if out.call_hierarchy_request {
            self.request_call_hierarchy();
        }
        let key = solution::path_key(&self.docs[idx].path);
        if let Some(range) = out.toggle_fold {
            let set = self.folded_ranges.entry(key.clone()).or_default();
            if !set.remove(&range) {
                set.insert(range);
            }
        }
        if self.references.is_some() {
            let cursor_changed = self
                .references
                .as_ref()
                .map(|state| {
                    out.text_changed
                        || state.doc_key != key
                        || state.cursor_at_open != self.docs[idx].cursor
                })
                .unwrap_or(false);
            if cursor_changed {
                self.references = None;
                self.references_seq += 1;
            }
        }
        if let Some(line) = out.lens_clicked {
            let lens = self
                .lenses
                .get(&key)
                .and_then(|list| list.iter().find(|lens| lens.declaration_line == line))
                .cloned();
            if let Some(lens) = lens {
                let path = self.docs[idx].path.clone();
                let anchor = out.lens_anchor.unwrap_or(Pos2::new(0.0, 0.0));
                self.request_references(
                    path,
                    lens.line,
                    lens.col,
                    lens.declaration_line,
                    anchor,
                );
            }
        }
        if out.definition_request {
            self.go_to_definition();
        }
        if let Some(action) = out.completion_action {
            match action {
                CompletionAction::Move(delta) => {
                    let len = {
                        let doc = &self.docs[idx];
                        self.completion
                            .as_ref()
                            .map(|comp| filtered_completion_indices(doc, comp).len())
                            .unwrap_or(0)
                    };
                    if let Some(comp) = self.completion.as_mut() {
                        if len > 0 {
                            let current = comp.selected.min(len - 1) as i32;
                            comp.selected = (current + delta).rem_euclid(len as i32) as usize;
                        }
                    }
                }
                CompletionAction::Accept => self.accept_completion(),
                CompletionAction::Dismiss => self.invalidate_completion(),
            }
        }
        if out.text_changed {
            self.highlight_key = None;
            self.send_document_for_active();
            if self.completion.is_some() && out.request_completion.is_none() {
                self.invalidate_completion();
            }
        }
        if let Some(request) = out.request_completion {
            if let Some(comp) = self.completion.as_mut() {
                comp.selected = 0;
            }
            self.request_completion(request.explicit);
        }
    }

    fn show_empty_state(&mut self, ui: &mut egui::Ui, _actions: &mut Vec<UiAction>) {
        // Sin archivos abiertos se muestra el icono oscuro de la app (cuadro
        // negro con cintas grises) centrado en el espacio disponible.
        let avail = ui.max_rect();
        // Cuatro veces el tamaño anterior (96 → 384 px), ajustado al espacio
        // disponible.
        let side = 384.0f32
            .min((avail.width() - 32.0).max(32.0))
            .min((avail.height() - 32.0).max(32.0));
        let rect = Rect::from_center_size(avail.center(), Vec2::splat(side));
        if let Some(texture) = self.empty_logo.as_ref() {
            ui.painter().image(
                texture.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                // Logo atenuado un 70 % (alfa 77 ≈ 30 % de opacidad) para que
                // las cintas destaquen menos sobre el tema oscuro.
                Color32::from_white_alpha(77),
            );
        } else {
            icons::paint(ui.painter(), rect.shrink(side * 0.15), Icon::VSLogo, theme::current().accent);
        }
    }

    #[allow(dead_code)]
    fn show_empty_state_legacy(&mut self, ui: &mut egui::Ui, actions: &mut Vec<UiAction>) {
        let workspace_summary = self.workspace.as_ref().map(|ws| {
            let name = ws
                .solution
                .as_ref()
                .map(|sol| sol.name.clone())
                .unwrap_or_else(|| {
                    ws.root
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| ws.root.display().to_string())
                });
            let projects: Vec<(String, String, bool)> = ws
                .solution
                .as_ref()
                .map(|sol| {
                    sol.projects
                        .iter()
                        .map(|p| (p.name.clone(), p.target_label(), p.is_executable))
                        .collect()
                })
                .unwrap_or_default();
            (name, ws.root.clone(), projects, ws.solution.is_some())
        });

        let avail = ui.max_rect();
        match workspace_summary {
            Some((name, root, projects, has_solution)) => {
                let width = 640.0f32.min(avail.width() - 40.0).max(360.0);
                let height = (avail.height() - 30.0).max(200.0);
                let rect = Rect::from_center_size(avail.center(), Vec2::new(width, height.min(560.0)));
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(rect)
                        .layout(Layout::top_down(Align::Center)),
                    |ui| {
                        ui.add_space(20.0);
                        let icon = if has_solution { Icon::Solution } else { Icon::Folder };
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                        icons::paint(ui.painter(), icon_rect, icon, icon.tint());
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(&name)
                                .font(theme::semibold(20.0))
                                .color(theme::current().text_bright),
                        );
                        ui.label(
                            RichText::new(root.display().to_string())
                                .size(11.0)
                                .color(theme::current().text_faint),
                        );
                        ui.add_space(8.0);
                        if projects.is_empty() {
                            ui.label(
                                RichText::new(
                                    "No hay proyectos C# en esta carpeta. Puedes editar archivos y crear una solución con Archivo > Nuevo proyecto.",
                                )
                                .size(11.5)
                                .color(theme::current().text_dim),
                            );
                        } else {
                            ui.label(
                                RichText::new(format!(
                                    "{} proyecto(s) · Selecciona un archivo en el Explorador de soluciones o abre uno con Ctrl+O",
                                    projects.len()
                                ))
                                .size(11.5)
                                .color(theme::current().text_dim),
                            );
                        }
                        ui.add_space(14.0);
                        if !projects.is_empty() {
                            let mut clicked_project: Option<usize> = None;
                            egui::ScrollArea::vertical()
                                .id_salt("vcs_empty_projects")
                                .max_height(190.0)
                                .show(ui, |ui| {
                                    for (i, (proj, target, executable)) in
                                        projects.iter().enumerate()
                                    {
                                        let (rect, response) = ui.allocate_exact_size(
                                            Vec2::new(width - 16.0, 34.0),
                                            Sense::click(),
                                        );
                                        let fill = if response.hovered() {
                                            theme::current().hover
                                        } else {
                                            theme::current().panel_bg
                                        };
                                        ui.painter().rect_filled(rect, 4.0, fill);
                                        ui.painter().rect_stroke(
                                            rect,
                                            4.0,
                                            Stroke::new(1.0_f32, theme::current().border_soft),
                                            egui::StrokeKind::Inside,
                                        );
                                        let icon_rect = Rect::from_center_size(
                                            Pos2::new(rect.min.x + 18.0, rect.center().y),
                                            Vec2::splat(16.0),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            Icon::Project,
                                            Icon::Project.tint(),
                                        );
                                        ui.painter().text(
                                            Pos2::new(rect.min.x + 34.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            proj,
                                            FontId::proportional(12.0),
                                            theme::current().text,
                                        );
                                        if *executable {
                                            ui.painter().text(
                                                Pos2::new(rect.max.x - 10.0, rect.center().y),
                                                Align2::RIGHT_CENTER,
                                                format!("{target} · inicio"),
                                                FontId::proportional(10.5),
                                                theme::current().success,
                                            );
                                        } else {
                                            ui.painter().text(
                                                Pos2::new(rect.max.x - 10.0, rect.center().y),
                                                Align2::RIGHT_CENTER,
                                                target,
                                                FontId::proportional(10.5),
                                                theme::current().text_dim,
                                            );
                                        }
                                        if response.clicked() {
                                            clicked_project = Some(i);
                                        }
                                    }
                                });
                            if clicked_project.is_some() {
                                // Open the first source file of the solution if nothing else is open.
                                if let Some(first) = self.first_source_file() {
                                    self.open_file(first, ui.ctx());
                                }
                            }
                        }
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("Acciones rápidas")
                                .font(theme::semibold(11.5))
                                .color(theme::current().text_dim),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
                            if quick_action_button(ui, Icon::OpenFile, "Abrir archivo…", "Ctrl+O") {
                                actions.push(UiAction::OpenFile);
                            }
                            if quick_action_button(ui, Icon::Build, "Compilar", "Ctrl+Shift+B") {
                                actions.push(UiAction::Build);
                            }
                            if quick_action_button(ui, Icon::Play, "Ejecutar", "F5") {
                                actions.push(UiAction::Run);
                            }
                            if quick_action_button(ui, Icon::Package, "NuGet", "") {
                                actions.push(UiAction::OpenNuGet);
                            }
                        });
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "También puedes usar Ctrl+Alt+L para ir al Explorador de soluciones · Ctrl+Space para IntelliSense",
                            )
                            .size(10.5)
                            .color(theme::current().text_faint),
                        );
                    },
                );
            }
            None => {
                let rect = Rect::from_center_size(
                    avail.center(),
                    Vec2::new(540.0f32.min(avail.width() - 40.0), 430.0f32.min(avail.height() - 30.0)),
                );
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(rect)
                        .layout(Layout::top_down(Align::Center)),
                    |ui| {
                        ui.add_space(24.0);
                        let (logo_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        icons::paint(ui.painter(), logo_rect, Icon::VSLogo, theme::current().accent);
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new("Visual Code Sharp")
                                .font(theme::semibold(26.0))
                                .color(theme::current().text_bright),
                        );
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new("Abre una solución, un proyecto o una carpeta para comenzar")
                                .size(12.5)
                                .color(theme::current().text_dim),
                        );
                        ui.add_space(26.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                            if empty_action_card(
                                ui,
                                Icon::FolderOpen,
                                "Abrir carpeta local",
                                "Edita cualquier carpeta de archivos",
                                228.0,
                            ) {
                                actions.push(UiAction::OpenFolder);
                            }
                            if empty_action_card(
                                ui,
                                Icon::Solution,
                                "Abrir proyecto o solución",
                                "Soluciones .sln, .slnx o .csproj",
                                228.0,
                            ) {
                                actions.push(UiAction::OpenSolution);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(10.0, 10.0);
                            if empty_action_card(
                                ui,
                                Icon::Add,
                                "Crear un proyecto",
                                "C#, .NET, MAUI, Blazor y más",
                                228.0,
                            ) {
                                actions.push(UiAction::NewProject);
                            }
                            if empty_action_card(
                                ui,
                                Icon::Git,
                                "Clonar un repositorio",
                                "Obtén código desde Git",
                                228.0,
                            ) {
                                actions.push(UiAction::CloneRepo);
                            }
                        });
                        ui.add_space(20.0);
                        ui.label(
                            RichText::new(
                                "Ctrl+O abrir archivo · Ctrl+Shift+N nuevo proyecto · Ctrl+Shift+O abrir solución · Ctrl+Alt+O abrir carpeta",
                            )
                            .size(10.5)
                            .color(theme::current().text_faint),
                        );
                    },
                );
            }
        }
    }

    fn first_source_file(&self) -> Option<PathBuf> {
        let ws = self.workspace.as_ref()?;
        let sol = ws.solution.as_ref()?;
        for project in &sol.projects {
            for candidate in ["Program.cs", "Main.cs", "App.xaml.cs", "Form1.cs"] {
                let path = project.directory.join(candidate);
                if path.is_file() {
                    return Some(path);
                }
            }
            if let Ok(entries) = std::fs::read_dir(&project.directory) {
                let mut files: Vec<PathBuf> = entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| path.is_file() && solution::extension(path) == "cs")
                    .collect();
                files.sort();
                if let Some(path) = files.into_iter().next() {
                    return Some(path);
                }
            }
        }
        None
    }

    fn show_completion_popup(
        &mut self,
        ctx: &egui::Context,
        anchor: Option<Pos2>,
        row_height: f32,
    ) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            self.completion = None;
            return;
        };
        let filtered = {
            let doc = &self.docs[idx];
            self.completion
                .as_ref()
                .map(|comp| filtered_completion_indices(doc, comp))
                .unwrap_or_default()
        };
        if self.completion.is_some() && filtered.is_empty() {
            self.invalidate_completion();
            return;
        }
        let Some(anchor) = anchor else {
            return;
        };
        let clicked = {
            let Some(comp) = self.completion.as_mut() else {
                return;
            };
            if comp.selected >= filtered.len() {
                comp.selected = 0;
            }
            let items: Vec<&CompletionItem> =
                filtered.iter().map(|&i| &comp.items[i]).collect();
            draw_completion_popup(ctx, &items, comp.selected, anchor, row_height)
        };
        if let Some(clicked) = clicked {
            if let Some(comp) = self.completion.as_mut() {
                comp.selected = clicked;
            }
            self.accept_completion();
        }
    }

    fn show_confirm_modal(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.pending_confirm else {
            return;
        };
        if let ConfirmKind::CloseTab(idx) = kind {
            if idx >= self.docs.len() {
                self.pending_confirm = None;
                return;
            }
        }
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.pending_confirm = None;
            return;
        }

        let (title, message) = match kind {
            ConfirmKind::CloseTab(idx) => {
                let name = self
                    .docs
                    .get(idx)
                    .map(|doc| {
                        doc.path
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| doc.path.display().to_string())
                    })
                    .unwrap_or_default();
                (
                    "Cambios sin guardar".to_string(),
                    format!(
                        "¿Deseas guardar los cambios realizados en «{name}» antes de cerrarlo?"
                    ),
                )
            }
            ConfirmKind::CloseSolution => (
                "Cambios sin guardar".to_string(),
                "¿Deseas guardar los cambios de los documentos abiertos antes de cerrar la solución?"
                    .to_string(),
            ),
            ConfirmKind::Exit => (
                "Cambios sin guardar".to_string(),
                "¿Deseas guardar los cambios de los documentos abiertos antes de salir?"
                    .to_string(),
            ),
        };

        let mut save_choice: Option<bool> = None;
        let mut cancel = false;

        let response = egui::Modal::new(egui::Id::new("vcs_confirm_modal"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(470.0);
                ui.horizontal(|ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    icons::paint(ui.painter(), icon_rect, Icon::Warning, theme::current().warning);
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&title)
                                .font(theme::semibold(15.0))
                                .color(theme::current().text_bright),
                        );
                        ui.label(
                            RichText::new("Visual Code Sharp")
                                .size(10.5)
                                .color(theme::current().text_faint),
                        );
                    });
                });
                ui.add_space(12.0);
                ui.label(
                    RichText::new(&message)
                        .size(12.5)
                        .color(theme::current().text),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Si no guardas los cambios, se perderán.")
                        .size(11.0)
                        .color(theme::current().text_dim),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Guardar").clicked() {
                            save_choice = Some(true);
                        }
                        if secondary_button(ui, "No guardar").clicked() {
                            save_choice = Some(false);
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            cancel = true;
                        }
                    });
                });
            });

        if let Some(save) = save_choice {
            self.pending_confirm = None;
            self.apply_confirm(kind, save, ctx);
        } else if cancel || response.backdrop_response.clicked() {
            self.pending_confirm = None;
        }
    }
}

// ------------------------------------------- menú contextual (spec 076)

impl App {
    /// Prepara el diálogo de renombrar para un nodo de solución/proyecto.
    fn begin_rename(&mut self, path: Option<PathBuf>, kind: NodeKind) {
        let Some(ws) = self.workspace.as_ref() else {
            return;
        };
        let target = path.unwrap_or_else(|| ws.open_path.clone());
        let name = if target.is_dir() {
            target
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
        } else {
            target
                .file_stem()
                .map(|n| n.to_string_lossy().to_string())
        }
        .unwrap_or_default();
        self.rename = Some(RenameState {
            path: Some(target),
            kind,
            name,
            error: None,
            select_pending: true,
        });
        self.open_dialog(Dialog::Rename);
    }

    /// Diálogo modal de renombrar (spec 076, FR-003).
    fn show_rename_dialog(&mut self, ctx: &egui::Context) {
        if self.rename.is_none() {
            self.dialog = Dialog::None;
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            self.rename = None;
            return;
        }
        let mut accept = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_rename_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(430.0);
                dialog_header(ui, Icon::Edit, "Renombrar", &mut close);
                let Some(state) = self.rename.as_mut() else {
                    return;
                };
                ui.add_space(6.0);
                let hint = match state.kind {
                    NodeKind::Solution => "Nombre de la solución",
                    NodeKind::Project => "Nombre del proyecto",
                    _ => "Nombre",
                };
                ui.label(RichText::new(hint).size(11.0).color(theme::current().text_dim));
                ui.add_space(4.0);
                let mut output = egui::TextEdit::singleline(&mut state.name)
                    .id(egui::Id::new("vcs_rename_input"))
                    .desired_width(f32::INFINITY)
                    .text_color(theme::current().text)
                    .background_color(theme::current().ide_bg)
                    .margin(egui::Margin::symmetric(8, 6))
                    .show(ui);
                if self.dialog_focus {
                    output.response.request_focus();
                    self.dialog_focus = false;
                }
                // Selecciona todo el nombre actual al ganar el foco.
                if state.select_pending && output.response.has_focus() {
                    let len = state.name.chars().count();
                    let range = egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(len),
                    );
                    output.state.cursor.set_char_range(Some(range));
                    output.state.store(ctx, output.response.id);
                    state.select_pending = false;
                }
                // `TextEdit` de una línea rinde el foco al pulsar Enter
                // (patrón documentado por egui: `lost_focus` + `key_pressed`).
                if output.response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    accept = true;
                }
                if let Some(err) = &state.error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(11.0).color(theme::current().warning));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Renombrar").clicked() {
                            accept = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() {
            close = true;
        }
        if accept {
            self.perform_rename(ctx);
        } else if close {
            self.dialog = Dialog::None;
            self.rename = None;
        }
    }

    /// Devuelve el estado al diálogo con el mensaje de error y recupera el
    /// foco del campo de texto (Enter lo rinde al intentar validar).
    fn rename_error(&mut self, mut state: RenameState, error: String) {
        state.error = Some(error);
        self.rename = Some(state);
        self.dialog_focus = true;
    }

    /// Ejecuta el renombrado validado: toca el disco, actualiza las rutas
    /// en memoria, refresca el Explorador y recarga el espacio de trabajo
    /// en el sidecar (spec 076, FR-003).
    fn perform_rename(&mut self, ctx: &egui::Context) {
        let Some(state) = self.rename.take() else {
            return;
        };
        let name = state.name.trim().to_string();
        if let Err(err) = validate_item_name(&name) {
            self.rename_error(state, err);
            return;
        }
        let Some(ws) = self.workspace.as_ref() else {
            self.rename = Some(state);
            return;
        };
        let old = state.path.clone().unwrap_or_else(|| ws.open_path.clone());
        let was_dir = old.is_dir();
        let Some(parent) = old
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
        else {
            self.rename_error(state, "No se puede renombrar este elemento".to_string());
            return;
        };
        let new = if was_dir {
            parent.join(&name)
        } else {
            let ext = old
                .extension()
                .map(|e| format!(".{}", e.to_string_lossy()))
                .unwrap_or_default();
            parent.join(format!("{name}{ext}"))
        };
        if new == old {
            self.dialog = Dialog::None;
            return;
        }
        if new.exists() {
            self.rename_error(
                state,
                "Ya existe un elemento con ese nombre en esta carpeta".to_string(),
            );
            return;
        }
        if let Err(err) = std::fs::rename(&old, &new) {
            self.rename_error(state, format!("No se pudo renombrar: {err}"));
            return;
        }
        self.dialog = Dialog::None;
        let kind = state.kind;
        // Un proyecto renombrado debe quedar bien referenciado en el `.sln`.
        if kind == NodeKind::Project {
            let sol_path = self
                .workspace
                .as_ref()
                .and_then(|ws| ws.solution.as_ref())
                .and_then(|sol| sol.path.clone());
            if let Some(sol_path) = sol_path {
                match update_solution_reference(&sol_path, &old, &new) {
                    Ok(true) => {}
                    Ok(false) => {
                        self.log(
                            LogSource::App,
                            theme::current().warning,
                            "No se encontró la referencia del proyecto en la solución",
                        );
                    }
                    Err(err) => {
                        self.log(
                            LogSource::App,
                            theme::current().warning,
                            format!("No se pudo actualizar la solución: {err}"),
                        );
                    }
                }
            }
        }
        self.apply_rename_effects(&old, &new, was_dir);
        self.refresh_workspace(ctx);
        self.reload_sidecar_workspace(ctx);
        let label = new
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| new.display().to_string());
        self.log(
            LogSource::App,
            theme::current().text_dim,
            format!("Renombrado: {} → {}", old.display(), new.display()),
        );
        self.notify_status(format!("Renombrado a «{label}»"));
    }

    /// Actualiza las rutas en memoria tras un renombrado en disco:
    /// espacio de trabajo, proyecto de inicio, pestañas abiertas y
    /// vista previa (spec 076, FR-003).
    fn apply_rename_effects(&mut self, old: &Path, new: &Path, was_dir: bool) {
        if let Some(ws) = self.workspace.as_mut() {
            if ws.open_path == old {
                ws.open_path = new.to_path_buf();
            }
            if ws.root == old {
                ws.root = new.to_path_buf();
            }
        }
        if self.startup_project.as_deref() == Some(old) {
            self.startup_project = Some(new.to_path_buf());
        }
        for doc in &mut self.docs {
            if doc.path == old {
                doc.path = new.to_path_buf();
            } else if was_dir {
                if let Ok(rest) = doc.path.strip_prefix(old) {
                    doc.path = new.join(rest);
                }
            }
        }
        if let Some(preview) = self.preview.as_mut() {
            if *preview == old {
                *preview = new.to_path_buf();
            } else if was_dir {
                if let Ok(rest) = preview.strip_prefix(old) {
                    *preview = new.join(rest);
                }
            }
        }
    }

    /// Vuelve a pedir al sidecar la carga del espacio de trabajo actual
    /// (tras renombrar la solución o un proyecto, spec 076).
    fn reload_sidecar_workspace(&mut self, ctx: &egui::Context) {
        let Some((open_path, root)) = self
            .workspace
            .as_ref()
            .map(|ws| (ws.open_path.clone(), ws.root.clone()))
        else {
            return;
        };
        self.ensure_sidecar(ctx);
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "workspace/open",
            json!({ "path": open_path.to_string_lossy() }),
        );
        self.pending.insert(id, Pending::OpenWorkspace { root });
        self.sidecar_status = "Roslyn: cargando solución...".into();
    }

    /// Datos de solo lectura del diálogo de propiedades (spec 076, FR-006).
    fn build_properties(&self, kind: NodeKind, path: Option<PathBuf>) -> Option<PropertiesInfo> {
        let ws = self.workspace.as_ref()?;
        match kind {
            NodeKind::Solution => {
                let sol = ws.solution.as_ref();
                let ruta = path.unwrap_or_else(|| ws.open_path.clone());
                let nombre = sol
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| "—".to_string());
                let mut rows = vec![
                    ("Tipo".to_string(), "Solución".to_string()),
                    ("Nombre".to_string(), nombre.clone()),
                    ("Ruta".to_string(), ruta.display().to_string()),
                    (
                        "Proyectos".to_string(),
                        sol.map(|s| s.projects.len().to_string())
                            .unwrap_or_else(|| "0".to_string()),
                    ),
                ];
                if let Some(sol) = sol {
                    let included = sol
                        .projects
                        .iter()
                        .map(|p| p.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ");
                    rows.push((
                        "Proyectos incluidos".to_string(),
                        if included.is_empty() {
                            "—".to_string()
                        } else {
                            included
                        },
                    ));
                }
                let git = if let Some(branch) = &ws.git_branch {
                    format!("Rama «{branch}»")
                } else if ws.git_is_repo {
                    "Repositorio sin rama".to_string()
                } else {
                    "Sin repositorio".to_string()
                };
                rows.push(("Control de código fuente".to_string(), git));
                Some(PropertiesInfo {
                    title: format!("Propiedades de {nombre}"),
                    rows,
                })
            }
            _ => None,
        }
    }

    /// Abre la ventana de propiedades del proyecto (spec 083).
    fn open_project_properties(&mut self, path: PathBuf) -> bool {
        let project = {
            let Some(ws) = self.workspace.as_ref() else {
                return false;
            };
            let Some(sol) = ws.solution.as_ref() else {
                return false;
            };
            let key = solution::path_key(&path);
            sol.projects
                .iter()
                .find(|project| solution::path_key(&project.path) == key)
                .cloned()
        };
        let Some(project) = project else {
            return false;
        };
        let props = crate::properties::load_project_properties(&project);
        self.properties = None;
        self.project_properties = Some(ProjectPropertiesState::new(props));
        self.open_dialog(Dialog::Properties);
        true
    }

    fn close_project_properties_dialog(&mut self) {
        self.project_properties = None;
        self.dialog = Dialog::None;
    }

    /// Guarda los cambios pendientes, refresca el Explorador y recarga
    /// Roslyn si está cargado (spec 083, FR-005).
    fn save_project_properties_ui(&mut self, ctx: &egui::Context) -> bool {
        let result = match self.project_properties.as_mut() {
            Some(state) => {
                let result = crate::properties::save_project_properties(&mut state.props);
                match &result {
                    Ok(()) => state.save_error = None,
                    Err(err) => state.save_error = Some(err.clone()),
                }
                result
            }
            None => return false,
        };
        match result {
            Ok(()) => {
                self.refresh_workspace(ctx);
                if self.sidecar.is_some() {
                    self.reload_sidecar_workspace(ctx);
                }
                self.notify_status("Propiedades guardadas");
                true
            }
            Err(err) => {
                self.notify_status(err);
                false
            }
        }
    }

    /// Ventana modal grande de propiedades del proyecto (spec 083, FR-001).
    fn show_project_properties_dialog(&mut self, ctx: &egui::Context) {
        let still_present = self
            .project_properties
            .as_ref()
            .map(|state| {
                self.workspace
                    .as_ref()
                    .and_then(|ws| ws.solution.as_ref())
                    .map(|sol| {
                        let key = solution::path_key(&state.props.path);
                        sol.projects
                            .iter()
                            .any(|project| solution::path_key(&project.path) == key)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false);
        if !still_present {
            self.close_project_properties_dialog();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.close_project_properties_dialog();
            return;
        }

        let mut accept = false;
        let mut apply = false;
        let mut cancel = false;
        let mut close = false;
        if let Some(state) = self.project_properties.as_mut() {
            egui::Modal::new(egui::Id::new("vcs_project_properties_dialog"))
                .frame(dialog_frame())
                .show(ctx, |ui| {
                    draw_project_properties_window(
                        ui, state, &mut accept, &mut apply, &mut cancel, &mut close,
                    );
                });
        }
        if accept {
            if self.save_project_properties_ui(ctx) {
                close = true;
            }
        } else if apply {
            self.save_project_properties_ui(ctx);
        }
        if close || cancel {
            self.close_project_properties_dialog();
        }
    }

    /// Diálogo de propiedades de solo lectura (spec 076, FR-006).
    fn show_properties_dialog(&mut self, ctx: &egui::Context) {
        if self.properties.is_none() {
            self.dialog = Dialog::None;
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            self.properties = None;
            return;
        }
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_properties_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let Some(info) = self.properties.as_ref() else {
                    return;
                };
                dialog_header(ui, Icon::Properties, &info.title, &mut close);
                ui.add_space(8.0);
                egui::Grid::new("vcs_properties_grid")
                    .num_columns(2)
                    .spacing([18.0, 7.0])
                    .show(ui, |ui| {
                        for (key, value) in &info.rows {
                            ui.label(
                                RichText::new(key)
                                    .size(11.5)
                                    .color(theme::current().text_dim),
                            );
                            ui.label(
                                RichText::new(value)
                                    .size(11.5)
                                    .color(theme::current().text),
                            );
                            // `Grid` no salta de fila solo: hay que marcarlo.
                            ui.end_row();
                        }
                    });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() {
            close = true;
        }
        if close {
            self.dialog = Dialog::None;
            self.properties = None;
        }
    }

    /// Agrega un archivo existente al proyecto copiándolo (spec 076, FR-005).
    fn add_existing_file(&mut self, ctx: &egui::Context, dir: PathBuf) {
        let Some(src) = rfd::FileDialog::new()
            .set_title("Agregar archivo existente")
            .pick_file()
        else {
            return;
        };
        let Some(name) = src.file_name().map(|n| n.to_os_string()) else {
            return;
        };
        let dst = dir.join(name);
        if dst == src {
            // Mismo origen y destino: no hay nada que copiar (evita borrar
            // el original al sobrescribir).
            self.notify_status("El elemento ya está en el destino");
            return;
        }
        if dst.exists() {
            self.overwrite = Some(OverwriteRequest {
                src,
                dst,
                is_dir: false,
            });
            return;
        }
        self.finish_add_existing(ctx, src, dst, false);
    }

    /// Agrega una carpeta existente al proyecto copiándola (spec 076, FR-005).
    fn add_existing_folder(&mut self, ctx: &egui::Context, dir: PathBuf) {
        let Some(src) = rfd::FileDialog::new()
            .set_title("Agregar carpeta existente")
            .pick_folder()
        else {
            return;
        };
        let Some(name) = src.file_name().map(|n| n.to_os_string()) else {
            return;
        };
        let dst = dir.join(name);
        if dst == src {
            // Mismo origen y destino: no hay nada que copiar (evita borrar
            // el original al sobrescribir).
            self.notify_status("El elemento ya está en el destino");
            return;
        }
        if dst.exists() {
            self.overwrite = Some(OverwriteRequest {
                src,
                dst,
                is_dir: true,
            });
            return;
        }
        self.finish_add_existing(ctx, src, dst, true);
    }

    /// Copia el elemento al proyecto y refresca el Explorador (FR-005).
    fn finish_add_existing(
        &mut self,
        ctx: &egui::Context,
        src: PathBuf,
        dst: PathBuf,
        is_dir: bool,
    ) {
        let result = if is_dir {
            copy_dir_recursive(&src, &dst)
        } else {
            std::fs::copy(&src, &dst).map(|_| ())
        };
        match result {
            Ok(()) => {
                let name = dst
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| dst.display().to_string());
                self.log(
                    LogSource::App,
                    theme::current().text_dim,
                    format!("Agregado: {}", dst.display()),
                );
                self.notify_status(format!("Agregado «{name}»"));
                self.refresh_workspace(ctx);
            }
            Err(err) => {
                self.log(
                    LogSource::App,
                    theme::current().error,
                    format!("No se pudo agregar el elemento: {err}"),
                );
                self.notify_status("Error al agregar el elemento");
            }
        }
    }

    /// Confirma la sobrescritura antes de agregar un elemento que ya
    /// existe (spec 076, FR-005; constitución §4: nada destructivo sin
    /// confirmación).
    fn show_overwrite_modal(&mut self, ctx: &egui::Context) {
        // La petición se conserva en `self.overwrite` mientras el modal esté
        // abierto: si se tomara al entrar, el modal solo se dibujaría un
        // frame y desaparecería (spec 076, FR-005).
        if self.overwrite.is_none() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.overwrite = None;
            return;
        }
        let name = self
            .overwrite
            .as_ref()
            .and_then(|req| req.dst.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut accept = false;
        let mut cancel = false;
        // `close` solo lo escribe `dialog_header` (equis); cancelar o
        // cerrar con Esc descarta la petición pendiente.
        let mut close = false;
        egui::Modal::new(egui::Id::new("vcs_overwrite_modal"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(460.0);
                dialog_header(ui, Icon::Warning, "Elemento ya existente", &mut close);
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "Ya existe «{name}» en la carpeta de destino. ¿Deseas sobrescribirlo?"
                    ))
                    .size(12.5)
                    .color(theme::current().text),
                );
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Sobrescribir").clicked() {
                            accept = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if cancel || close {
            // Descarta la petición sin tocar el disco.
            self.overwrite = None;
            return;
        }
        if accept {
            let Some(req) = self.overwrite.take() else {
                return;
            };
            if req.is_dir && req.dst.exists() {
                if let Err(err) = std::fs::remove_dir_all(&req.dst) {
                    self.log(
                        LogSource::App,
                        theme::current().error,
                        format!("No se pudo reemplazar la carpeta: {err}"),
                    );
                    self.notify_status("Error al sobrescribir la carpeta");
                    return;
                }
            }
            self.finish_add_existing(ctx, req.src, req.dst, req.is_dir);
        }
    }

    /// Abre una terminal del sistema en `dir` (spec 076, FR-004). Prueba
    /// los candidatos de `terminal_attempts` hasta que uno arranque.
    fn open_terminal_at(&mut self, target: PathBuf) {
        // El nodo puede ser un archivo (`.sln`, `.csproj`): el directorio de
        // trabajo de la terminal es su carpeta contenedora (spec 076, FR-004).
        let dir = if target.is_dir() {
            target
        } else {
            target
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or(target)
        };
        let mut last_error = String::new();
        for (program, args) in terminal_attempts(&dir) {
            match self.runner.spawn_visible(
                JobKind::Run,
                "Abrir terminal",
                Path::new(&program),
                &args,
                Some(&dir),
                &[],
            ) {
                Ok(_) => {
                    self.log(
                        LogSource::App,
                        theme::current().text_dim,
                        format!("Terminal abierta en {}", dir.display()),
                    );
                    self.notify_status("Terminal abierta");
                    return;
                }
                Err(err) => {
                    last_error = format!("«{program}»: {err}");
                    self.log(
                        LogSource::App,
                        theme::current().text_dim,
                        format!("No se pudo abrir la terminal {last_error}"),
                    );
                }
            }
        }
        self.log(
            LogSource::App,
            theme::current().warning,
            format!(
                "No se encontró ninguna terminal disponible en el sistema ({last_error})"
            ),
        );
        self.notify_status("No hay ninguna terminal disponible");
    }
}

/// Validación del nombre al renombrar solución/proyecto (spec 076, FR-003).
/// Función pura: sin acceso al disco.
fn validate_item_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("El nombre no puede estar vacío".to_string());
    }
    if name == "." || name == ".." {
        return Err("Ese nombre no está permitido".to_string());
    }
    if let Some(c) = name
        .chars()
        .find(|c| matches!(*c, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || (*c as u32) < 32)
    {
        return Err(format!("El nombre no puede contener el carácter «{c}»"));
    }
    Ok(())
}

/// Sustituye `old` por `new` solo donde aparece como nombre de archivo
/// completo (precedido por comilla, separador de ruta o al inicio del
/// texto), para no tocar coincidencias parciales de otros proyectos.
fn replace_file_name(text: &str, old: &str, new: &str) -> (String, bool) {
    if old.is_empty() {
        return (text.to_string(), false);
    }
    let mut out = String::with_capacity(text.len());
    let mut changed = false;
    let mut start = 0;
    while let Some(pos) = text[start..].find(old) {
        let idx = start + pos;
        let boundary = match text[..idx].chars().next_back() {
            None => true,
            Some('"') | Some('\\') | Some('/') => true,
            _ => false,
        };
        if boundary {
            out.push_str(&text[start..idx]);
            out.push_str(new);
            changed = true;
        } else {
            out.push_str(&text[start..idx + old.len()]);
        }
        start = idx + old.len();
    }
    out.push_str(&text[start..]);
    (out, changed)
}

/// Actualiza la referencia de un proyecto renombrado dentro del `.sln` o
/// `.slnx`: sustituye la ruta referenciada y, si el nombre mostrado
/// coincidía con el archivo, también ese nombre. Devuelve `Ok(false)` si
/// no encontró ninguna referencia (spec 076, FR-003).
fn update_solution_reference(sol_path: &Path, old: &Path, new: &Path) -> Result<bool, String> {
    let old_name = old
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| "La ruta antigua no tiene nombre".to_string())?;
    let new_name = new
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| "La ruta nueva no tiene nombre".to_string())?;
    let text = std::fs::read_to_string(sol_path).map_err(|err| err.to_string())?;
    // 1) La ruta referenciada (`"sub\Foo.csproj"` → `"sub\Bar.csproj"`).
    let (mut updated, path_changed) = replace_file_name(&text, &old_name, &new_name);
    // 2) El nombre mostrado (`= "Foo",` → `= "Bar",`) si estaba en paridad
    //    con el archivo; en `.slnx` el nombre sale del propio archivo.
    let mut name_changed = false;
    if let (Some(old_stem), Some(new_stem)) = (old.file_stem(), new.file_stem()) {
        let from = format!("= \"{}\",", old_stem.to_string_lossy());
        let to = format!("= \"{}\",", new_stem.to_string_lossy());
        if updated.contains(&from) {
            updated = updated.replace(&from, &to);
            name_changed = true;
        }
    }
    if !path_changed && !name_changed {
        return Ok(false);
    }
    std::fs::write(sol_path, updated).map_err(|err| err.to_string())?;
    Ok(true)
}

/// Copia recursivamente una carpeta con sus archivos (spec 076, FR-005).
fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// Candidatos de terminal del sistema en orden de intento (spec 076,
/// FR-004). Función pura: `open_terminal_at` los lanza con
/// `spawn_visible` hasta que uno funcione.
#[cfg(windows)]
fn terminal_attempts(_dir: &Path) -> Vec<(String, Vec<String>)> {
    // `cmd.exe /k` arranca el prompt en el directorio de trabajo indicado
    // por `spawn_visible`, que además abre una consola nueva.
    vec![("cmd.exe".to_string(), vec!["/k".to_string()])]
}

#[cfg(not(windows))]
fn terminal_attempts(dir: &Path) -> Vec<(String, Vec<String>)> {
    let dir = dir.display().to_string();
    vec![
        (
            "x-terminal-emulator".to_string(),
            vec![format!("--working-directory={dir}")],
        ),
        (
            "gnome-terminal".to_string(),
            vec![format!("--working-directory={dir}")],
        ),
        (
            "konsole".to_string(),
            vec!["--workdir".to_string(), dir.clone()],
        ),
        (
            "xfce4-terminal".to_string(),
            vec![format!("--working-directory={dir}")],
        ),
    ]
}

// ---------------------------------------------------------------------- dialogs

impl App {
    fn show_dialogs(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        match self.dialog {
            Dialog::None => {}
            Dialog::NuGet => self.show_nuget_dialog(ctx, actions),
            Dialog::Emulator => self.show_emulator_dialog(ctx, actions),
            Dialog::Git => self.show_git_dialog(ctx, actions),
            Dialog::GoToLine => self.show_goto_dialog(ctx),
            Dialog::About => self.show_about_dialog(ctx),
            Dialog::Rename => self.show_rename_dialog(ctx),
            Dialog::Properties => {
                if self.project_properties.is_some() {
                    self.show_project_properties_dialog(ctx);
                } else {
                    self.show_properties_dialog(ctx);
                }
            }
            Dialog::RenameSymbol => self.show_rename_symbol_dialog(ctx),
        }
    }

    fn show_nuget_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }

        let has_workspace = self.workspace.is_some();
        let target_name = self
            .workspace
            .as_ref()
            .map(|ws| {
                ws.solution
                    .as_ref()
                    .map(|sol| format!("Solución '{}'", sol.name))
                    .unwrap_or_else(|| ws.root.display().to_string())
            })
            .unwrap_or_else(|| "Sin solución abierta".to_string());
        let vulnerable: Vec<VulnerablePackage> = self
            .workspace
            .as_ref()
            .map(|ws| ws.vulnerable.clone())
            .unwrap_or_default();
        let audit_done = self
            .workspace
            .as_ref()
            .map(|ws| ws.audit_done)
            .unwrap_or(false);
        let audit_running = self
            .workspace
            .as_ref()
            .map(|ws| ws.audit_running)
            .unwrap_or(false);
        let projects: Vec<(String, String, Vec<(String, String)>)> = self
            .workspace
            .as_ref()
            .and_then(|ws| ws.solution.as_ref())
            .map(|sol| {
                sol.projects
                    .iter()
                    .map(|project| {
                        let packages = project
                            .packages
                            .iter()
                            .map(|pkg| {
                                (
                                    pkg.id.clone(),
                                    pkg.version.clone().unwrap_or_else(|| "—".to_string()),
                                )
                            })
                            .collect::<Vec<_>>();
                        (project.name.clone(), project.target_label(), packages)
                    })
                    .collect()
            })
            .unwrap_or_default();
        let installed_count: usize = projects.iter().map(|(_, _, pkgs)| pkgs.len()).sum();
        let unique_vuln: usize = vulnerable
            .iter()
            .map(|pkg| pkg.id.to_lowercase())
            .collect::<HashSet<_>>()
            .len();
        let updating = self.runner.is_kind_active(JobKind::PackageUpdate);

        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_nuget_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(890.0);
                dialog_header(ui, Icon::Package, "Administrar paquetes NuGet", &mut close);
                ui.label(
                    RichText::new(target_name.clone())
                        .size(11.0)
                        .color(theme::current().text_dim),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let tabs = [
                        (0u8, format!("Vulnerabilidades ({unique_vuln})")),
                        (1u8, format!("Paquetes instalados ({installed_count})")),
                        (2u8, "Actualizar".to_string()),
                    ];
                    for (tab, label) in tabs {
                        let selected = self.nuget_tab == tab;
                        let response = ui.add(
                            egui::Button::new(
                                RichText::new(label)
                                    .font(if selected {
                                        theme::semibold(12.0)
                                    } else {
                                        FontId::proportional(12.0)
                                    })
                                    .color(if selected {
                                        theme::current().text_bright
                                    } else {
                                        theme::current().text_dim
                                    }),
                            )
                            .fill(if selected { theme::current().selected } else { Color32::TRANSPARENT })
                            .stroke(if selected {
                                Stroke::new(1.0_f32, theme::current().accent.gamma_multiply(0.6))
                            } else {
                                Stroke::NONE
                            })
                            .corner_radius(4.0)
                            .min_size(Vec2::new(0.0, 26.0)),
                        );
                        if response.clicked() {
                            self.nuget_tab = tab;
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if updating {
                            ui.label(
                                RichText::new("Actualizando paquete…")
                                    .size(11.0)
                                    .color(theme::current().accent_yellow),
                            );
                        }
                    });
                });
                ui.add_space(6.0);
                ui.separator();
                ui.add_space(6.0);

                if !has_workspace {
                    ui.add_space(30.0);
                    ui.vertical_centered(|ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(46.0), Sense::hover());
                        icons::paint(ui.painter(), rect, Icon::Package, theme::current().text_faint);
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new("No hay ninguna solución abierta")
                                .font(theme::semibold(14.0))
                                .color(theme::current().text),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(
                                "Abre una solución o un proyecto para administrar sus paquetes NuGet y analizar vulnerabilidades.",
                            )
                            .size(11.5)
                            .color(theme::current().text_dim),
                        );
                        ui.add_space(12.0);
                        if primary_button(ui, "Abrir solución o proyecto…").clicked() {
                            actions.push(UiAction::OpenSolution);
                            close = true;
                        }
                    });
                    ui.add_space(30.0);
                } else {
                    match self.nuget_tab {
                        0 => {
                            ui.horizontal(|ui| {
                                if primary_button_enabled(ui, "Analizar vulnerabilidades", !audit_running)
                                    .clicked()
                                {
                                    actions.push(UiAction::AuditPackages);
                                }
                                if secondary_button_enabled(ui, "Restaurar paquetes", !audit_running)
                                    .clicked()
                                {
                                    actions.push(UiAction::RestorePackages);
                                    self.show_output();
                                    close = true;
                                }
                                if audit_running {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new("Analizando paquetes NuGet…")
                                            .size(11.0)
                                            .color(theme::current().accent_yellow),
                                    );
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} paquete(s) vulnerable(s) en {} proyecto(s)",
                                            vulnerable.len(),
                                            projects.len()
                                        ))
                                        .size(10.5)
                                        .color(theme::current().text_faint),
                                    );
                                });
                            });
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical()
                                .id_salt("vcs_nuget_vuln_scroll")
                                .max_height(360.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if vulnerable.is_empty() {
                                        ui.add_space(24.0);
                                        if audit_done {
                                            ui.vertical_centered(|ui| {
                                                let (rect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(40.0),
                                                    Sense::hover(),
                                                );
                                                icons::paint(
                                                    ui.painter(),
                                                    rect,
                                                    Icon::Success,
                                                    theme::current().success,
                                                );
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new(
                                                        "No se encontraron paquetes NuGet con vulnerabilidades conocidas",
                                                    )
                                                    .font(theme::semibold(13.0))
                                                    .color(theme::current().text),
                                                );
                                                ui.label(
                                                    RichText::new(
                                                        "Se analizaron las dependencias directas y transitivas de la solución.",
                                                    )
                                                    .size(11.0)
                                                    .color(theme::current().text_dim),
                                                );
                                            });
                                        } else if audit_running {
                                            ui.vertical_centered(|ui| {
                                                ui.spinner();
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new("Analizando paquetes NuGet…")
                                                        .size(12.0)
                                                        .color(theme::current().text_dim),
                                                );
                                            });
                                        } else {
                                            ui.vertical_centered(|ui| {
                                                let (rect, _) = ui.allocate_exact_size(
                                                    Vec2::splat(40.0),
                                                    Sense::hover(),
                                                );
                                                icons::paint(
                                                    ui.painter(),
                                                    rect,
                                                    Icon::Shield,
                                                    theme::current().text_faint,
                                                );
                                                ui.add_space(6.0);
                                                ui.label(
                                                    RichText::new(
                                                        "Aún no se ha analizado esta solución",
                                                    )
                                                    .font(theme::semibold(13.0))
                                                    .color(theme::current().text),
                                                );
                                                ui.label(
                                                    RichText::new(
                                                        "Pulsa «Analizar vulnerabilidades» para consultar paquetes NuGet vulnerables conocidos.",
                                                    )
                                                    .size(11.0)
                                                    .color(theme::current().text_dim),
                                                );
                                            });
                                        }
                                    } else {
                                        for (n, pkg) in vulnerable.iter().enumerate() {
                                            ui.push_id(("vuln", n), |ui| {
                                                let color = runner::severity_color(&pkg.severity);
                                                egui::Frame::NONE
                                                    .fill(theme::current().panel_bg)
                                                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                                                    .corner_radius(6.0)
                                                    .inner_margin(egui::Margin::symmetric(12, 8))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            let (icon_rect, _) =
                                                                ui.allocate_exact_size(
                                                                    Vec2::splat(22.0),
                                                                    Sense::hover(),
                                                                );
                                                            icons::paint(
                                                                ui.painter(),
                                                                icon_rect,
                                                                Icon::Shield,
                                                                color,
                                                            );
                                                            ui.add_space(4.0);
                                                            ui.vertical(|ui| {
                                                                ui.horizontal(|ui| {
                                                                    ui.label(
                                                                        RichText::new(&pkg.id)
                                                                            .font(theme::semibold(12.5))
                                                                            .color(theme::current().text_bright),
                                                                    );
                                                                    let version = if pkg
                                                                        .version
                                                                        .is_empty()
                                                                    {
                                                                        "—".to_string()
                                                                    } else {
                                                                        format!("v{}", pkg.version)
                                                                    };
                                                                    ui.label(
                                                                        RichText::new(version)
                                                                            .size(11.0)
                                                                            .color(theme::current().text_dim),
                                                                    );
                                                                    if !pkg.severity.is_empty() {
                                                                        ui.label(
                                                                            RichText::new(format!(
                                                                                "· {}",
                                                                                severity_label(
                                                                                    &pkg.severity
                                                                                )
                                                                            ))
                                                                            .size(10.5)
                                                                            .color(color),
                                                                        );
                                                                    }
                                                                });
                                                                let mut meta = format!(
                                                                    "Proyecto: {}",
                                                                    pkg.project
                                                                );
                                                                if !pkg.framework.is_empty() {
                                                                    meta.push_str(&format!(
                                                                        " · Marco: {}",
                                                                        pkg.framework
                                                                    ));
                                                                }
                                                                ui.label(
                                                                    RichText::new(meta)
                                                                        .size(10.5)
                                                                        .color(theme::current().text_dim),
                                                                );
                                                                if let Some(url) =
                                                                    &pkg.advisory_url
                                                                {
                                                                    ui.horizontal(|ui| {
                                                                        let link = ui.add(
                                                                            egui::Label::new(
                                                                                RichText::new(
                                                                                    "Ver aviso de seguridad ↗",
                                                                                )
                                                                                .size(10.5)
                                                                                .color(theme::current().accent_blue),
                                                                            )
                                                                            .sense(Sense::click()),
                                                                        );
                                                                        if link
                                                                            .on_hover_text(url.clone())
                                                                            .clicked()
                                                                        {
                                                                            open_external_url(url);
                                                                        }
                                                                    });
                                                                }
                                                            });
                                                            ui.with_layout(
                                                                Layout::right_to_left(Align::Center),
                                                                |ui| {
                                                                    if primary_button_enabled(
                                                                        ui,
                                                                        "Actualizar",
                                                                        !updating,
                                                                    )
                                                                    .on_hover_text(
                                                                        "Ejecuta dotnet add package para actualizar a la versión más reciente",
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        self.spawn_package_update(
                                                                            &pkg.project,
                                                                            &pkg.id,
                                                                        );
                                                                        close = true;
                                                                    }
                                                                },
                                                            );
                                                        });
                                                    });
                                                ui.add_space(6.0);
                                            });
                                        }
                                    }
                                });
                        }
                        1 => {
                            ui.horizontal(|ui| {
                                if secondary_button_enabled(ui, "Restaurar paquetes", true).clicked()
                                {
                                    actions.push(UiAction::RestorePackages);
                                    self.show_output();
                                    close = true;
                                }
                                if secondary_button_enabled(ui, "Buscar actualizaciones", true)
                                    .clicked()
                                {
                                    actions.push(UiAction::OutdatedPackages);
                                    self.show_output();
                                    close = true;
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new("Pulsa «Actualizar» para instalar la versión más reciente de un paquete")
                                            .size(10.5)
                                            .color(theme::current().text_faint),
                                    );
                                });
                            });
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical()
                                .id_salt("vcs_nuget_installed_scroll")
                                .max_height(372.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if projects.is_empty() {
                                        ui.add_space(20.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                RichText::new("No hay proyectos C# cargados en esta solución")
                                                    .size(12.0)
                                                    .color(theme::current().text_dim),
                                            );
                                        });
                                    }
                                    for (project, target, packages) in &projects {
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            icons::row_icon(ui, Icon::Project, 14.0);
                                            ui.label(
                                                RichText::new(project)
                                                    .font(theme::semibold(12.5))
                                                    .color(theme::current().text_bright),
                                            );
                                            ui.label(
                                                RichText::new(target)
                                                    .size(10.5)
                                                    .color(theme::current().text_faint),
                                            );
                                        });
                                        if packages.is_empty() {
                                            ui.label(
                                                RichText::new("    Sin paquetes NuGet instalados")
                                                    .size(11.0)
                                                    .color(theme::current().text_faint),
                                            );
                                        }
                                        for (pkg_id, version) in packages {
                                            ui.push_id(("installed", project, pkg_id), |ui| {
                                                let (rect, _) = ui.allocate_exact_size(
                                                    Vec2::new(ui.available_width(), 24.0),
                                                    Sense::hover(),
                                                );
                                                if ui.rect_contains_pointer(rect) {
                                                    ui.painter().rect_filled(
                                                        rect,
                                                        3.0,
                                                        theme::current().hover,
                                                    );
                                                }
                                                let icon_rect = Rect::from_center_size(
                                                    Pos2::new(
                                                        rect.min.x + 18.0,
                                                        rect.center().y,
                                                    ),
                                                    Vec2::splat(13.0),
                                                );
                                                icons::paint(
                                                    ui.painter(),
                                                    icon_rect,
                                                    Icon::Package,
                                                    Icon::Package.tint(),
                                                );
                                                ui.painter().text(
                                                    Pos2::new(
                                                        rect.min.x + 32.0,
                                                        rect.center().y,
                                                    ),
                                                    Align2::LEFT_CENTER,
                                                    pkg_id,
                                                    FontId::proportional(12.0),
                                                    theme::current().text,
                                                );
                                                let ver_text = format!("v{version}");
                                                let (ver_rect, _) = ui.allocate_exact_size(
                                                    Vec2::new(90.0, 24.0),
                                                    Sense::hover(),
                                                );
                                                ui.painter().text(
                                                    Pos2::new(
                                                        ver_rect.min.x + 50.0,
                                                        ver_rect.center().y,
                                                    ),
                                                    Align2::LEFT_CENTER,
                                                    ver_text,
                                                    FontId::monospace(10.5),
                                                    theme::current().text_dim,
                                                );
                                                let update_rect = Rect::from_min_max(
                                                    Pos2::new(rect.max.x - 68.0, rect.min.y + 2.0),
                                                    Pos2::new(rect.max.x - 4.0, rect.max.y - 2.0),
                                                );
                                                let update_resp = ui.interact(
                                                    update_rect,
                                                    ui.id().with(("upd", pkg_id)),
                                                    Sense::click(),
                                                );
                                                let hovered = update_resp.hovered();
                                                if hovered {
                                                    ui.painter().rect_filled(
                                                        update_rect,
                                                        3.0,
                                                        theme::current().selected,
                                                    );
                                                }
                                                ui.painter().text(
                                                    update_rect.center(),
                                                    Align2::CENTER_CENTER,
                                                    "Actualizar",
                                                    FontId::proportional(10.5),
                                                    if hovered {
                                                        theme::current().text_bright
                                                    } else {
                                                        theme::current().accent_blue
                                                    },
                                                );
                                                if update_resp
                                                    .on_hover_text(
                                                        "Actualizar a la versión más reciente",
                                                    )
                                                    .clicked()
                                                {
                                                    self.spawn_package_update(project, pkg_id);
                                                    close = true;
                                                }
                                            });
                                        }
                                        ui.add_space(4.0);
                                        ui.separator();
                                    }
                                });
                        }
                        _ => {
                            ui.label(
                                RichText::new("Actualizar paquetes NuGet")
                                    .font(theme::semibold(14.0))
                                    .color(theme::current().text_bright),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(
                                    "Busca paquetes que tienen versiones más recientes disponibles en los orígenes configurados. El resultado de «dotnet list package --outdated» se muestra en el panel Salida.",
                                )
                                .size(11.5)
                                .color(theme::current().text_dim),
                            );
                            ui.add_space(12.0);
                            ui.horizontal(|ui| {
                                if primary_button(ui, "Buscar actualizaciones").clicked() {
                                    actions.push(UiAction::OutdatedPackages);
                                    self.show_output();
                                    close = true;
                                }
                                if secondary_button(ui, "Restaurar paquetes").clicked() {
                                    actions.push(UiAction::RestorePackages);
                                    self.show_output();
                                    close = true;
                                }
                                if secondary_button(ui, "Analizar vulnerabilidades").clicked() {
                                    actions.push(UiAction::AuditPackages);
                                }
                            });
                            ui.add_space(16.0);
                            ui.label(
                                RichText::new("También puedes actualizar un paquete concreto desde la pestaña «Paquetes instalados».")
                                    .size(11.0)
                                    .color(theme::current().text_faint),
                            );
                            ui.add_space(200.0);
                        }
                    }
                }

                ui.add_space(6.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            "Datos obtenidos con «dotnet list package --vulnerable --include-transitive»",
                        )
                        .size(10.5)
                        .color(theme::current().text_faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });

        if response.backdrop_response.clicked() {
            close = true;
        }
        if close {
            self.dialog = Dialog::None;
        }
    }

    fn show_emulator_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }

        let sdk = self.emulator_sdk.clone();
        let emulator_installed = sdk.as_deref().and_then(emulator_exe).is_some();
        let avdmanager_available = sdk.as_deref().and_then(|s| sdk_tool(s, "avdmanager")).is_some();
        let avds = self.avds.clone();
        let listing = self.avd_list_job.is_some();
        let emulator_running = self.runner.is_kind_active(JobKind::EmulatorStart);
        let creating = self.runner.is_kind_active(JobKind::EmulatorCreate);
        let installing = self.runner.is_kind_active(JobKind::AndroidDependencies);

        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_emulator_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(760.0);
                dialog_header(ui, Icon::Android, "Emulador de Android", &mut close);
                ui.label(
                    RichText::new(
                        "Administra dispositivos virtuales Android (AVD) y ejecuta aplicaciones .NET MAUI o Android.",
                    )
                    .size(11.0)
                    .color(theme::current().text_dim),
                );
                ui.add_space(10.0);

                // SDK status card.
                egui::Frame::NONE
                    .fill(theme::current().panel_bg)
                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            match &sdk {
                                Some(_) => icons::paint(
                                    ui.painter(),
                                    icon_rect,
                                    Icon::Success,
                                    theme::current().success,
                                ),
                                None => icons::paint(
                                    ui.painter(),
                                    icon_rect,
                                    Icon::Warning,
                                    theme::current().warning,
                                ),
                            }
                            ui.vertical(|ui| {
                                match &sdk {
                                    Some(path) => {
                                        ui.label(
                                            RichText::new("SDK de Android detectado")
                                                .font(theme::semibold(11.5))
                                                .color(theme::current().text),
                                        );
                                        ui.label(
                                            RichText::new(path.display().to_string())
                                                .size(10.5)
                                                .color(theme::current().text_dim),
                                        );
                                    }
                                    None => {
                                        ui.label(
                                            RichText::new("SDK de Android no encontrado")
                                                .font(theme::semibold(11.5))
                                                .color(theme::current().warning),
                                        );
                                        ui.label(
                                            RichText::new(
                                                "Instala las herramientas de línea de comandos de Android y define ANDROID_HOME o instálalas en %LOCALAPPDATA%\\Android\\Sdk.",
                                            )
                                            .size(10.5)
                                            .color(theme::current().text_dim),
                                        );
                                    }
                                }
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if primary_button_enabled(
                                ui,
                                "Instalar herramientas de Android",
                                sdk.is_some() && !installing,
                            )
                            .on_hover_text(
                                "Instala emulator, platform-tools, platforms;android-35 y la imagen del sistema Android 15",
                            )
                            .clicked()
                            {
                                actions.push(UiAction::InstallAndroidTools);
                                self.show_output();
                                close = true;
                            }
                            if secondary_button_enabled(ui, "Instalar carga de trabajo MAUI", true)
                                .clicked()
                            {
                                actions.push(UiAction::InstallMaui);
                                self.show_output();
                                close = true;
                            }
                            if let Some(sdk) = &sdk {
                                if secondary_button_enabled(ui, "Abrir carpeta del SDK", true)
                                    .clicked()
                                {
                                    reveal_in_file_explorer(sdk);
                                }
                            }
                            if installing {
                                ui.spinner();
                                ui.label(
                                    RichText::new("Instalando herramientas…")
                                        .size(10.5)
                                        .color(theme::current().accent_yellow),
                                );
                            }
                        });
                    });

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Dispositivos virtuales")
                            .font(theme::semibold(12.5))
                            .color(theme::current().text_bright),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if emulator_running {
                            if secondary_button(ui, "Detener emulador").clicked() {
                                self.runner.stop_kind(JobKind::EmulatorStart);
                                self.set_status("Deteniendo emulador…");
                                close = true;
                            }
                        }
                        if icons::small_button(
                            ui,
                            Icon::Refresh,
                            "Actualizar lista de emuladores",
                            sdk.is_some(),
                        )
                        .clicked()
                        {
                            self.spawn_avd_list();
                        }
                    });
                });
                ui.add_space(4.0);
                egui::Frame::NONE
                    .fill(theme::current().panel_bg)
                    .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.set_min_height(98.0);
                        if sdk.is_none() {
                            ui.add_space(22.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(
                                        "Configura el SDK de Android para poder crear e iniciar emuladores.",
                                    )
                                    .size(11.5)
                                    .color(theme::current().text_dim),
                                );
                            });
                            ui.add_space(22.0);
                        } else if !emulator_installed {
                            ui.add_space(18.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(
                                        "El emulador de Android no está instalado. Usa «Instalar herramientas de Android» para descargarlo.",
                                    )
                                    .size(11.5)
                                    .color(theme::current().warning),
                                );
                            });
                            ui.add_space(18.0);
                        } else if listing {
                            ui.add_space(22.0);
                            ui.vertical_centered(|ui| {
                                ui.spinner();
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("Cargando emuladores…")
                                        .size(11.5)
                                        .color(theme::current().text_dim),
                                );
                            });
                            ui.add_space(22.0);
                        } else if avds.is_empty() {
                            ui.add_space(22.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(
                                        "No hay emuladores creados todavía. Crea uno nuevo aquí abajo.",
                                    )
                                    .size(11.5)
                                    .color(theme::current().text_dim),
                                );
                            });
                            ui.add_space(22.0);
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("vcs_avd_scroll")
                                .max_height(140.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    for avd in &avds {
                                        let (rect, response) = ui.allocate_exact_size(
                                            Vec2::new(ui.available_width(), 32.0),
                                            Sense::click(),
                                        );
                                        if response.hovered() {
                                            ui.painter().rect_filled(rect, 4.0, theme::current().hover);
                                        }
                                        let icon_rect = Rect::from_center_size(
                                            Pos2::new(rect.min.x + 16.0, rect.center().y),
                                            Vec2::splat(16.0),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            Icon::Phone,
                                            Icon::Phone.tint(),
                                        );
                                        ui.painter().text(
                                            Pos2::new(rect.min.x + 32.0, rect.center().y),
                                            Align2::LEFT_CENTER,
                                            avd,
                                            theme::semibold(12.0),
                                            theme::current().text,
                                        );
                                        let start_rect = Rect::from_min_max(
                                            Pos2::new(rect.max.x - 82.0, rect.min.y + 3.0),
                                            Pos2::new(rect.max.x - 6.0, rect.max.y - 3.0),
                                        );
                                        let start_resp = ui.interact(
                                            start_rect,
                                            ui.id().with(("avd_start", avd)),
                                            Sense::click(),
                                        );
                                        let hovered = start_resp.hovered();
                                        ui.painter().rect_filled(
                                            start_rect,
                                            4.0,
                                            if hovered { theme::current().accent } else { theme::current().selected },
                                        );
                                        ui.painter().text(
                                            start_rect.center(),
                                            Align2::CENTER_CENTER,
                                            "Iniciar",
                                            FontId::proportional(11.0),
                                            if hovered {
                                                Color32::WHITE
                                            } else {
                                                theme::current().text_bright
                                            },
                                        );
                                        if start_resp
                                            .on_hover_text(format!("Iniciar el emulador {avd}"))
                                            .clicked()
                                        {
                                            self.spawn_start_avd(avd);
                                            close = true;
                                        }
                                    }
                                });
                        }
                    });

                ui.add_space(12.0);
                ui.label(
                    RichText::new("Crear un dispositivo virtual nuevo")
                        .font(theme::semibold(12.5))
                        .color(theme::current().text_bright),
                );
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Nombre").size(11.0).color(theme::current().text_dim));
                    ui.add(
                        egui::TextEdit::singleline(&mut self.emulator_name)
                            .desired_width(210.0)
                            .text_color(theme::current().text)
                            .background_color(theme::current().ide_bg)
                            .margin(egui::Margin::symmetric(6, 4)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Imagen del sistema")
                            .size(11.0)
                            .color(theme::current().text_dim),
                    );
                    egui::ComboBox::from_id_salt("vcs_avd_image")
                        .width(330.0)
                        .selected_text(
                            RichText::new(android_image_label(&self.emulator_image))
                                .size(11.5)
                                .color(theme::current().text),
                        )
                        .show_ui(ui, |ui| {
                            for image in ANDROID_IMAGES {
                                ui.selectable_value(
                                    &mut self.emulator_image,
                                    image.to_string(),
                                    android_image_label(image),
                                );
                            }
                        });
                });
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "La imagen debe estar descargada (sdkmanager). «Instalar herramientas de Android» descarga emulator, platform-tools, platforms;android-35 y la imagen Android 15 (Google APIs, x86_64).",
                    )
                    .size(10.5)
                    .color(theme::current().text_faint),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if primary_button_enabled(
                        ui,
                        if creating { "Creando emulador…" } else { "Crear emulador" },
                        avdmanager_available && !creating,
                    )
                    .clicked()
                    {
                        self.spawn_create_avd();
                    }
                    if creating {
                        ui.spinner();
                    }
                    ui.label(
                        RichText::new(
                            "Se ejecuta «avdmanager create avd --force» con la imagen seleccionada.",
                        )
                        .size(10.5)
                        .color(theme::current().text_faint),
                    );
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(
                            "Consejo: habilita la virtualización de CPU (Intel VT-x / AMD-V) para un rendimiento óptimo.",
                        )
                        .size(10.5)
                        .color(theme::current().text_faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });

        if response.backdrop_response.clicked() {
            close = true;
        }
        if close {
            self.dialog = Dialog::None;
        }
    }

    fn show_git_dialog(&mut self, ctx: &egui::Context, actions: &mut Vec<UiAction>) {
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }

        let workspace_info = self.workspace.as_ref().map(|ws| {
            (
                ws.root.clone(),
                ws.git_is_repo,
                ws.git_branch.clone(),
                ws.git_dirty,
                ws.git_status_lines.clone(),
            )
        });
        let status_running = self.runner.is_kind_active(JobKind::GitStatus);
        let operation_running = self.runner.is_kind_active(JobKind::GitInit)
            || self.runner.is_kind_active(JobKind::GitAdd)
            || self.runner.is_kind_active(JobKind::GitCommit)
            || self.runner.is_kind_active(JobKind::GitPull)
            || self.runner.is_kind_active(JobKind::GitPush);

        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_git_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(730.0);
                dialog_header(ui, Icon::Git, "Cambios de Git", &mut close);

                match workspace_info {
                    None => {
                        ui.label(
                            RichText::new(
                                "Abre una carpeta o una solución para usar el control de código fuente.",
                            )
                            .size(12.0)
                            .color(theme::current().text_dim),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if primary_button(ui, "Abrir carpeta…").clicked() {
                                actions.push(UiAction::OpenFolder);
                                close = true;
                            }
                            if secondary_button(ui, "Abrir solución…").clicked() {
                                actions.push(UiAction::OpenSolution);
                                close = true;
                            }
                        });
                        ui.add_space(10.0);
                    }
                    Some((root, is_repo, branch, dirty, status_lines)) => {
                        ui.label(
                            RichText::new(root.display().to_string())
                                .size(10.5)
                                .color(theme::current().text_faint),
                        );
                        ui.add_space(8.0);
                        if !is_repo {
                            egui::Frame::NONE
                                .fill(theme::current().panel_bg)
                                .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(14, 14))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (icon_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(30.0),
                                            Sense::hover(),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            Icon::Git,
                                            theme::current().git_orange,
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(
                                                    "Esta carpeta no es un repositorio Git",
                                                )
                                                .font(theme::semibold(13.0))
                                                .color(theme::current().text_bright),
                                            );
                                            ui.label(
                                                RichText::new(
                                                    "Inicializa un repositorio para controlar los cambios o clona uno existente.",
                                                )
                                                .size(11.0)
                                                .color(theme::current().text_dim),
                                            );
                                        });
                                    });
                                    ui.add_space(12.0);
                                    ui.horizontal(|ui| {
                                        if primary_button_enabled(
                                            ui,
                                            "Inicializar repositorio",
                                            !operation_running,
                                        )
                                        .clicked()
                                        {
                                            actions.push(UiAction::GitInit);
                                            close = true;
                                        }
                                        if secondary_button(ui, "Clonar repositorio…").clicked() {
                                            actions.push(UiAction::CloneRepo);
                                            close = true;
                                        }
                                    });
                                });
                            ui.add_space(10.0);
                        } else {
                            let branch_name =
                                branch.clone().unwrap_or_else(|| "HEAD".to_string());
                            egui::Frame::NONE
                                .fill(theme::current().panel_bg)
                                .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (icon_rect, _) = ui.allocate_exact_size(
                                            Vec2::splat(18.0),
                                            Sense::hover(),
                                        );
                                        icons::paint(
                                            ui.painter(),
                                            icon_rect,
                                            Icon::Git,
                                            theme::current().git_orange,
                                        );
                                        ui.label(
                                            RichText::new(&branch_name)
                                                .font(theme::semibold(12.5))
                                                .color(theme::current().text_bright),
                                        );
                                        if dirty {
                                            ui.label(
                                                RichText::new("● Cambios sin confirmar")
                                                    .size(11.0)
                                                    .color(theme::current().warning),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new("✓ Sin cambios pendientes")
                                                    .size(11.0)
                                                    .color(theme::current().success),
                                            );
                                        }
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            if icons::small_button(
                                                ui,
                                                Icon::Refresh,
                                                "Actualizar estado de Git",
                                                !status_running,
                                            )
                                            .clicked()
                                            {
                                                self.spawn_git_status(root.clone());
                                            }
                                            if secondary_button_enabled(
                                                ui,
                                                "Insertar (push)",
                                                !operation_running,
                                            )
                                            .clicked()
                                            {
                                                actions.push(UiAction::GitPush);
                                                close = true;
                                            }
                                            if secondary_button_enabled(
                                                ui,
                                                "Actualizar (pull)",
                                                !operation_running,
                                            )
                                            .clicked()
                                            {
                                                actions.push(UiAction::GitPull);
                                                close = true;
                                            }
                                        });
                                    });
                                });

                            ui.add_space(10.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Cambios locales")
                                        .font(theme::semibold(12.0))
                                        .color(theme::current().text_bright),
                                );
                                ui.label(
                                    RichText::new(format!("({} archivo(s))", status_lines.len()))
                                        .size(10.5)
                                        .color(theme::current().text_faint),
                                );
                                if status_running {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new("Actualizando estado…")
                                            .size(10.5)
                                            .color(theme::current().accent_yellow),
                                    );
                                }
                            });
                            ui.add_space(4.0);
                            egui::Frame::NONE
                                .fill(theme::current().panel_bg)
                                .stroke(Stroke::new(1.0_f32, theme::current().border_soft))
                                .corner_radius(6.0)
                                .inner_margin(egui::Margin::symmetric(8, 6))
                                .show(ui, |ui| {
                                    ui.set_min_height(120.0);
                                    egui::ScrollArea::vertical()
                                        .id_salt("vcs_git_changes")
                                        .max_height(170.0)
                                        .auto_shrink([false, true])
                                        .show(ui, |ui| {
                                            if status_lines.is_empty() {
                                                ui.add_space(30.0);
                                                ui.vertical_centered(|ui| {
                                                    ui.label(
                                                        RichText::new(
                                                            "No hay cambios locales en el área de trabajo.",
                                                        )
                                                        .size(11.5)
                                                        .color(theme::current().text_dim),
                                                    );
                                                });
                                                ui.add_space(30.0);
                                            }
                                            for line in &status_lines {
                                                let code = line.get(0..2).unwrap_or("");
                                                let file = line.get(2..).unwrap_or(line).trim();
                                                let color = match code.trim() {
                                                    "??" => theme::current().accent_green,
                                                    "D" | "DD" => theme::current().error,
                                                    "A" => theme::current().success,
                                                    "M" | "MM" | "AM" => theme::current().warning,
                                                    "R" | "RM" => theme::current().info,
                                                    "U" | "UU" => theme::current().error,
                                                    _ => theme::current().text_dim,
                                                };
                                                ui.horizontal(|ui| {
                                                    ui.label(
                                                        RichText::new(format!("{code:>2}"))
                                                            .font(FontId::monospace(11.0))
                                                            .color(color),
                                                    );
                                                    ui.label(
                                                        RichText::new(file)
                                                            .font(FontId::monospace(11.0))
                                                            .color(theme::current().text),
                                                    );
                                                });
                                            }
                                        });
                                });

                            ui.add_space(10.0);
                            ui.label(
                                RichText::new("Confirmar cambios")
                                    .font(theme::semibold(12.0))
                                    .color(theme::current().text_bright),
                            );
                            ui.add_space(3.0);
                            ui.add(
                                egui::TextEdit::multiline(&mut self.git_commit_message)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(2)
                                    .hint_text(
                                        RichText::new("Describe los cambios realizados…")
                                            .size(11.5)
                                            .color(theme::current().text_faint),
                                    )
                                    .text_color(theme::current().text)
                                    .background_color(theme::current().ide_bg)
                                    .margin(egui::Margin::symmetric(8, 6)),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if secondary_button_enabled(
                                    ui,
                                    "Preparar todo (git add -A)",
                                    !operation_running,
                                )
                                .clicked()
                                {
                                    actions.push(UiAction::GitAdd);
                                    close = true;
                                }
                                if primary_button_enabled(
                                    ui,
                                    "Confirmar cambios",
                                    !operation_running
                                        && !self.git_commit_message.trim().is_empty(),
                                )
                                .on_hover_text("Ejecuta git commit -m con el mensaje escrito")
                                .clicked()
                                {
                                    actions.push(UiAction::GitCommit);
                                    close = true;
                                }
                                if secondary_button(ui, "Ver salida").clicked() {
                                    self.show_output();
                                    close = true;
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(
                                            "Los resultados de Git se muestran en el panel Salida.",
                                        )
                                        .size(10.5)
                                        .color(theme::current().text_faint),
                                    );
                                });
                            });
                        }
                    }
                }

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Visual Code Sharp · Control de código fuente Git")
                            .size(10.5)
                            .color(theme::current().text_faint),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });

        if response.backdrop_response.clicked() {
            close = true;
        }
        if close {
            self.dialog = Dialog::None;
        }
    }

    fn show_goto_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
            return;
        }
        let line_info = self.active.and_then(|idx| self.docs.get(idx)).map(|doc| {
            let (line, _) = doc.char_to_line_col(doc.cursor);
            (line + 1, doc.line_count().max(1))
        });
        let mut go = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_goto_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(380.0);
                dialog_header(ui, Icon::ArrowRight, "Ir a la línea", &mut close);
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.goto_query)
                        .id(egui::Id::new("vcs_goto_input"))
                        .desired_width(f32::INFINITY)
                        .hint_text(
                            RichText::new("Número de línea")
                                .size(12.0)
                                .color(theme::current().text_faint),
                        )
                        .text_color(theme::current().text)
                        .background_color(theme::current().ide_bg)
                        .margin(egui::Margin::symmetric(8, 6)),
                );
                if self.dialog_focus {
                    edit.request_focus();
                    self.dialog_focus = false;
                }
                if edit.changed() {
                    self.goto_query.retain(|c| c.is_ascii_digit());
                }
                if edit.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    go = true;
                }
                ui.add_space(6.0);
                match line_info {
                    Some((line, total)) => {
                        ui.label(
                            RichText::new(format!("Línea actual: {line} de {total}"))
                                .size(10.5)
                                .color(theme::current().text_dim),
                        );
                    }
                    None => {
                        ui.label(
                            RichText::new("No hay ningún documento activo")
                                .size(10.5)
                                .color(theme::current().warning),
                        );
                    }
                }
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Ir").clicked() {
                            go = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() {
            close = true;
        }
        if go {
            if self.active.is_some() {
                self.goto_line(ctx);
            } else {
                self.set_status("No hay ningún documento activo");
            }
        } else if close {
            self.dialog = Dialog::None;
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("vcs_code_editor")));
        }
    }

    fn show_about_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.dialog = Dialog::None;
            return;
        }
        let mut close = false;
        let app_icon = self.app_icon.clone();
        let response = egui::Modal::new(egui::Id::new("vcs_about_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                let width = 480.0f32.min(ui.available_width());
                ui.set_width(width);
                dialog_header(ui, Icon::Info, "Acerca de Visual Code Sharp", &mut close);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if let Some(texture) = &app_icon {
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                        ui.painter().image(
                            texture.id(),
                            rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                        ui.add_space(8.0);
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} {}",
                                about::APP_NAME,
                                updater::installed_version()
                            ))
                            .font(theme::semibold(15.0))
                            .color(theme::current().text_bright),
                        );
                        ui.label(
                            RichText::new(about::APP_TAGLINE)
                                .size(11.0)
                                .color(theme::current().text_dim),
                        );
                    });
                });
                ui.add_space(14.0);
                about_heading(ui, "Repositorio en GitHub");
                link_button(ui, about::REPOSITORY_URL, about::REPOSITORY_URL);
                ui.add_space(12.0);
                about_heading(ui, "Autor");
                link_button(ui, about::AUTHOR_NAME, about::AUTHOR_URL);
                link_button(ui, about::AUTHOR_URL, about::AUTHOR_URL);
                ui.add_space(12.0);
                about_heading(ui, "Otros proyectos Open Source");
                for project in about::PROJECTS {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("•")
                                .size(11.0)
                                .color(theme::current().text_faint),
                        );
                        link_button(ui, project.name, project.url);
                        ui.label(
                            RichText::new(format!("— {}", project.description))
                                .size(11.0)
                                .color(theme::current().text_dim),
                        );
                    });
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() {
            close = true;
        }
        if close {
            self.dialog = Dialog::None;
        }
    }
}

// ---------------------------------------------------------------------- UI helpers

fn progress_bar(ui: &mut egui::Ui, progress: Option<f32>, color: Color32) {
    let width = ui.available_width().clamp(200.0, 520.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 12.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 6.0, theme::current().launch_search_box);
    match progress {
        Some(progress) => {
            let filled = rect.width() * progress.clamp(0.0, 1.0);
            if filled > 0.5 {
                let fill = Rect::from_min_size(rect.min, Vec2::new(filled, rect.height()));
                ui.painter().rect_filled(fill, 6.0, color);
            }
        }
        None => {
            // Avance indeterminado: un segmento recorre la barra de ida y vuelta.
            let t = (ui.input(|i| i.time) * 0.6).fract() as f32;
            let segment = rect.width() * 0.28;
            let travel = rect.width() - segment;
            let x = rect.min.x + travel * t;
            let fill = Rect::from_min_max(
                egui::pos2(x, rect.min.y),
                egui::pos2(x + segment, rect.max.y),
            );
            ui.painter().rect_filled(fill, 6.0, color);
        }
    }
}

/// Dibuja la ventana de propiedades del proyecto (spec 083).
fn draw_project_properties_window(
    ui: &mut egui::Ui,
    state: &mut ProjectPropertiesState,
    accept: &mut bool,
    apply: &mut bool,
    cancel: &mut bool,
    close: &mut bool,
) {
    let palette = theme::current();
    let screen = ui.ctx().screen_rect();
    let width = 1080.0_f32.min(screen.width() - 32.0).max(340.0);
    let height = 740.0_f32.min(screen.height() - 32.0).max(260.0);
    ui.set_width(width);
    ui.set_min_height(height);

    // Cabecera: título a la izquierda; búsqueda y cerrar a la derecha.
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        icons::paint(ui.painter(), rect, Icon::Properties, Icon::Properties.tint());
        ui.add_space(2.0);
        let title = format!("Propiedades de {}", state.props.project_name);
        ui.label(
            RichText::new(title)
                .font(theme::semibold(17.0))
                .color(palette.text_bright),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::small_button(ui, Icon::Close, "Cerrar", true).clicked() {
                *close = true;
            }
            ui.add_space(8.0);
            ui.add(
                egui::TextEdit::singleline(&mut state.search)
                    .id(egui::Id::new("vcs_project_properties_search"))
                    .hint_text(
                        RichText::new("Buscar propiedades…")
                            .size(11.5)
                            .color(palette.text_faint),
                    )
                    .desired_width(230.0_f32.min(width * 0.35))
                    .text_color(palette.text)
                    .background_color(palette.ide_bg)
                    .margin(egui::Margin::symmetric(8, 5)),
            );
        });
    });
    ui.add_space(8.0);

    let footer_height = 56.0;
    let body_height = (height - footer_height - 8.0).max(120.0);
    let tree_width = 250.0_f32.min(width * 0.30).max(190.0);
    let tree_outer_width = tree_width + 16.0;
    let panel_width = (width - tree_outer_width - 10.0).max(180.0);

    let pages = crate::properties::pages_for(&state.props);
    let filtered = crate::properties::filter_tree(&pages, &state.search);
    if !filtered.is_empty() && !filtered.iter().any(|page| page.id == state.selected_page) {
        state.selected_page = filtered[0].id;
    }

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(tree_outer_width, body_height),
            Layout::top_down(Align::LEFT),
            |ui| {
                egui::Frame::NONE
                    .fill(palette.panel_bg)
                    .stroke(Stroke::new(1.0_f32, palette.border_soft))
                    .corner_radius(4.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(tree_width);
                        egui::ScrollArea::vertical()
                            .id_salt("vcs_project_properties_tree_scroll")
                            .auto_shrink([false, false])
                            .max_height(body_height - 16.0)
                            .show(ui, |ui| {
                                if filtered.is_empty() {
                                    ui.label(
                                        RichText::new("Sin coincidencias")
                                            .size(12.0)
                                            .color(palette.text_dim),
                                    );
                                } else {
                                    let mut index = 0;
                                    while index < filtered.len() {
                                        if let Some(category) = filtered[index].category {
                                            ui.label(
                                                RichText::new(category)
                                                    .font(theme::semibold(12.5))
                                                    .color(palette.text_bright),
                                            );
                                            while index < filtered.len()
                                                && filtered[index].category == Some(category)
                                            {
                                                let page = &filtered[index];
                                                let active = state.selected_page == page.id;
                                                let (rect, response) = ui.allocate_exact_size(
                                                    Vec2::new(ui.available_width(), 24.0),
                                                    Sense::click(),
                                                );
                                                let fill = if active {
                                                    palette.selected
                                                } else if response.hovered() {
                                                    palette.hover
                                                } else {
                                                    Color32::TRANSPARENT
                                                };
                                                ui.painter().rect_filled(rect, 3.0, fill);
                                                ui.painter().text(
                                                    rect.left_center() + Vec2::new(14.0, 0.0),
                                                    Align2::LEFT_CENTER,
                                                    page.title,
                                                    FontId::proportional(12.5),
                                                    if active {
                                                        palette.text_bright
                                                    } else {
                                                        palette.text
                                                    },
                                                );
                                                let response = response.on_hover_cursor(
                                                    egui::CursorIcon::PointingHand,
                                                );
                                                if response.clicked() {
                                                    state.selected_page = page.id;
                                                }
                                                index += 1;
                                            }
                                        } else {
                                            let page = &filtered[index];
                                            let active = state.selected_page == page.id;
                                            let (rect, response) = ui.allocate_exact_size(
                                                Vec2::new(ui.available_width(), 24.0),
                                                Sense::click(),
                                            );
                                            let fill = if active {
                                                palette.selected
                                            } else if response.hovered() {
                                                palette.hover
                                            } else {
                                                Color32::TRANSPARENT
                                            };
                                            ui.painter().rect_filled(rect, 3.0, fill);
                                            ui.painter().text(
                                                rect.left_center(),
                                                Align2::LEFT_CENTER,
                                                page.title,
                                                FontId::proportional(12.5),
                                                if active {
                                                    palette.text_bright
                                                } else {
                                                    palette.text
                                                },
                                            );
                                            let response = response.on_hover_cursor(
                                                egui::CursorIcon::PointingHand,
                                            );
                                            if response.clicked() {
                                                state.selected_page = page.id;
                                            }
                                            index += 1;
                                        }
                                    }
                                }
                            });
                    });
            },
        );
        ui.add_space(10.0);
        ui.allocate_ui_with_layout(
            Vec2::new(panel_width, body_height),
            Layout::top_down(Align::LEFT),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("vcs_project_properties_page_scroll")
                    .auto_shrink([false, false])
                    .max_height(body_height)
                    .show(ui, |ui| {
                        let inner_width = panel_width - 12.0;
                        ui.set_width(inner_width);
                        if let Some(error) = state.props.error.clone() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new(error)
                                    .size(13.0)
                                    .color(palette.error),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "No se pueden editar las propiedades hasta que el archivo de proyecto sea válido.",
                                )
                                .size(11.5)
                                .color(palette.text_dim),
                            );
                            return;
                        }
                        if filtered.is_empty() {
                            ui.add_space(8.0);
                            ui.label(
                                RichText::new("Sin coincidencias")
                                    .size(13.0)
                                    .color(palette.text_dim),
                            );
                            return;
                        }
                        let page_index = filtered
                            .iter()
                            .position(|page| page.id == state.selected_page)
                            .unwrap_or(0);
                        let page = &filtered[page_index];
                        ui.label(
                            RichText::new(page.title)
                                .font(theme::semibold(18.0))
                                .color(palette.text_bright),
                        );
                        ui.add_space(4.0);
                        ui.separator();
                        ui.add_space(8.0);

                        let section_width = 154.0_f32.min(inner_width * 0.30);
                        let label_width =
                            270.0_f32.min((inner_width - section_width - 24.0).max(150.0) * 0.48);
                        let control_width = (inner_width
                            - section_width
                            - 18.0
                            - label_width
                            - 16.0)
                            .clamp(120.0, 280.0);
                        for (section_index, section) in page.sections.iter().enumerate() {
                            if section_index > 0 {
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(6.0);
                            }
                            ui.horizontal_top(|ui| {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(section_width, 0.0),
                                    Layout::top_down(Align::LEFT),
                                    |ui| {
                                        ui.label(
                                            RichText::new(section.title)
                                                .font(theme::semibold(12.5))
                                                .color(palette.text_bright),
                                        );
                                    },
                                );
                                ui.add_space(8.0);
                                ui.vertical(|ui| {
                                    for (field_index, &index) in section.fields.iter().enumerate() {
                                        if field_index > 0 {
                                            ui.add_space(4.0);
                                            ui.separator();
                                            ui.add_space(4.0);
                                        }
                                        draw_property_field(
                                            ui,
                                            state,
                                            index,
                                            label_width,
                                            control_width,
                                        );
                                    }
                                });
                            });
                        }
                    });
            },
        );
    });

    ui.add_space(6.0);
    if let Some(error) = &state.save_error {
        ui.label(RichText::new(error).size(11.5).color(palette.error));
        ui.add_space(2.0);
    }
    let can_save = state.props.is_dirty() && state.props.error.is_none();
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if primary_button_enabled(ui, "Aceptar", can_save).clicked() {
                *accept = true;
            }
            if secondary_button(ui, "Cancelar").clicked() {
                *cancel = true;
            }
            if secondary_button_enabled(ui, "Aplicar", can_save).clicked() {
                *apply = true;
            }
        });
    });
}

/// Fila de una propiedad: nombre en negrita, descripción gris y control.
fn draw_property_field(
    ui: &mut egui::Ui,
    state: &mut ProjectPropertiesState,
    index: usize,
    label_width: f32,
    control_width: f32,
) {
    let palette = theme::current();
    let has_error = state.props.error.is_some();
    let Some(field) = state.props.fields.get_mut(index) else {
        return;
    };
    let crate::properties::PropertyField {
        def,
        value,
        editable,
        note,
        ..
    } = field;
    let def: &'static crate::properties::FieldDef = *def;
    let editable = *editable && !has_error;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            Vec2::new(label_width, 0.0),
            Layout::top_down(Align::LEFT),
            |ui| {
                ui.label(
                    RichText::new(def.label)
                        .font(theme::semibold(12.0))
                        .color(palette.text_bright),
                );
                if let Some(note) = note.as_deref() {
                    ui.label(
                        RichText::new(note)
                            .size(10.5)
                            .color(palette.text_faint),
                    );
                }
                ui.add_space(2.0);
                ui.label(
                    RichText::new(def.description)
                        .size(11.0)
                        .color(palette.text_dim),
                );
            },
        );
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.set_min_width(control_width);
            match def.control {
                crate::properties::ControlKind::Text => {
                    ui.add_enabled(
                        editable,
                        egui::TextEdit::singleline(value)
                            .id(egui::Id::new(("vcs_project_property", def.id)))
                            .desired_width(control_width)
                            .text_color(if editable {
                                palette.text
                            } else {
                                palette.text_dim
                            })
                            .background_color(palette.ide_bg)
                            .margin(egui::Margin::symmetric(8, 4)),
                    );
                }
                crate::properties::ControlKind::Combo(options) => {
                    let selected = if value.is_empty() {
                        "(vacío)".to_string()
                    } else {
                        value.clone()
                    };
                    ui.add_enabled_ui(editable, |ui| {
                        egui::ComboBox::from_id_salt(("vcs_project_property_combo", def.id))
                            .selected_text(selected)
                            .width(control_width)
                            .show_ui(ui, |ui| {
                                for option in options {
                                    ui.selectable_value(
                                        value,
                                        (*option).to_string(),
                                        *option,
                                    );
                                }
                            });
                    });
                }
                crate::properties::ControlKind::Checkbox => {
                    let mut checked = crate::properties::as_bool(value);
                    ui.add_enabled_ui(editable, |ui| {
                        if ui.checkbox(&mut checked, "").changed() {
                            *value = if checked {
                                "true".to_string()
                            } else {
                                "false".to_string()
                            };
                        }
                    });
                }
            }
        });
    });
}

fn dialog_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(theme::current().chrome_bg)
        .corner_radius(8.0)
        .stroke(Stroke::new(1.0_f32, theme::current().border))
        .inner_margin(egui::Margin::same(18))
        .shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(170),
        })
}

fn about_heading(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(11.0))
            .color(theme::current().text_faint),
    );
}

fn link_button(ui: &mut egui::Ui, text: &str, url: &str) -> egui::Response {
    let response = ui
        .add(
            egui::Label::new(
                RichText::new(text)
                    .size(12.0)
                    .color(theme::current().info)
                    .underline(),
            )
            .sense(Sense::click()),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("Abrir {url}"));
    if response.clicked() {
        open_external_url(url);
    }
    response
}

fn dialog_header(ui: &mut egui::Ui, icon: Icon, title: &str, close: &mut bool) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        icons::paint(ui.painter(), rect, icon, icon.tint());
        ui.add_space(2.0);
        ui.label(
            RichText::new(title)
                .font(theme::semibold(17.0))
                .color(theme::current().text_bright),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icons::small_button(ui, Icon::Close, "Cerrar", true).clicked() {
                *close = true;
            }
        });
    });
    ui.add_space(2.0);
}

fn primary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    primary_button_enabled(ui, label, true)
}

fn primary_button_enabled(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let button = egui::Button::new(
        RichText::new(label)
            .font(theme::semibold(11.5))
            .color(if enabled {
                Color32::WHITE
            } else {
                theme::current().text_faint
            }),
    )
    .fill(if enabled {
        theme::current().accent
    } else {
        theme::current().chrome_bg
    })
    .stroke(if enabled {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, theme::current().border_soft)
    })
    .corner_radius(4.0)
    .min_size(Vec2::new(0.0, 26.0));
    ui.add_enabled(enabled, button)
}

fn secondary_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    secondary_button_enabled(ui, label, true)
}

fn secondary_button_enabled(ui: &mut egui::Ui, label: &str, enabled: bool) -> egui::Response {
    let button = egui::Button::new(
        RichText::new(label)
            .size(11.5)
            .color(if enabled { theme::current().text } else { theme::current().text_faint }),
    )
    .fill(theme::current().panel_bg)
    .stroke(Stroke::new(1.0_f32, theme::current().border))
    .corner_radius(4.0)
    .min_size(Vec2::new(0.0, 26.0));
    ui.add_enabled(enabled, button)
}

const TITLE_BAR_HEIGHT: f32 = 26.0;
const TITLE_BUTTON_WIDTH: f32 = 45.0;
/// Alto de la barra de menús del IDE: más espacio arriba y abajo del texto.
const MENU_BAR_HEIGHT: f32 = 34.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowControl {
    Minimize,
    ToggleMaximize,
    Close,
}

fn window_button(
    ui: &mut egui::Ui,
    icon: Icon,
    tooltip: &str,
    danger: bool,
    height: f32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(TITLE_BUTTON_WIDTH, height),
        Sense::click(),
    );
    if response.hovered() {
        let fill = if danger {
            theme::current().title_close_hover
        } else {
            theme::current().title_button_hover
        };
        ui.painter().rect_filled(rect, 0.0, fill);
    }
    let color = if danger && response.hovered() {
        theme::current().title_close_text
    } else {
        theme::current().text_bright
    };
    // Iconos de minimizar/maximizar/cerrar al doble de tamaño (7,2 → 14,4 px).
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(14.4));
    icons::paint(ui.painter(), icon_rect, icon, color);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

fn window_controls_ui(
    ui: &mut egui::Ui,
    rect: Rect,
    maximized: bool,
) -> Option<WindowControl> {
    let mut controls = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("vcs_window_controls")
            .max_rect(rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    controls.spacing_mut().item_spacing = Vec2::ZERO;
    controls.set_clip_rect(rect.intersect(ui.clip_rect()));

    let mut clicked = None;
    let height = rect.height().max(TITLE_BAR_HEIGHT);
    if window_button(&mut controls, Icon::WindowClose, "Cerrar", true, height).clicked() {
        clicked = Some(WindowControl::Close);
    }
    let (icon, tooltip) = if maximized {
        (Icon::Restore, "Restaurar")
    } else {
        (Icon::Maximize, "Maximizar")
    };
    if window_button(&mut controls, icon, tooltip, false, height).clicked() {
        clicked = Some(WindowControl::ToggleMaximize);
    }
    if window_button(&mut controls, Icon::Minimize, "Minimizar", false, height).clicked() {
        clicked = Some(WindowControl::Minimize);
    }
    clicked
}

fn is_maximized(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn toggle_maximize(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized(ctx)));
    ctx.request_repaint();
}

fn handle_title_drag(ctx: &egui::Context, response: &egui::Response) {
    if response.double_clicked() {
        toggle_maximize(ctx);
    } else if response.drag_started() {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

fn send_window_control(ctx: &egui::Context, control: WindowControl, actions: &mut Vec<UiAction>) {
    match control {
        WindowControl::Minimize => {
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        WindowControl::ToggleMaximize => toggle_maximize(ctx),
        WindowControl::Close => actions.push(UiAction::Exit),
    }
}

fn title_drag_zone(ui: &mut egui::Ui, rect: Rect, id: &str) -> egui::Response {
    ui.interact(rect, egui::Id::new(id), Sense::click_and_drag())
}

fn tracked_menu_button<R>(
    ui: &mut egui::Ui,
    title: impl Into<egui::WidgetText>,
    menus_right: &mut f32,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    // Separación horizontal entre opciones del menú (estilo VS Code).
    ui.add_space(4.0);
    let response = ui.menu_button(title, add_contents);
    *menus_right = menus_right.max(response.response.rect.right());
    response
}

const WINDOW_RESIZE_BORDER: f32 = 5.0;

fn show_resize_borders(ctx: &egui::Context) {
    let screen = ctx.screen_rect();
    let edge = WINDOW_RESIZE_BORDER
        .min(screen.width() * 0.5)
        .min(screen.height() * 0.5);
    if edge <= 0.0 {
        return;
    }
    let (left, right) = (screen.min.x, screen.max.x);
    let (top, bottom) = (screen.min.y, screen.max.y);
    let zones: [(Rect, egui::viewport::ResizeDirection, egui::CursorIcon, &str); 8] = [
        (
            Rect::from_min_max(Pos2::new(left, top), Pos2::new(left + edge, top + edge)),
            egui::viewport::ResizeDirection::NorthWest,
            egui::CursorIcon::ResizeNwSe,
            "vcs_resize_nw",
        ),
        (
            Rect::from_min_max(Pos2::new(right - edge, top), Pos2::new(right, top + edge)),
            egui::viewport::ResizeDirection::NorthEast,
            egui::CursorIcon::ResizeNeSw,
            "vcs_resize_ne",
        ),
        (
            Rect::from_min_max(
                Pos2::new(right - edge, bottom - edge),
                Pos2::new(right, bottom),
            ),
            egui::viewport::ResizeDirection::SouthEast,
            egui::CursorIcon::ResizeNwSe,
            "vcs_resize_se",
        ),
        (
            Rect::from_min_max(
                Pos2::new(left, bottom - edge),
                Pos2::new(left + edge, bottom),
            ),
            egui::viewport::ResizeDirection::SouthWest,
            egui::CursorIcon::ResizeNeSw,
            "vcs_resize_sw",
        ),
        (
            Rect::from_min_max(
                Pos2::new(left + edge, top),
                Pos2::new(right - edge, top + edge),
            ),
            egui::viewport::ResizeDirection::North,
            egui::CursorIcon::ResizeVertical,
            "vcs_resize_n",
        ),
        (
            Rect::from_min_max(
                Pos2::new(left + edge, bottom - edge),
                Pos2::new(right - edge, bottom),
            ),
            egui::viewport::ResizeDirection::South,
            egui::CursorIcon::ResizeVertical,
            "vcs_resize_s",
        ),
        (
            Rect::from_min_max(
                Pos2::new(left, top + edge),
                Pos2::new(left + edge, bottom - edge),
            ),
            egui::viewport::ResizeDirection::West,
            egui::CursorIcon::ResizeHorizontal,
            "vcs_resize_w",
        ),
        (
            Rect::from_min_max(
                Pos2::new(right - edge, top + edge),
                Pos2::new(right, bottom - edge),
            ),
            egui::viewport::ResizeDirection::East,
            egui::CursorIcon::ResizeHorizontal,
            "vcs_resize_e",
        ),
    ];
    for (zone, direction, cursor, id) in zones {
        let response = egui::Area::new(egui::Id::new(id))
            .order(egui::Order::Foreground)
            .fixed_pos(zone.min)
            .constrain(false)
            .interactable(true)
            .sense(Sense::click_and_drag())
            .show(ctx, |ui| {
                ui.set_min_size(zone.size());
            })
            .response
            .on_hover_cursor(cursor);
        if response.is_pointer_button_down_on()
            && ctx.input(|i| i.pointer.primary_pressed())
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
        }
    }
}

fn show_launch_title_bar(ctx: &egui::Context) {
    let maximized = is_maximized(ctx);
    egui::TopBottomPanel::top("vcs_launch_titlebar")
        .exact_height(TITLE_BAR_HEIGHT)
        // Sin borde ni línea separadora: la barra de título se funde con el
        // fondo #222222 de la ventana de inicio.
        .frame(egui::Frame::NONE.fill(theme::current().launch_bg))
        .show_separator_line(false)
        .show(ctx, |ui| {
            let row_rect = ui.max_rect();
            let controls_left =
                (row_rect.right() - TITLE_BUTTON_WIDTH * 3.0).max(row_rect.left());
            let controls_rect = Rect::from_min_max(
                Pos2::new(controls_left, row_rect.min.y),
                row_rect.max,
            );
            let drag_rect = Rect::from_min_max(
                row_rect.min,
                Pos2::new(controls_left, row_rect.max.y),
            );
            let drag = title_drag_zone(ui, drag_rect, "vcs_launch_title_drag");
            handle_title_drag(ctx, &drag);
            if let Some(control) = window_controls_ui(ui, controls_rect, maximized) {
                match control {
                    WindowControl::Minimize => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    WindowControl::ToggleMaximize => toggle_maximize(ctx),
                    WindowControl::Close => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            }
        });
}

fn menu_action(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    action: UiAction,
    actions: &mut Vec<UiAction>,
) {
    let button = egui::Button::new(RichText::new(label).size(12.5).color(theme::current().text))
        .shortcut_text(
            RichText::new(shortcut)
                .size(11.0)
                .color(theme::current().text_faint),
        )
        .frame(false)
        .min_size(Vec2::new(ui.available_width(), 22.0));
    if ui.add(button).clicked() {
        actions.push(action);
        ui.close_menu();
    }
}

fn toolbar_sep(ui: &mut egui::Ui) {
    ui.add_space(4.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, 18.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::current().border);
    ui.add_space(4.0);
}

/// Pestaña del panel inferior (subrayado en la activa).
fn bottom_tab_label(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
    let color = if selected {
        theme::current().text_bright
    } else {
        theme::current().text_dim
    };
    let resp = ui
        .add(
            egui::Button::new(RichText::new(label).size(12.0).color(color)).frame(false),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if selected {
        let rect = resp.rect;
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.min.x, rect.max.y - 1.0),
                Pos2::new(rect.max.x, rect.max.y),
            ),
            0.0,
            theme::current().accent,
        );
    }
    resp
}

/// Botón de icono de la barra de estado con color explícito para el modo
/// naranja de ejecución y depuración (spec 080, FR-002).
fn status_icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    tooltip: &str,
    color: Color32,
    hover_bg: Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 3.0, hover_bg);
    }
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(12.0)),
        icon,
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
}

/// Marco naranja de 2 px alrededor del contenedor del editor mientras el
/// proyecto se ejecuta o se depura (spec 080, FR-001).
fn paint_run_frame(ui: &egui::Ui, active: bool) {
    if !active {
        return;
    }
    ui.painter().rect_stroke(
        ui.max_rect().shrink(1.0),
        egui::CornerRadius::ZERO,
        Stroke::new(2.0_f32, theme::current().run_frame),
        egui::StrokeKind::Inside,
    );
}

/// Enlace de la barra de estado con icono a la izquierda y flecha a la derecha.
fn status_link(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    trailing: Icon,
    tooltip: &str,
    color: Color32,
    hover_color: Color32,
) -> bool {
    let font = FontId::proportional(11.0);
    let text_w = ui.fonts(|f| {
        f.layout_no_wrap(label.to_string(), font.clone(), theme::current().text)
            .size()
            .x
    });
    let icon_w = 13.0;
    let gap = 4.0;
    let trailing_w = 10.0;
    let height = 18.0;
    let width = icon_w + gap + text_w + gap + trailing_w;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let color = if response.hovered() {
        hover_color
    } else {
        color
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.min.x + icon_w / 2.0, rect.center().y),
            Vec2::splat(icon_w),
        ),
        icon,
        color,
    );
    ui.painter().text(
        Pos2::new(rect.min.x + icon_w + gap, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        color,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.max.x - trailing_w / 2.0, rect.center().y),
            Vec2::splat(trailing_w),
        ),
        trailing,
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip)
        .clicked()
}

fn fit_text(ui: &egui::Ui, text: &str, font: &FontId, max_width: f32) -> String {
    let measure = |candidate: &str| -> f32 {
        ui.fonts(|fonts| {
            fonts
                .layout_no_wrap(candidate.to_owned(), font.clone(), theme::current().text)
                .size()
                .x
        })
    };
    if max_width <= 0.0 {
        return String::new();
    }
    if measure(text) <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let mut candidate: String = chars[..mid].iter().collect();
        candidate.push('…');
        if measure(&candidate) <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let mut result: String = chars[..lo].iter().collect();
    result.push('…');
    result
}

#[allow(dead_code)]
fn language_label(name: &str) -> &'static str {
    let ext = Path::new(name)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "cs" => "C#",
        "razor" | "cshtml" => "Razor",
        "xaml" => "XAML",
        "json" => "JSON",
        "xml" | "csproj" | "props" | "targets" | "config" | "slnx" => "XML",
        "sln" => "Solución",
        "md" => "Markdown",
        "css" => "CSS",
        "js" => "JavaScript",
        "ts" => "TypeScript",
        "html" | "htm" => "HTML",
        _ => "Texto",
    }
}

fn empty_action_card(
    ui: &mut egui::Ui,
    icon: Icon,
    title: &str,
    subtitle: &str,
    width: f32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 68.0), Sense::click());
    let hovered = response.hovered();
    ui.painter().rect_filled(
        rect,
        6.0,
        if hovered { theme::current().hover } else { theme::current().panel_bg },
    );
    ui.painter().rect_stroke(
        rect,
        6.0,
        Stroke::new(
            1.0_f32,
            if hovered {
                theme::current().accent.gamma_multiply(0.75)
            } else {
                theme::current().border_soft
            },
        ),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 30.0, rect.center().y),
        Vec2::splat(24.0),
    );
    icons::paint(ui.painter(), icon_rect, icon, icon.tint());
    ui.painter().text(
        Pos2::new(rect.min.x + 54.0, rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        theme::semibold(12.5),
        theme::current().text_bright,
    );
    ui.painter().text(
        Pos2::new(rect.min.x + 54.0, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::proportional(10.2),
        theme::current().text_dim,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn quick_action_button(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    shortcut: &str,
) -> bool {
    let font = FontId::proportional(11.5);
    let label_w = ui.fonts(|fonts| {
        fonts
            .layout_no_wrap(label.to_owned(), font.clone(), theme::current().text)
            .size()
            .x
    });
    let sc_w = if shortcut.is_empty() {
        0.0
    } else {
        ui.fonts(|fonts| {
            fonts
                .layout_no_wrap(
                    shortcut.to_owned(),
                    FontId::proportional(10.0),
                    theme::current().text_faint,
                )
                .size()
                .x
        }) + 8.0
    };
    let width = 10.0 + 15.0 + 6.0 + label_w + sc_w + 10.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::click());
    let hovered = response.hovered();
    ui.painter().rect_filled(
        rect,
        4.0,
        if hovered { theme::current().hover } else { theme::current().panel_bg },
    );
    ui.painter().rect_stroke(
        rect,
        4.0,
        Stroke::new(
            1.0_f32,
            if hovered {
                theme::current().border
            } else {
                theme::current().border_soft
            },
        ),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 10.0 + 7.5, rect.center().y),
        Vec2::splat(15.0),
    );
    icons::paint(ui.painter(), icon_rect, icon, icon.tint());
    ui.painter().text(
        Pos2::new(rect.min.x + 10.0 + 15.0 + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        theme::current().text,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            Pos2::new(rect.max.x - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            FontId::proportional(10.0),
            theme::current().text_faint,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn draw_completion_popup(
    ctx: &egui::Context,
    items: &[&CompletionItem],
    selected: usize,
    anchor: Pos2,
    row_height: f32,
) -> Option<usize> {
    if items.is_empty() {
        return None;
    }
    let screen = ctx.screen_rect();
    let width = 440.0f32;
    let item_h = 22.0f32;
    let max_list_height = 242.0f32;
    let footer_height = 22.0f32;
    let height = (items.len() as f32 * item_h).min(max_list_height) + footer_height + 10.0;
    let mut pos = Pos2::new(anchor.x + 6.0, anchor.y + row_height + 2.0);
    if pos.y + height > screen.max.y - 30.0 {
        pos.y = (anchor.y - height - 2.0).max(screen.min.y + 8.0);
    }
    if pos.x + width > screen.max.x - 8.0 {
        pos.x = (screen.max.x - width - 8.0).max(screen.min.x + 8.0);
    }
    let keyboard_nav = ctx.input(|input| {
        input.key_pressed(egui::Key::ArrowUp) || input.key_pressed(egui::Key::ArrowDown)
    });
    let mut clicked: Option<usize> = None;
    egui::Area::new(egui::Id::new("vcs_completion_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(theme::current().toolbar_bg)
                .stroke(Stroke::new(1.0_f32, theme::current().border))
                .corner_radius(6.0)
                .inner_margin(egui::Margin::same(4))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_black_alpha(130),
                })
                .show(ui, |ui| {
                    ui.set_width(width);
                    egui::ScrollArea::vertical()
                        .id_salt("vcs_completion_scroll")
                        .max_height(max_list_height)
                        .auto_shrink([false, true])
                        .show_rows(ui, item_h, items.len(), |ui, row_range| {
                            for row in row_range {
                                let item = items[row];
                                let (rect, response) = ui.allocate_exact_size(
                                    Vec2::new(width, item_h),
                                    Sense::click(),
                                );
                                let is_selected = row == selected;
                                let hovered = response.hovered();
                                if is_selected {
                                    ui.painter().rect_filled(rect, 3.0, theme::current().selected_strong);
                                } else if hovered {
                                    ui.painter().rect_filled(rect, 3.0, theme::current().hover);
                                }
                                let kind = item.kind.as_deref().unwrap_or("");
                                let (letter, kind_color) = kind_glyph(kind);
                                let badge = Rect::from_center_size(
                                    Pos2::new(rect.min.x + 14.0, rect.center().y),
                                    Vec2::splat(15.0),
                                );
                                ui.painter().rect_filled(
                                    badge,
                                    3.0,
                                    kind_color.gamma_multiply(0.22),
                                );
                                ui.painter().text(
                                    badge.center(),
                                    Align2::CENTER_CENTER,
                                    letter,
                                    FontId::monospace(10.5),
                                    kind_color,
                                );
                                let label_font = FontId::monospace(12.5);
                                let label_max = if hovered { width - 190.0 } else { width - 36.0 };
                                let label = fit_text(ui, &item.label, &label_font, label_max);
                                ui.painter().text(
                                    Pos2::new(rect.min.x + 27.0, rect.center().y),
                                    Align2::LEFT_CENTER,
                                    label,
                                    label_font,
                                    if is_selected {
                                        Color32::WHITE
                                    } else {
                                        COL_TEXT
                                    },
                                );
                                if hovered || is_selected {
                                    if let Some(detail) = &item.detail {
                                        if !detail.is_empty() {
                                            let detail_text = fit_text(
                                                ui,
                                                detail,
                                                &FontId::proportional(10.5),
                                                145.0,
                                            );
                                            ui.painter().text(
                                                Pos2::new(rect.max.x - 6.0, rect.center().y),
                                                Align2::RIGHT_CENTER,
                                                detail_text,
                                                FontId::proportional(10.5),
                                                theme::current().text_dim,
                                            );
                                        }
                                    }
                                }
                                if response.clicked() {
                                    clicked = Some(row);
                                }
                                if is_selected && keyboard_nav {
                                    response.scroll_to_me(Some(Align::Center));
                                }
                            }
                        });
                    ui.add_space(2.0);
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("↑↓ Navegar")
                                .size(10.0)
                                .color(theme::current().text_faint),
                        );
                        ui.label(
                            RichText::new("Entrar/Tab Aceptar")
                                .size(10.0)
                                .color(theme::current().text_faint),
                        );
                        ui.label(
                            RichText::new("Esc Cerrar")
                                .size(10.0)
                                .color(theme::current().text_faint),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{} sugerencia(s)", items.len()))
                                    .size(10.0)
                                    .color(theme::current().text_faint),
                            );
                        });
                    });
                });
        });
    clicked
}

fn kind_glyph(kind: &str) -> (&'static str, Color32) {
    match kind {
        "Method" | "ExtensionMethod" | "Constructor" => ("M", Color32::from_rgb(0xA7, 0x8B, 0xFA)),
        "Property" => ("P", Color32::from_rgb(0xDC, 0xDC, 0xAA)),
        "Field" => ("F", Color32::from_rgb(0x61, 0xA4, 0xFF)),
        "Event" => ("E", theme::current().warning),
        "Class" | "Record" => ("C", Color32::from_rgb(0xE8, 0xA5, 0x4A)),
        "Struct" | "Interface" | "Enum" => ("S", Color32::from_rgb(0x4E, 0xC9, 0xB0)),
        "Namespace" | "Module" => ("N", Color32::from_rgb(0xB8, 0xD7, 0xE8)),
        "Keyword" => ("K", Color32::from_rgb(0x8B, 0x5C, 0xE8)),
        "Constant" => ("C", Color32::from_rgb(0x7F, 0xB8, 0xFF)),
        "Local" | "Parameter" | "Variable" => ("V", Color32::from_rgb(0x61, 0xA4, 0xFF)),
        _ => ("·", theme::current().text_dim),
    }
}

// ---------------------------------------------------------------------- filtering, search, paths & process helpers

fn filtered_completion_indices(doc: &Document, comp: &CompletionState) -> Vec<usize> {
    let prefix = doc.word_before(doc.cursor).1.to_lowercase();
    if prefix.is_empty() {
        return (0..comp.items.len()).take(200).collect();
    }
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for (i, item) in comp.items.iter().enumerate() {
        let filter = item
            .filter_text
            .as_deref()
            .unwrap_or(&item.label)
            .to_lowercase();
        let label = item.label.to_lowercase();
        if filter.starts_with(&prefix) || label.starts_with(&prefix) {
            starts.push(i);
            if starts.len() >= 200 {
                break;
            }
        } else if (filter.contains(&prefix) || label.contains(&prefix)) && contains.len() < 80 {
            contains.push(i);
        }
    }
    if starts.is_empty() {
        contains
    } else {
        starts.extend(contains);
        starts
    }
}

/// True when `git status` failed only because the folder is not a Git
/// repository. The caller keeps `git_is_repo = false` and hides the red error.
fn is_git_not_repo_failure(code: Option<i32>, output: &str) -> bool {
    if code != Some(128) {
        return false;
    }
    let trimmed = output.trim();
    trimmed.is_empty() || trimmed.to_ascii_lowercase().contains("not a git repository")
}

fn find_android_sdk() -> Option<PathBuf> {
    for var in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(value) = std::env::var(var) {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                let path = PathBuf::from(trimmed);
                if path.is_dir() {
                    return Some(solution::normalize(&path));
                }
            }
        }
    }
    let local = std::env::var("LOCALAPPDATA")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var("USERPROFILE")
                .ok()
                .map(|profile| PathBuf::from(profile).join("AppData").join("Local"))
        });
    if let Some(local) = local {
        let path = local.join("Android").join("Sdk");
        if path.is_dir() {
            return Some(solution::normalize(&path));
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let path = PathBuf::from(home).join("Android").join("Sdk");
        if path.is_dir() {
            return Some(solution::normalize(&path));
        }
    }
    None
}

fn emulator_exe(sdk: &Path) -> Option<PathBuf> {
    let dir = sdk.join("emulator");
    let candidates: [&str; 2] = if cfg!(windows) {
        ["emulator.exe", "emulator"]
    } else {
        ["emulator", "emulator.exe"]
    };
    for name in candidates {
        let path = dir.join(name);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn sdk_tool(sdk: &Path, name: &str) -> Option<PathBuf> {
    let exts: &[&str] = if cfg!(windows) {
        &[".bat", ".cmd", ".exe", ""]
    } else {
        &["", ".sh"]
    };
    let mut dirs: Vec<PathBuf> = Vec::new();
    let cmdline = sdk.join("cmdline-tools");
    if let Ok(entries) = std::fs::read_dir(&cmdline) {
        let mut versions: Vec<PathBuf> = entries
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        versions.sort_by(|a, b| {
            let a_latest = a
                .file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case("latest"))
                .unwrap_or(false);
            let b_latest = b
                .file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case("latest"))
                .unwrap_or(false);
            b_latest.cmp(&a_latest)
        });
        for version in versions {
            dirs.push(version.join("bin"));
        }
    }
    dirs.push(cmdline.join("latest").join("bin"));
    dirs.push(cmdline.join("bin"));
    dirs.push(sdk.join("tools").join("bin"));
    for dir in dirs {
        for ext in exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn batch_invocation(bat: &Path, args: &[String]) -> (PathBuf, Vec<String>) {
    #[cfg(windows)]
    {
        let ext = solution::extension(bat);
        if ext == "bat" || ext == "cmd" {
            let mut full = vec![
                "/C".to_string(),
                "call".to_string(),
                bat.to_string_lossy().to_string(),
            ];
            full.extend(args.iter().cloned());
            return (PathBuf::from("cmd.exe"), full);
        }
    }
    #[cfg(not(windows))]
    {
        // En Linux los scripts .sh pueden no tener el bit de ejecución.
        if solution::extension(bat) == "sh" {
            let mut full = vec![bat.to_string_lossy().to_string()];
            full.extend(args.iter().cloned());
            return (PathBuf::from("sh"), full);
        }
    }
    (bat.to_path_buf(), args.to_vec())
}

fn first_file_with_ext(dir: &Path, ext: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
                && path
                    .extension()
                    .and_then(|value| value.to_str())
                    .map(|value| value.eq_ignore_ascii_case(ext))
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files.into_iter().next()
}

/// Extrae la carpeta de salida de la salida de MSBuild (`... -> ruta/publish`).
fn extract_publish_dir(output: &str) -> Option<PathBuf> {
    let mut found = None;
    for line in output.lines() {
        let line = line.trim();
        let Some(index) = line.find("-> ") else {
            continue;
        };
        let path = line[index + 3..].trim();
        let trimmed = path.trim_end_matches(['/', '\\']);
        if trimmed.is_empty() {
            continue;
        }
        let is_publish = trimmed
            .rsplit(['/', '\\'])
            .next()
            .map(|name| name.eq_ignore_ascii_case("publish"))
            .unwrap_or(false);
        if is_publish {
            found = Some(PathBuf::from(trimmed));
        }
    }
    found
}

/// Respaldo cuando MSBuild no imprime la ruta: `bin/Release/<TFM>/publish`.
fn fallback_publish_dir(project_dir: Option<&Path>) -> Option<PathBuf> {
    let release = project_dir?.join("bin").join("Release");
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(&release)
        .ok()?
        .flatten()
        .map(|entry| entry.path().join("publish"))
        .filter(|candidate| candidate.is_dir())
        .collect();
    candidates.sort();
    candidates.pop()
}

fn process_line_color(kind: JobKind, line: &str, stderr: bool) -> Color32 {
    let lower = line.to_lowercase();
    let trimmed = lower.trim_start();
    let is_error = trimmed.starts_with("error")
        || lower.contains(": error")
        || lower.contains("error cs")
        || lower.contains("error msb")
        || lower.contains("error nu")
        || lower.contains("error fatal")
        || lower.contains("excepción no controlada")
        || lower.contains("unhandled exception")
        || lower.contains("error: ")
        || lower.contains("compilación incorrecta")
        || lower.contains("build failed");
    if is_error {
        return theme::current().error;
    }
    let is_warning = trimmed.starts_with("warning")
        || trimmed.starts_with("warn")
        || lower.contains(": warning")
        || lower.contains("warning cs")
        || lower.contains("warning msb")
        || lower.contains("advertencia cs")
        || lower.contains("advertencia msb");
    if is_warning {
        return theme::current().warning;
    }
    if trimmed.starts_with("> ") {
        return theme::current().accent_blue;
    }
    if lower.contains("compilación correcta")
        || lower.contains("build succeeded")
        || lower.contains("pruebas correctas")
        || lower.contains("passed!")
        || lower.contains("completado correctamente")
    {
        return theme::current().success;
    }
    match kind {
        JobKind::Run => {
            if stderr {
                if lower.contains("error") {
                    theme::current().error
                } else {
                    theme::current().warning
                }
            } else {
                theme::current().text
            }
        }
        JobKind::Audit | JobKind::Outdated => theme::current().text_dim,
        JobKind::GitStatus | JobKind::AvdList => theme::current().text_dim,
        _ => {
            if stderr {
                theme::current().warning
            } else {
                theme::current().text
            }
        }
    }
}

fn reveal_in_file_explorer(path: &Path) {
    let path = solution::normalize(path);
    let is_file = path.is_file();
    let (program, args) = crate::platform::reveal_command(&path, is_file);
    let _ = std::process::Command::new(program).args(args).spawn();
}

fn open_external_url(url: &str) {
    let (program, args) = crate::platform::open_url_command(url);
    let _ = std::process::Command::new(program)
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
}

fn severity_label(severity: &str) -> &'static str {
    match severity.to_ascii_lowercase().as_str() {
        "critical" => "Crítica",
        "high" => "Alta",
        "moderate" | "medium" => "Media",
        "low" => "Baja",
        _ => "Desconocida",
    }
}

const ANDROID_IMAGES: [&str; 5] = [
    "system-images;android-35;google_apis;x86_64",
    "system-images;android-35;google_apis_playstore;x86_64",
    "system-images;android-34;google_apis;x86_64",
    "system-images;android-33;google_apis;x86_64",
    "system-images;android-31;google_apis;x86_64",
];

fn android_image_label(image: &str) -> String {
    let api = image
        .split(';')
        .nth(1)
        .and_then(|part| part.strip_prefix("android-"))
        .unwrap_or("?");
    let version = match api {
        "35" => "Android 15",
        "34" => "Android 14",
        "33" => "Android 13",
        "32" => "Android 12L",
        "31" => "Android 12",
        "30" => "Android 11",
        _ => "Android",
    };
    let variant = if image.contains("google_apis_playstore") {
        "Google Play"
    } else if image.contains("google_apis") {
        "Google APIs"
    } else if image.contains("default") {
        "AOSP"
    } else {
        ""
    };
    let abi = if image.contains("x86_64") {
        "x86_64"
    } else if image.contains("arm64-v8a") {
        "arm64-v8a"
    } else if image.contains("x86") {
        "x86"
    } else {
        ""
    };
    let mut label = format!("{version} (API {api}) · {variant}");
    if !abi.is_empty() {
        label.push_str(&format!(" · {abi}"));
    }
    label
}

// ------------------------------------------- depuración DAP (spec 077)

impl App {
    fn start_debug(&mut self) {
        if self.debugger.is_some() {
            if let Some(session) = self.debugger.as_mut() {
                if session.is_stopped() {
                    session.send_continue();
                }
            }
            return;
        }
        let Some(cmd) = crate::debugger::netcoredbg_command() else {
            self.log(
                LogSource::Run,
                theme::current().info,
                format!(
                    "netcoredbg no está instalado (se buscó en PATH y VCS_NETCOREDBG). Ejecutando sin depurar. Descargas: {}",
                    crate::debugger::NETCOREDBG_DOWNLOAD_URL
                ),
            );
            self.run_project();
            return;
        };
        let _ = cmd;
        let Some(project) = self.startup_project_info() else {
            self.log(
                LogSource::Run,
                theme::current().warning,
                "No hay ningún proyecto de inicio ejecutable para depurar",
            );
            self.set_status("No hay proyecto de inicio");
            return;
        };
        self.save_all();
        self.debug_build_pending = Some(project.clone());
        self.start_build(JobKind::Build, Some(project.path), false);
    }

    fn launch_debug_session(&mut self, project: ProjectInfo, ctx: &egui::Context) {
        let Some(cmd) = crate::debugger::netcoredbg_command() else {
            self.log(
                LogSource::Run,
                theme::current().info,
                format!(
                    "netcoredbg no está disponible. Descargas: {}",
                    crate::debugger::NETCOREDBG_DOWNLOAD_URL
                ),
            );
            return;
        };
        let program = self.find_debug_program(&project);
        let Some(program) = program else {
            self.log(
                LogSource::Run,
                theme::current().warning,
                format!(
                    "No se encontró el ensamblado compilado para depurar «{}»",
                    project.name
                ),
            );
            self.set_status("No se encontró el ensamblado para depurar");
            return;
        };
        match crate::debugger::DebuggerSession::start(
            &cmd,
            project.name.clone(),
            program.clone(),
            project.directory.clone(),
            &self.debug_watches,
            ctx.clone(),
        ) {
            Ok(session) => {
                self.debugger = Some(session);
                self.bottom_tab = BottomTab::Variables;
                self.bottom_visible = true;
                self.log(
                    LogSource::Run,
                    theme::current().info,
                    format!("Depuración iniciada: {} ({})", project.name, program.display()),
                );
                self.set_status(format!("Depurando: {}", project.name));
            }
            Err(err) => {
                self.log(
                    LogSource::Run,
                    theme::current().error,
                    format!("No se pudo lanzar netcoredbg: {err}"),
                );
                self.set_status("Error al iniciar depuración");
            }
        }
    }

    fn find_debug_program(&self, project: &ProjectInfo) -> Option<PathBuf> {
        let dll_name = format!("{}.dll", project.name);
        for tfm in &project.target_frameworks {
            let candidate = project
                .directory
                .join("bin")
                .join(&self.config)
                .join(tfm)
                .join(&dll_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        run::relative_executable(project, &self.config).map(|rel| project.directory.join(rel))
    }

    fn poll_debugger(&mut self, _ctx: &egui::Context) {
        let Some(notices) = self.debugger.as_mut().map(|s| s.poll()) else {
            return;
        };
        let mut terminated = false;
        let mut send_bps = false;
        for notice in notices {
            match notice {
                crate::debugger::SessionNotice::Log { category, text } => {
                    let color = if category == "stderr" {
                        theme::current().error
                    } else {
                        theme::current().text_dim
                    };
                    self.log(LogSource::Run, color, text);
                }
                crate::debugger::SessionNotice::OpenFrame { path, line } => {
                    self.debug_open_frame = Some((path, line));
                }
                crate::debugger::SessionNotice::SendBreakpointsAndDone => {
                    send_bps = true;
                }
                crate::debugger::SessionNotice::Stopped => {
                    self.bottom_tab = BottomTab::Variables;
                    self.bottom_visible = true;
                }
                crate::debugger::SessionNotice::Continued => {
                    self.debug_hover_expr = None;
                }
                crate::debugger::SessionNotice::Terminated { message } => {
                    terminated = true;
                    if let Some(msg) = message {
                        self.log(LogSource::Run, theme::current().warning, msg);
                    }
                    self.log(LogSource::Run, theme::current().info, "Sesión de depuración finalizada");
                }
                crate::debugger::SessionNotice::HoverResolved => {}
                crate::debugger::SessionNotice::HotReloadResult { ok, message } => {
                    let color = if ok { theme::current().info } else { theme::current().warning };
                    self.log(LogSource::Run, color, message.clone());
                    self.notify_status(message);
                }
            }
        }
        if send_bps {
            self.send_all_breakpoints();
            if let Some(session) = self.debugger.as_mut() {
                session.send_configuration_done();
            }
        }
        if terminated {
            self.debugger = None;
            self.debug_hover_expr = None;
            self.set_status("Listo");
        }
    }

    fn stop_debug_or_run(&mut self) {
        if self.debugger.is_some() {
            self.stop_debug();
        } else {
            self.stop_run();
        }
    }

    fn stop_debug(&mut self) {
        if let Some(mut session) = self.debugger.take() {
            session.disconnect();
            self.log(LogSource::Run, theme::current().info, "Depuración detenida");
            self.set_status("Listo");
        }
        self.debug_build_pending = None;
        self.debug_hover_expr = None;
    }

    fn toggle_breakpoint_at(&mut self, path: &Path, line: usize) {
        let key = PathBuf::from(solution::path_key(path));
        let set = self.breakpoints.entry(key).or_default();
        if !set.remove(&line) {
            set.insert(line);
        }
        let lines: Vec<usize> = set.iter().copied().collect();
        if let Some(session) = self.debugger.as_mut() {
            session.send_breakpoints(path, &lines);
        }
    }

    fn toggle_breakpoint_current_line(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        let path = self.docs[idx].path.clone();
        let (line, _) = self.docs[idx].char_to_line_col(self.docs[idx].cursor);
        self.toggle_breakpoint_at(&path, line);
    }

    fn clear_all_breakpoints(&mut self) {
        let paths: Vec<PathBuf> = self.breakpoints.keys().cloned().collect();
        self.breakpoints.clear();
        if let Some(session) = self.debugger.as_mut() {
            for path in paths {
                session.send_breakpoints(&path, &[]);
            }
        }
        self.notify_status("Puntos de interrupción eliminados");
    }

    fn send_all_breakpoints(&mut self) {
        let entries: Vec<(PathBuf, Vec<usize>)> = self
            .breakpoints
            .iter()
            .filter(|(_, lines)| !lines.is_empty())
            .map(|(path, lines)| (path.clone(), lines.iter().copied().collect()))
            .collect();
        if let Some(session) = self.debugger.as_mut() {
            for (path, lines) in entries {
                session.send_breakpoints(&path, &lines);
            }
        }
    }


    fn hot_reload(&mut self) {
        let Some(session) = self.debugger.as_mut() else {
            return;
        };
        if !session.request_hot_reload() {
            let msg = "Hot Reload no está soportado por el adaptador netcoredbg actual. Reinicia la sesión para aplicar los cambios.";
            self.log(LogSource::Run, theme::current().warning, msg);
            self.notify_status("Hot Reload no disponible");
        } else {
            self.save_all();
        }
    }

    fn add_watch_expression(&mut self, expr: String) {
        let trimmed = expr.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        if !self.debug_watches.iter().any(|w| w == &trimmed) {
            self.debug_watches.push(trimmed);
        }
        if let Some(session) = self.debugger.as_mut() {
            session.sync_watches(&self.debug_watches);
        }
        self.bottom_tab = BottomTab::Variables;
        self.bottom_visible = true;
    }

    fn jump_to_debug_frame(&mut self, path: PathBuf, line: usize, ctx: &egui::Context) {
        if !path.is_file() {
            return;
        }
        self.open_file(path, ctx);
        if let Some(idx) = self.active.filter(|&i| i < self.docs.len()) {
            let doc = &mut self.docs[idx];
            let max_line = doc.line_count().saturating_sub(1);
            let target_line = line.min(max_line);
            let offset = doc.line_col_to_char(target_line, 0);
            doc.set_cursor(offset, false);
            self.scroll_to_cursor = true;
        }
    }

    fn show_variables_panel(&mut self, ui: &mut egui::Ui) {
        let mut expand_ref: Option<i64> = None;
        let mut add_expr: Option<String> = None;
        let mut remove_idx: Option<usize> = None;

        ui.add_space(2.0);
        egui::ScrollArea::vertical()
            .id_salt("vcs_vars_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(
                    RichText::new("Locales")
                        .size(11.5)
                        .strong()
                        .color(theme::current().text_dim),
                );
                if let Some(session) = self.debugger.as_ref() {
                    if session.locals.is_empty() {
                        ui.label(
                            RichText::new(if session.is_stopped() {
                                "Sin variables locales en este marco."
                            } else {
                                "Ejecución en curso…"
                            })
                            .size(11.5)
                            .color(theme::current().text_faint),
                        );
                    } else {
                        for var in &session.locals {
                            let label = if var.type_name.is_empty() {
                                format!("{} = {}", var.name, var.value)
                            } else {
                                format!("{} ({}) = {}", var.name, var.type_name, var.value)
                            };
                            if var.variables_reference > 0 {
                                let header = egui::CollapsingHeader::new(
                                    RichText::new(label)
                                        .font(FontId::monospace(11.5))
                                        .color(theme::current().text),
                                )
                                .id_salt(format!("var_{}_{}", var.name, var.variables_reference))
                                .show(ui, |ui| {
                                    if let Some(children) =
                                        session.expanded_vars.get(&var.variables_reference)
                                    {
                                        for child in children {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{} = {}",
                                                    child.name, child.value
                                                ))
                                                .font(FontId::monospace(11.0))
                                                .color(theme::current().text_dim),
                                            );
                                        }
                                    } else {
                                        expand_ref = Some(var.variables_reference);
                                        ui.label(
                                            RichText::new("Cargando…")
                                                .size(11.0)
                                                .color(theme::current().text_faint),
                                        );
                                    }
                                });
                                let _ = header;
                            } else {
                                ui.label(
                                    RichText::new(label)
                                        .font(FontId::monospace(11.5))
                                        .color(theme::current().text),
                                );
                            }
                        }
                    }
                } else {
                    ui.label(
                        RichText::new("Inicia una depuración (F5) para inspeccionar variables.")
                            .size(11.5)
                            .color(theme::current().text_faint),
                    );
                }

                ui.add_space(8.0);
                ui.label(
                    RichText::new("Inspecciones")
                        .size(11.5)
                        .strong()
                        .color(theme::current().text_dim),
                );
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut self.debug_watch_input)
                            .desired_width(240.0)
                            .hint_text("Agregar expresión…"),
                    );
                    if (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        || ui.button("Agregar").clicked()
                    {
                        add_expr = Some(self.debug_watch_input.clone());
                        self.debug_watch_input.clear();
                    }
                });
                if let Some(session) = self.debugger.as_ref() {
                    for (idx, watch) in session.watches.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let color = if watch.error {
                                theme::current().warning
                            } else {
                                theme::current().text
                            };
                            ui.label(
                                RichText::new(format!("{} = {}", watch.expression, watch.value))
                                    .font(FontId::monospace(11.5))
                                    .color(color),
                            );
                            if ui.small_button("✕").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    }
                } else {
                    for (idx, expr) in self.debug_watches.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("{expr} = —"))
                                    .font(FontId::monospace(11.5))
                                    .color(theme::current().text_dim),
                            );
                            if ui.small_button("✕").clicked() {
                                remove_idx = Some(idx);
                            }
                        });
                    }
                }
            });

        if let Some(reference) = expand_ref {
            if let Some(session) = self.debugger.as_mut() {
                session.expand_variable(reference);
            }
        }
        if let Some(expr) = add_expr {
            self.add_watch_expression(expr);
        }
        if let Some(idx) = remove_idx {
            if idx < self.debug_watches.len() {
                self.debug_watches.remove(idx);
                if let Some(session) = self.debugger.as_mut() {
                    session.sync_watches(&self.debug_watches);
                }
            }
        }
    }

    fn show_call_stack_panel(&mut self, ui: &mut egui::Ui) {
        let mut pick_frame: Option<(usize, Option<PathBuf>, usize)> = None;
        ui.add_space(2.0);
        egui::ScrollArea::vertical()
            .id_salt("vcs_stack_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let Some(session) = self.debugger.as_ref() else {
                    ui.label(
                        RichText::new("No hay sesión de depuración activa.")
                            .size(11.5)
                            .color(theme::current().text_faint),
                    );
                    return;
                };
                if session.frames.is_empty() {
                    ui.label(
                        RichText::new(if session.is_stopped() {
                            "Sin marcos en la pila."
                        } else {
                            "Ejecución en curso…"
                        })
                        .size(11.5)
                        .color(theme::current().text_faint),
                    );
                    return;
                }
                for (idx, frame) in session.frames.iter().enumerate() {
                    let selected = session.active_frame == Some(idx);
                    let loc = frame
                        .source_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| format!(" — {}:{}", n.to_string_lossy(), frame.line + 1))
                        .unwrap_or_default();
                    let label = format!("{}{loc}", frame.name);
                    if ui.selectable_label(selected, label).clicked() {
                        pick_frame = Some((idx, frame.source_path.clone(), frame.line));
                    }
                }
            });
        if let Some((idx, path, line)) = pick_frame {
            if let Some(session) = self.debugger.as_mut() {
                session.select_frame(idx);
            }
            if let Some(path) = path {
                self.debug_open_frame = Some((path, line));
            }
        }
    }
}

// ------------------------------------------- productividad Roslyn (spec 078)

impl App {
    fn request_cleanup(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.notify_status("Roslyn no está listo para limpiar el documento");
            return;
        }
        let path = solution::normalize(&self.docs[idx].path);
        self.send_document(path.clone());
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/cleanup",
            json!({ "path": path.to_string_lossy() }),
        );
        self.pending.insert(id, Pending::Cleanup { path });
        self.set_status("Limpiando documento…");
    }

    fn request_code_actions(&mut self, override_line: Option<usize>) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.notify_status("Roslyn no está listo para acciones rápidas");
            return;
        }
        let doc = &self.docs[idx];
        let (start_line, start_col, end_line, end_col) = if let Some(line) = override_line {
            (line, 0, line, doc.line_text(line).chars().count())
        } else if let Some((s, e)) = doc.selection() {
            let (sl, sc) = doc.char_to_roslyn_pos(s);
            let (el, ec) = doc.char_to_roslyn_pos(e);
            (sl, sc, el, ec)
        } else {
            let (l, c) = doc.char_to_roslyn_pos(doc.cursor);
            (l, c, l, c)
        };
        let path = solution::normalize(&doc.path);
        self.send_document(path.clone());
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/codeAction",
            json!({
                "path": path.to_string_lossy(),
                "line": start_line,
                "character": start_col,
                "endLine": end_line,
                "endCharacter": end_col,
            }),
        );
        self.pending.insert(id, Pending::CodeActions { line: start_line });
    }

    fn request_prepare_rename(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.notify_status("Roslyn no está listo para renombrar símbolos");
            return;
        }
        let path = solution::normalize(&self.docs[idx].path);
        let (line, character) = self.docs[idx].char_to_roslyn_pos(self.docs[idx].cursor);
        self.send_document(path.clone());
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/prepareRename",
            json!({
                "path": path.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(
            id,
            Pending::PrepareRename {
                path,
                line,
                character,
            },
        );
    }

    fn request_peek_definition(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.notify_status("Roslyn no está listo para ver definiciones");
            return;
        }
        let path = solution::normalize(&self.docs[idx].path);
        let (line, character) = self.docs[idx].char_to_roslyn_pos(self.docs[idx].cursor);
        self.send_document(path.clone());
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        let id = sidecar.request(
            "textDocument/definition",
            json!({
                "path": path.to_string_lossy(),
                "line": line,
                "character": character,
            }),
        );
        self.pending.insert(id, Pending::PeekDefinition);
    }

    fn request_call_hierarchy(&mut self) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        if !self.workspace_loaded || self.sidecar.is_none() {
            self.notify_status("Roslyn no está listo para la jerarquía de llamadas");
            return;
        }
        let path = solution::normalize(&self.docs[idx].path);
        let (line, character) = self.docs[idx].char_to_roslyn_pos(self.docs[idx].cursor);
        self.request_call_hierarchy_at(path, line, character);
    }

    fn request_call_hierarchy_at(&mut self, path: PathBuf, line: usize, character: usize) {
        if self.sidecar.is_none() {
            return;
        }
        // Evita programar otra actualización diferida por el `didChange` interno.
        self.call_hierarchy_anchor = None;
        self.send_document(path.clone());
        self.call_hierarchy_anchor = Some((path.clone(), line, character));
        let Some(sidecar) = self.sidecar.as_mut() else {
            return;
        };
        self.call_hierarchy = CallHierarchyState::default();
        let params = json!({
            "path": path.to_string_lossy(),
            "line": line,
            "character": character,
        });
        let id_in = sidecar.request("textDocument/incomingCalls", params.clone());
        let id_out = sidecar.request("textDocument/outgoingCalls", params);
        self.pending.insert(id_in, Pending::IncomingCalls);
        self.pending.insert(id_out, Pending::OutgoingCalls);
        self.set_status("Buscando jerarquía de llamadas…");
    }

    fn fold_all_current(&mut self, fold: bool) {
        let Some(idx) = self.active.filter(|&i| i < self.docs.len()) else {
            return;
        };
        let key = solution::path_key(&self.docs[idx].path);
        if fold {
            let ranges = editor::compute_fold_ranges(&self.docs[idx].text());
            let set: std::collections::BTreeSet<(usize, usize)> = ranges
                .into_iter()
                .map(|r| (r.start_line, r.end_line))
                .collect();
            self.folded_ranges.insert(key, set);
        } else {
            self.folded_ranges.remove(&key);
        }
    }

    fn apply_file_edits_batch(
        &mut self,
        files: &[vcs_csharp::FileEdits],
        label: &str,
        ctx: &egui::Context,
    ) {
        let mut applied_files = 0usize;
        let mut skipped_dirty = 0usize;
        for file_edits in files {
            let key = solution::path_key(Path::new(&file_edits.path));
            if let Some(idx) = self
                .docs
                .iter()
                .position(|d| solution::path_key(&d.path) == key)
            {
                if Some(idx) != self.active && self.docs[idx].dirty {
                    skipped_dirty += 1;
                    self.active = Some(idx);
                    self.log(
                        LogSource::Roslyn,
                        theme::current().warning,
                        format!(
                            "Omitido «{}» porque tiene cambios sin guardar",
                            self.docs[idx].path.display()
                        ),
                    );
                    continue;
                }
                if editor::apply_text_edits_single_undo(&mut self.docs[idx], &file_edits.edits) {
                    applied_files += 1;
                    self.highlight_key = None;
                    self.send_document(self.docs[idx].path.clone());
                }
            } else {
                let path = PathBuf::from(&file_edits.path);
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let mut temp = Document::from_text(path.clone(), &content);
                    if editor::apply_text_edits_single_undo(&mut temp, &file_edits.edits) {
                        if std::fs::write(&path, temp.text()).is_ok() {
                            applied_files += 1;
                            self.log(
                                LogSource::Roslyn,
                                theme::current().text_dim,
                                format!("{label}: actualizado en disco {}", path.display()),
                            );
                        }
                    }
                }
            }
        }
        let _ = ctx;
        if skipped_dirty > 0 {
            self.notify_status(format!(
                "{label}: {applied_files} archivo(s) actualizado(s), {skipped_dirty} omitido(s) por cambios sin guardar"
            ));
        } else if applied_files > 0 {
            self.notify_status(format!("{label}: {applied_files} archivo(s) actualizado(s)"));
        } else {
            self.notify_status("Sin cambios que aplicar");
        }
    }

    fn show_code_actions_modal(&mut self, ctx: &egui::Context) {
        let Some((line, _)) = self.code_actions_menu.as_ref().map(|(l, a)| (*l, a.len())) else {
            return;
        };
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.code_actions_menu = None;
            return;
        }
        let mut chosen: Option<vcs_csharp::CodeAction> = None;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_code_actions_modal"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(420.0);
                let title = format!("Acciones rápidas (línea {})", line + 1);
                dialog_header(ui, Icon::Edit, &title, &mut close);
                ui.add_space(6.0);
                if let Some((_, actions)) = &self.code_actions_menu {
                    for action in actions {
                        if ui
                            .selectable_label(false, RichText::new(&action.title).size(12.5))
                            .clicked()
                        {
                            chosen = Some(action.clone());
                        }
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() || close {
            self.code_actions_menu = None;
            return;
        }
        if let Some(action) = chosen {
            self.code_actions_menu = None;
            self.apply_file_edits_batch(&action.files, &action.title, ctx);
        }
    }

    fn show_rename_symbol_dialog(&mut self, ctx: &egui::Context) {
        if self.rename_symbol.is_none() {
            self.dialog = Dialog::None;
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.rename_symbol = None;
            self.dialog = Dialog::None;
            return;
        }
        let mut accept = false;
        let mut close = false;
        let response = egui::Modal::new(egui::Id::new("vcs_rename_symbol_dialog"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(400.0);
                dialog_header(ui, Icon::Edit, "Cambiar nombre de símbolo", &mut close);
                let Some(state) = self.rename_symbol.as_mut() else {
                    return;
                };
                ui.add_space(6.0);
                let mut output = egui::TextEdit::singleline(&mut state.name)
                    .id(egui::Id::new("vcs_rename_symbol_input"))
                    .desired_width(f32::INFINITY)
                    .text_color(theme::current().text)
                    .background_color(theme::current().ide_bg)
                    .margin(egui::Margin::symmetric(8, 6))
                    .show(ui);
                if self.dialog_focus {
                    output.response.request_focus();
                    self.dialog_focus = false;
                }
                if state.select_pending && output.response.has_focus() {
                    let len = state.name.chars().count();
                    let range = egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(len),
                    );
                    output.state.cursor.set_char_range(Some(range));
                    output.state.store(ctx, output.response.id);
                    state.select_pending = false;
                }
                if output.response.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    accept = true;
                }
                if let Some(err) = &state.error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(11.0).color(theme::current().warning));
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary_button(ui, "Renombrar").clicked() {
                            accept = true;
                        }
                        if secondary_button(ui, "Cancelar").clicked() {
                            close = true;
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() || close {
            self.rename_symbol = None;
            self.dialog = Dialog::None;
            return;
        }
        if accept {
            let Some(state) = self.rename_symbol.take() else {
                return;
            };
            let new_name = state.name.trim().to_string();
            if new_name.is_empty() {
                self.rename_symbol = Some(RenameSymbolState {
                    error: Some("El nombre no puede estar vacío".into()),
                    ..state
                });
                self.dialog_focus = true;
                return;
            }
            self.dialog = Dialog::None;
            if let Some(sidecar) = self.sidecar.as_mut() {
                let id = sidecar.request(
                    "textDocument/rename",
                    json!({
                        "path": state.path.to_string_lossy(),
                        "line": state.line,
                        "character": state.character,
                        "newName": new_name,
                    }),
                );
                self.pending.insert(id, Pending::RenameSymbol);
                self.set_status("Renombrando símbolo…");
            }
        }
    }

    fn show_peek_modal(&mut self, ctx: &egui::Context) {
        if self.peek.is_none() {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
            self.peek = None;
            return;
        }
        let mut close = false;
        let mut open_full: Option<(PathBuf, usize)> = None;
        let response = egui::Modal::new(egui::Id::new("vcs_peek_modal"))
            .frame(dialog_frame())
            .show(ctx, |ui| {
                ui.set_width(680.0);
                let Some(peek) = self.peek.as_ref() else {
                    return;
                };
                dialog_header(ui, Icon::Code, &format!("Peek: {}", peek.title), &mut close);
                ui.add_space(6.0);
                egui::ScrollArea::vertical()
                    .id_salt("vcs_peek_scroll")
                    .max_height(320.0)
                    .show(ui, |ui| {
                        let font_id = FontId::monospace(12.5);
                        let mut job = egui::text::LayoutJob::default();
                        job.wrap.max_width = f32::INFINITY;
                        let push = |job: &mut egui::text::LayoutJob, text: &str, color: Color32| {
                            job.append(
                                text,
                                0.0,
                                egui::TextFormat {
                                    font_id: font_id.clone(),
                                    color,
                                    ..Default::default()
                                },
                            );
                        };
                        for (offset, line) in peek.lines.iter().enumerate() {
                            let line_no = peek.first_line + offset;
                            push(
                                &mut job,
                                &format!("{:>4} | ", line_no + 1),
                                theme::current().text_dim,
                            );
                            let chars: Vec<char> = line.chars().collect();
                            if let Some(runs) = peek
                                .highlight
                                .as_ref()
                                .and_then(|hl| hl.lines.get(line_no))
                            {
                                let mut col = 0usize;
                                for run in runs {
                                    let start = run.start.min(chars.len());
                                    let end = run.end.min(chars.len());
                                    if end <= col {
                                        continue;
                                    }
                                    if start > col {
                                        let gap: String = chars[col..start].iter().collect();
                                        push(&mut job, &gap, COL_TEXT);
                                    }
                                    let s = start.max(col);
                                    if end > s {
                                        let text: String = chars[s..end].iter().collect();
                                        push(&mut job, &text, run.color);
                                        col = end;
                                    }
                                }
                                if col < chars.len() {
                                    let rest: String = chars[col..].iter().collect();
                                    push(&mut job, &rest, COL_TEXT);
                                }
                            } else if !chars.is_empty() {
                                push(&mut job, line, COL_TEXT);
                            }
                            push(&mut job, "\n", COL_TEXT);
                        }
                        ui.add(egui::Label::new(job).selectable(true));
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, "Cerrar").clicked() {
                            close = true;
                        }
                        if primary_button(ui, "Ir a la definición").clicked() {
                            open_full = Some((peek.path.clone(), peek.line));
                        }
                    });
                });
            });
        if response.backdrop_response.clicked() || close {
            self.peek = None;
            return;
        }
        if let Some((path, line)) = open_full {
            self.peek = None;
            self.jump_to_debug_frame(path, line, ctx);
        }
    }

    fn show_call_hierarchy_panel(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut jump: Option<(PathBuf, usize)> = None;
        ui.horizontal(|ui| {
            let sym = self
                .call_hierarchy
                .symbol
                .as_deref()
                .unwrap_or("—");
            ui.label(
                RichText::new(format!("Símbolo: {sym}"))
                    .size(11.5)
                    .strong()
                    .color(theme::current().text),
            );
            ui.separator();
            let in_count = self.call_hierarchy.incoming.len();
            let out_count = self.call_hierarchy.outgoing.len();
            if ui
                .selectable_label(
                    !self.call_hierarchy.show_outgoing,
                    format!("Llamadas entrantes ({in_count})"),
                )
                .clicked()
            {
                self.call_hierarchy.show_outgoing = false;
            }
            if ui
                .selectable_label(
                    self.call_hierarchy.show_outgoing,
                    format!("Llamadas salientes ({out_count})"),
                )
                .clicked()
            {
                self.call_hierarchy.show_outgoing = true;
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical()
            .id_salt("vcs_call_hierarchy_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let items = if self.call_hierarchy.show_outgoing {
                    &self.call_hierarchy.outgoing
                } else {
                    &self.call_hierarchy.incoming
                };
                if items.is_empty() {
                    let msg = self
                        .call_hierarchy
                        .reason
                        .as_deref()
                        .unwrap_or("Sin llamadas encontradas. Pulsa Ctrl+K, Ctrl+T sobre un símbolo.");
                    ui.label(RichText::new(msg).size(11.5).color(theme::current().text_faint));
                    return;
                }
                let mut groups: std::collections::BTreeMap<
                    String,
                    Vec<&vcs_csharp::CallHierarchyItem>,
                > = std::collections::BTreeMap::new();
                for item in items {
                    let group = if item.relative_path.is_empty() {
                        item.path.clone()
                    } else {
                        item.relative_path.clone()
                    };
                    groups.entry(group).or_default().push(item);
                }
                for (file, list) in groups {
                    egui::CollapsingHeader::new(
                        RichText::new(format!("{file} ({})", list.len()))
                            .size(11.5)
                            .color(theme::current().text_dim),
                    )
                    .id_salt(format!(
                        "vcs_hier_{}_{}",
                        self.call_hierarchy.show_outgoing, file
                    ))
                    .default_open(true)
                    .show(ui, |ui| {
                        for item in list {
                            let label = format!(
                                "{} — L{}  {}",
                                item.symbol,
                                item.line + 1,
                                item.line_text
                            );
                            if ui.selectable_label(false, label).clicked() {
                                jump = Some((PathBuf::from(&item.path), item.line));
                            }
                        }
                    });
                }
            });
        if let Some((path, line)) = jump {
            self.jump_to_debug_frame(path, line, ctx);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(mut session) = self.debugger.take() {
            session.disconnect();
        }
    }
}

#[cfg(test)]
mod spec_076_tests {
    use super::*;

    #[test]
    fn validate_item_name_accepts_and_rejects() {
        assert!(validate_item_name("MiProyecto").is_ok());
        assert!(validate_item_name("ñ-á_09").is_ok());
        assert!(validate_item_name("").is_err());
        assert!(validate_item_name(".").is_err());
        assert!(validate_item_name("..").is_err());
        assert!(validate_item_name("a/b").is_err());
        assert!(validate_item_name("a\\b").is_err());
        assert!(validate_item_name("a:b").is_err());
        assert!(validate_item_name("a?").is_err());
        assert!(validate_item_name("a\tb").is_err());
    }

    #[test]
    fn update_solution_reference_rewrites_project_name() {
        let dir = std::env::temp_dir().join(format!("vcs_spec076_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sln = dir.join("Sol.sln");
        let text = "Microsoft Visual Studio Solution File, Format Version 12.00\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"Foo\", \"Foo.csproj\", \"{11111111-1111-1111-1111-111111111111}\"\r\n\
EndProject\r\n";
        std::fs::write(&sln, text).unwrap();
        let old = dir.join("Foo.csproj");
        let new = dir.join("Bar.csproj");
        assert!(update_solution_reference(&sln, &old, &new).unwrap());
        let updated = std::fs::read_to_string(&sln).unwrap();
        assert!(updated.contains("\"Bar.csproj\""));
        assert!(updated.contains("= \"Bar\","));
        assert!(!updated.contains("Foo.csproj"));

        // Sin referencias: `Ok(false)` y el archivo no cambia.
        let other = dir.join("Other.sln");
        std::fs::write(&other, "sin referencias").unwrap();
        let missing_old = dir.join("No.csproj");
        let missing_new = dir.join("Si.csproj");
        assert!(!update_solution_reference(&other, &missing_old, &missing_new).unwrap());
        assert_eq!(
            std::fs::read_to_string(&other).unwrap(),
            "sin referencias"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn update_solution_reference_rewrites_subfolder_path_only_on_boundary() {
        let dir = std::env::temp_dir().join(format!("vcs_spec076b_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let sln = dir.join("Sol.sln");
        let text = "Microsoft Visual Studio Solution File, Format Version 12.00\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"Foo\", \"src\\Foo\\Foo.csproj\", \"{11111111-1111-1111-1111-111111111111}\"\r\n\
Project(\"{FAE04EC0-301F-11D3-BF4B-00C04F79EFBC}\") = \"MyFoo\", \"src\\MyFoo\\MyFoo.csproj\", \"{22222222-2222-2222-2222-222222222222}\"\r\n\
EndProject\r\n";
        std::fs::write(&sln, text).unwrap();
        let old = dir.join("src/Foo/Foo.csproj");
        let new = dir.join("src/Foo/Bar.csproj");
        assert!(update_solution_reference(&sln, &old, &new).unwrap());
        let updated = std::fs::read_to_string(&sln).unwrap();
        // La ruta referenciada se actualiza (FR-003).
        assert!(updated.contains("\"src\\Foo\\Bar.csproj\""));
        assert!(updated.contains("= \"Bar\","));
        // El otro proyecto no se toca: «MyFoo.csproj» no es «Foo.csproj».
        assert!(updated.contains("\"src\\MyFoo\\MyFoo.csproj\""));
        assert!(updated.contains("= \"MyFoo\","));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn terminal_attempts_offer_shell_candidates() {
        let attempts = terminal_attempts(Path::new("C:/sol"));
        #[cfg(windows)]
        {
            assert_eq!(attempts.len(), 1);
            assert_eq!(attempts[0].0, "cmd.exe");
            assert_eq!(attempts[0].1, vec!["/k".to_string()]);
        }
        #[cfg(not(windows))]
        {
            assert_eq!(attempts.len(), 4);
            assert!(attempts.iter().all(|(_, args)| {
                args.iter().any(|a| a.contains("C:/sol"))
            }));
        }
    }

    #[test]
    fn publish_dir_is_extracted_from_msbuild_output() {
        let output = "  HelloWorld -> C:\\tmp\\HelloWorld\\bin\\Release\\net10.0\\HelloWorld.dll\n  HelloWorld -> C:\\tmp\\HelloWorld\\bin\\Release\\net10.0\\publish\\\n";
        assert_eq!(
            extract_publish_dir(output),
            Some(PathBuf::from(
                "C:\\tmp\\HelloWorld\\bin\\Release\\net10.0\\publish"
            ))
        );
        assert_eq!(extract_publish_dir("sin rutas"), None);
    }

    #[test]
    fn publish_args_use_release_configuration() {
        let args = App::publish_args(Path::new("C:/proyectos/App/App.csproj"));
        assert_eq!(args[0], "publish");
        assert!(args.iter().any(|arg| arg == "-c"));
        assert!(args.iter().any(|arg| arg == "Release"));
        assert!(args.iter().any(|arg| arg.ends_with("App.csproj")));
    }

    #[test]
    fn settings_round_trip_theme() {
        let dir = std::env::temp_dir().join(format!("vcs_spec079_{}", std::process::id()));
        let path = dir.join("settings.json");
        let settings = Settings {
            theme: "light".into(),
        };
        save_settings_to(&path, &settings).unwrap();
        assert_eq!(load_settings_from(&path), settings);
        assert_eq!(load_settings_from(&dir.join("missing.json")).theme, "");
        std::fs::write(&path, "{ corrupto").unwrap();
        assert_eq!(load_settings_from(&path), Settings::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn copy_dir_recursive_copies_tree() {
        let base = std::env::temp_dir().join(format!("vcs_copy076_{}", std::process::id()));
        let src = base.join("src");
        let dst = base.join("dst");
        std::fs::create_dir_all(src.join("sub")).unwrap();
        std::fs::write(src.join("a.txt"), "hola").unwrap();
        std::fs::write(src.join("sub/b.txt"), "mundo").unwrap();
        copy_dir_recursive(&src, &dst).unwrap();
        assert_eq!(std::fs::read_to_string(dst.join("a.txt")).unwrap(), "hola");
        assert_eq!(
            std::fs::read_to_string(dst.join("sub/b.txt")).unwrap(),
            "mundo"
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod spec_080_tests {
    use super::*;

    #[test]
    fn run_indicator_state_priorities() {
        assert_eq!(
            run_indicator_state(true, true),
            RunIndicator::Debugging
        );
        assert_eq!(
            run_indicator_state(true, false),
            RunIndicator::Debugging
        );
        assert_eq!(run_indicator_state(false, true), RunIndicator::Running);
        assert_eq!(run_indicator_state(false, false), RunIndicator::Idle);
    }
}
