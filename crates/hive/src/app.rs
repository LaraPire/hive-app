//! Application state, navigation and the window frame.

use std::collections::HashSet;
use std::time::Duration;

use hive_core::core::{ProjectInfo, RuntimeInfo};
use hive_core::types::UserConfig;
use hive_core::modules::{ContainerInfo, DockerInfo, CloudflaredInfo, TunnelSession};
use hive_core::service::ServerInfo;
use rune::{Cx, Direction, El, TextEdit, col, el, icon, row, text};

use crate::bridge;
use crate::i18n::Lang;
use crate::icons;
use crate::pages;
use crate::ui::{self, Tone, Ui};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

impl ThemeMode {
    pub fn code(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::System => "system",
        }
    }

    pub fn from_code(code: &str) -> ThemeMode {
        match code {
            "light" => ThemeMode::Light,
            "system" => ThemeMode::System,
            _ => ThemeMode::Dark,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Page {
    Dashboard,
    Projects,
    NewProject,
    /// A project, by its folder path.
    Project(String),
    Runtimes,
    Docker,
    Tunnel,
    Settings,
}

impl Page {
    /// The sidebar entry this page belongs to.
    pub fn section(&self) -> Page {
        match self {
            Page::NewProject | Page::Project(_) => Page::Projects,
            other => other.clone(),
        }
    }
}

pub struct Toast {
    pub id: u64,
    pub message: String,
    pub tone: Tone,
}

/// Facts about the machine, gathered once at start-up and on demand.
#[derive(Default, Clone)]
pub struct Environment {
    pub loaded: bool,
    pub php: Option<RuntimeInfo>,
    pub node: Option<RuntimeInfo>,
    pub docker: Option<DockerInfo>,
    pub cloudflared: Option<CloudflaredInfo>,
}

#[derive(Default)]
pub struct DockerState {
    pub loaded: bool,
    pub loading: bool,
    pub show_all: bool,
    pub containers: Vec<ContainerInfo>,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct TunnelState {
    pub loaded: bool,
    pub active: Vec<TunnelSession>,
    pub history: Vec<TunnelSession>,
    pub installing: bool,
}

pub struct State {
    pub lang: Lang,
    pub theme: ThemeMode,
    pub cfg: UserConfig,
    pub page: Page,
    pub onboarding: bool,

    pub projects: Vec<ProjectInfo>,
    pub projects_loaded: bool,
    pub servers: Vec<ServerInfo>,
    pub filter: TextEdit,

    pub env: Environment,
    pub docker: DockerState,
    pub tunnel: TunnelState,

    pub detail_log: Vec<String>,
    pub confirm_delete: Option<String>,
    pub delete_files: bool,
    pub busy: HashSet<String>,
    pub toast: Option<Toast>,
    pub next_toast: u64,

    pub create: pages::create::CreateState,
    pub settings: pages::settings::SettingsState,
    pub onboard: pages::onboarding::OnboardState,
}

impl State {
    pub fn new() -> State {
        State {
            lang: Lang::En,
            theme: ThemeMode::Dark,
            cfg: UserConfig::default(),
            page: Page::Dashboard,
            onboarding: false,
            projects: Vec::new(),
            projects_loaded: false,
            servers: Vec::new(),
            filter: TextEdit::new(""),
            env: Environment::default(),
            docker: DockerState::default(),
            tunnel: TunnelState::default(),
            detail_log: Vec::new(),
            confirm_delete: None,
            delete_files: false,
            busy: HashSet::new(),
            toast: None,
            next_toast: 1,
            create: pages::create::CreateState::new(),
            settings: pages::settings::SettingsState::new(),
            onboard: pages::onboarding::OnboardState::new(),
        }
    }

    pub fn server_for(&self, path: &str) -> Option<&ServerInfo> {
        self.servers.iter().find(|s| s.project_path == path && s.is_running)
    }

    pub fn project(&self, path: &str) -> Option<&ProjectInfo> {
        self.projects.iter().find(|p| p.path == path)
    }

    pub fn is_busy(&self, key: &str) -> bool {
        self.busy.contains(key)
    }

    /// Show a short message that disappears by itself.
    pub fn notify(&mut self, message: impl Into<String>, tone: Tone) {
        let id = self.next_toast;
        self.next_toast += 1;
        self.toast = Some(Toast { id, message: message.into(), tone });
        bridge::later(Duration::from_millis(3800), move || {
            bridge::apply(move |s| {
                if s.toast.as_ref().is_some_and(|t| t.id == id) {
                    s.toast = None;
                }
            });
        });
    }

    /// Apply a loaded configuration to the live settings.
    pub fn apply_config(&mut self, cfg: UserConfig) {
        self.lang = Lang::from_code(&cfg.language);
        self.theme = ThemeMode::from_code(&cfg.theme);
        self.onboarding = !cfg.onboarding_complete;
        self.cfg = cfg;
    }
}

impl Default for State {
    fn default() -> Self {
        State::new()
    }
}

// ── navigation ──────────────────────────────────────────────────────────────────────────────

pub fn go(s: &mut State, page: Page) {
    match &page {
        Page::Dashboard | Page::Projects => crate::data::refresh_projects(),
        Page::Docker => crate::data::refresh_docker(s),
        Page::Tunnel => crate::data::refresh_tunnels(),
        Page::Runtimes => crate::data::refresh_environment(),
        Page::NewProject => pages::create::open(s),
        Page::Project(path) => {
            s.detail_log.clear();
            crate::data::watch_project(Some(path.clone()));
        }
        Page::Settings => pages::settings::open(s),
    }
    if !matches!(page, Page::Project(_)) {
        crate::data::watch_project(None);
    }
    s.page = page;
}

// ── view ────────────────────────────────────────────────────────────────────────────────────

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.theme {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => cx.system_dark(),
    };
    let ui = Ui::new(dark, s.lang);
    let p = ui.p;

    let body = if s.onboarding {
        pages::onboarding::view(&ui, s)
    } else {
        let content = match &s.page {
            Page::Dashboard => pages::dashboard::view(&ui, s),
            Page::Projects => pages::projects::view(&ui, s),
            Page::NewProject => pages::create::view(&ui, s),
            Page::Project(path) => pages::project::view(&ui, s, path),
            Page::Runtimes => pages::runtimes::view(&ui, s),
            Page::Docker => pages::docker::view(&ui, s),
            Page::Tunnel => pages::tunnel::view(&ui, s),
            Page::Settings => pages::settings::view(&ui, s),
        };
        row().w_full().h_full().child(sidebar(&ui, s)).child(content)
    };

    let mut root = col().key("root").w_full().h_full().fill(p.bg).child(body);
    if let Some(dialog) = pages::projects::delete_dialog(&ui, s) {
        root = root.child(dialog);
    }
    if let Some(toast) = &s.toast {
        root = root.child(toast_view(&ui, toast));
    }
    if s.lang.is_rtl() {
        root = root.dir(Direction::Rtl);
    }
    root
}

fn toast_view(ui: &Ui, toast: &Toast) -> El {
    let (fg, _) = ui.tone(toast.tone);
    let glyph = match toast.tone {
        Tone::Ok => &icons::CHECK,
        Tone::Danger | Tone::Warn => &icons::ALERT,
        _ => &icons::INFO,
    };
    row().pin(Some(0.0), None, Some(0.0), Some(28.0)).justify_center().child(
        row()
            .key("toast")
            .gap(10.0)
            .px(16.0)
            .py(11.0)
            .items_center()
            .radius(10.0)
            .fill(ui.p.surface_hi)
            .border(1.0, ui.p.border)
            .child(icon(glyph, 17.0).color(fg))
            .child(text(toast.message.clone()).font(ui::LABEL).color(ui.p.text)),
    )
}

const NAV: [(Page, &str, &rune::Icon); 6] = [
    (Page::Dashboard, "nav.dashboard", &icons::HOME),
    (Page::Projects, "nav.projects", &icons::FOLDER),
    (Page::Runtimes, "nav.runtimes", &icons::CPU),
    (Page::Docker, "nav.docker", &icons::BOX),
    (Page::Tunnel, "nav.tunnel", &icons::LINK),
    (Page::Settings, "nav.settings", &icons::SLIDERS),
];

fn sidebar(ui: &Ui, s: &State) -> El {
    let p = ui.p;
    let current = s.page.section();

    let brand = row()
        .gap(10.0)
        .items_center()
        .px(8.0)
        .h(44.0)
        .child(ui.icon_tile(&icons::HIVE, Tone::Accent, 34.0))
        .child(
            col()
                .child(text(ui.t("app.name")).font(ui::H2).color(p.text))
                .child(text(ui.t("app.tagline")).font(ui::SMALL).color(p.faint)),
        );

    let mut nav = col().gap(3.0).w_full();
    for (page, key, glyph) in NAV.iter() {
        let active = *page == current;
        let target = page.clone();
        let mut item = row()
            .key(format!("nav-{key}"))
            .role("button")
            .label(ui.t(key))
            .w_full()
            .h(38.0)
            .px(12.0)
            .gap(12.0)
            .items_center()
            .radius(9.0)
            .fill(if active { p.accent_soft } else { rune::Color::TRANSPARENT })
            .hover(if active { p.accent_soft } else { p.hover })
            .focusable(true)
            .on_press(move |s: &mut State| go(s, target.clone()))
            .child(icon(glyph, 18.0).color(if active { p.accent } else { p.muted }))
            .child(
                text(ui.t(key))
                    .font(ui::LABEL)
                    .color(if active { p.text } else { p.muted })
                    .grow(1.0),
            );
        if *page == Page::Dashboard && !s.servers.is_empty() {
            item = item.child(ui.badge(ui.num(s.servers.len().to_string()), Tone::Ok));
        }
        nav = nav.child(item);
    }

    col()
        .key("sidebar")
        .w(236.0)
        .h_full()
        .shrink()
        .px(12.0)
        .py(16.0)
        .gap(20.0)
        .fill(p.sidebar)
        .child(brand)
        .child(nav)
        .child(el().grow(1.0))
        .child(
            row()
                .px(8.0)
                .child(text(format!("v{}", env!("CARGO_PKG_VERSION"))).font(ui::SMALL).color(p.faint)),
        )
}
