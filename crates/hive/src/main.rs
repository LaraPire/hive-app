#![forbid(unsafe_code)]

mod app;
mod bridge;
mod data;
mod i18n;
mod icons;
mod pages;
mod theme;
mod ui;

use app::{Page, State, ThemeMode};
use i18n::Lang;
use rune::AppSpec;

/// Screenshot scenes (`--scene <name>` with `--snap`): fixed mock data, no disk or process access.
fn mock_projects() -> Vec<hive_core::core::ProjectInfo> {
    let mk = |name: &str, kind: &str, desc: &str| hive_core::core::ProjectInfo {
        id: None,
        name: name.into(),
        project_type: kind.into(),
        path: format!("/home/dev/Projects/{name}"),
        description: Some(desc.into()),
        created_at: Some("2026-12-01".into()),
        package_manager: None,
        status: None,
        version: None,
        source_type: None,
        github_repo: None,
        php_version: Some("8.3".into()),
        entry_point: Some("index.php".into()),
        node_version: None,
        port: Some(8000),
        host: Some("127.0.0.1".into()),
        db_driver: None,
        db_name: None,
        db_user: None,
        db_host: None,
        db_port: None,
        site_title: None,
        site_url: None,
        admin_user: None,
        admin_email: None,
    };
    vec![
        mk("shop-api", "laravel", "Store backend"),
        mk("blog", "wordpress", "Company blog"),
        mk("landing", "static", ""),
        mk("dashboard", "vite", "Admin UI"),
        mk("web-app", "nextjs", ""),
    ]
}

fn seed(s: &mut State, fa: bool, dark: bool) {
    s.lang = if fa { Lang::Fa } else { Lang::En };
    s.theme = if dark { ThemeMode::Dark } else { ThemeMode::Light };
    s.projects = mock_projects();
    s.projects_loaded = true;
    s.servers = vec![hive_core::service::ServerInfo {
        project_path: s.projects[0].path.clone(),
        project_name: "shop-api".into(),
        project_type: "laravel".into(),
        port: 8000,
        pid: 4242,
        url: "http://127.0.0.1:8000".into(),
        started_at: "now".into(),
        is_running: true,
    }];
    s.env.loaded = true;
    s.env.php = Some(hive_core::core::RuntimeInfo { found: true, version: Some("8.3.14".into()), path: Some("/usr/bin/php".into()), is_hive: false });
    s.env.node = Some(hive_core::core::RuntimeInfo { found: true, version: Some("22.11.0".into()), path: Some("/usr/bin/node".into()), is_hive: true });
}

macro_rules! scene {
    ($name:literal, $fa:expr, $dark:expr, $page:expr) => {
        ($name, |s: &mut State| {
            seed(s, $fa, $dark);
            s.page = $page;
        })
    };
}

fn main() {
    let spec = AppSpec::<State> {
        scenes: &[
            scene!("dash-en", false, true, Page::Dashboard),
            scene!("dash-fa", true, true, Page::Dashboard),
            scene!("dash-light", true, false, Page::Dashboard),
            scene!("projects-fa", true, true, Page::Projects),
            scene!("new-fa", true, true, Page::NewProject),
            scene!("runtimes-en", false, true, Page::Runtimes),
            scene!("settings-fa", true, true, Page::Settings),
            scene!("docker-fa", true, true, Page::Docker),
            scene!("tunnel-fa", true, true, Page::Tunnel),
            ("project-fa", |s| {
                seed(s, true, true);
                s.page = Page::Project(s.projects[0].path.clone());
                s.detail_log = vec!["INFO  Server started on http://127.0.0.1:8000".into(), "GET /api/products 200 12ms".into(), "GET /api/cart 200 8ms".into()];
            }),
            ("delete-fa", |s| {
                seed(s, true, true);
                s.page = Page::Projects;
                s.confirm_delete = Some(s.projects[1].path.clone());
            }),
            ("form-fa", |s| {
                seed(s, true, true);
                s.page = Page::NewProject;
                s.create.kind = Some("wordpress");
            }),
            ("onboard-fa", |s| {
                seed(s, true, true);
                s.onboarding = true;
            }),
            ("onboard-en", |s| {
                seed(s, false, true);
                s.onboarding = true;
            }),
        ],
        fonts: &[
            include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf"),
            include_bytes!("../assets/fonts/Vazirmatn-Medium.ttf"),
            include_bytes!("../assets/fonts/Vazirmatn-SemiBold.ttf"),
            include_bytes!("../assets/fonts/Vazirmatn-Bold.ttf"),
        ],
        families: ("Vazirmatn", "ui-monospace"),
        ..AppSpec::new("Hive", (1180.0, 760.0), State::new, app::view)
    };
    let snapshot = std::env::args().any(|a| a == "--snap");
    let app = rune::App::new(spec);
    bridge::install(app.handle());
    if !snapshot {
        pages::create::subscribe();
        data::load_all();
    }
    app.run();
}
