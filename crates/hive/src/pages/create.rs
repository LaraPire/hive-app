//! The "new project" flow: pick a type, fill in its options, watch the scaffolder run.

use hive_core::events::{self, EventSink};
use hive_core::modules;
use rune::{El, TextEdit, col, row, text};

use crate::app::{Page, State, go};
use crate::bridge;
use crate::data;
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

pub const TYPES: [&str; 9] = ["laravel", "php", "wordpress", "nodejs", "nextjs", "react", "vite", "vue", "static"];
const MANAGERS: [&str; 4] = ["npm", "pnpm", "yarn", "bun"];
const NODE_FRAMEWORKS: [&str; 4] = ["express", "fastify", "koa", "none"];
const REACT_TEMPLATES: [&str; 2] = ["react", "react-swc"];
const VITE_TEMPLATES: [&str; 5] = ["vanilla", "react", "vue", "svelte", "preact"];

pub struct CreateState {
    pub kind: Option<&'static str>,
    pub name: TextEdit,
    pub location: TextEdit,
    pub description: TextEdit,
    pub port: TextEdit,
    pub php_version: TextEdit,
    pub entry: TextEdit,
    pub vendor: TextEdit,
    pub package: TextEdit,
    pub namespace: TextEdit,
    pub site_title: TextEdit,
    pub admin_user: TextEdit,
    pub admin_pass: TextEdit,
    pub admin_email: TextEdit,
    pub db_name: TextEdit,
    pub db_user: TextEdit,
    pub db_pass: TextEdit,
    pub db_host: TextEdit,
    pub pm: usize,
    pub template: usize,
    pub install_deps: bool,
    pub css: bool,
    pub js: bool,
    pub running: bool,
    pub done: bool,
    pub run_id: String,
    pub log: Vec<String>,
    pub error: Option<String>,
}

impl CreateState {
    pub fn new() -> Self {
        let e = |s: &str| TextEdit::new(s.to_string());
        CreateState {
            kind: None,
            name: e(""),
            location: e(""),
            description: e(""),
            port: e("3000"),
            php_version: e("8.3"),
            entry: e("index.js"),
            vendor: e("vendor"),
            package: e(""),
            namespace: e("App"),
            site_title: e(""),
            admin_user: e("admin"),
            admin_pass: e(""),
            admin_email: e("admin@example.com"),
            db_name: e(""),
            db_user: e("root"),
            db_pass: e(""),
            db_host: e("127.0.0.1"),
            pm: 0,
            template: 0,
            install_deps: true,
            css: true,
            js: true,
            running: false,
            done: false,
            run_id: String::new(),
            log: Vec::new(),
            error: None,
        }
    }
}

/// Start from a clean form every time the page opens.
pub fn open(s: &mut State) {
    let location = if s.cfg.default_projects_path.trim().is_empty() {
        hive_core::modules::common::path::hive_projects_dir().to_string_lossy().to_string()
    } else {
        s.cfg.default_projects_path.clone()
    };
    if !s.create.running {
        s.create = CreateState::new();
        s.create.location = TextEdit::new(location);
    }
}

/// Route scaffolder output to the log of the run in progress. Call once at start-up.
pub fn subscribe() {
    events::subscribe(|ev| {
        let Some(run) = ev.payload.get("runId").and_then(|v| v.as_str()).map(str::to_string) else { return };
        let kind = ev.payload.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let Some(data) = ev.payload.get("data").and_then(|v| v.as_str()).map(str::to_string) else {
            let _ = kind;
            return;
        };
        bridge::apply(move |s| {
            if s.create.run_id == run {
                for line in data.lines().filter(|l| !l.trim().is_empty()) {
                    s.create.log.push(line.to_string());
                }
                let excess = s.create.log.len().saturating_sub(400);
                s.create.log.drain(..excess);
            }
        });
    });
}

macro_rules! accessors {
    ($($f:ident),*) => { $(fn $f(s: &mut State) -> &mut TextEdit { &mut s.create.$f })* };
}
accessors!(name, location, description, port, php_version, entry, vendor, package, namespace, site_title, admin_user, admin_pass, admin_email, db_name, db_user, db_pass, db_host);

fn uses_node(kind: &str) -> bool {
    matches!(kind, "nodejs" | "nextjs" | "react" | "vite" | "vue")
}

fn choose(ui: &Ui) -> El {
    let mut grid = col().w_full().gap(14.0);
    let mut line = row().w_full().gap(14.0);
    let mut in_line = 0;
    for kind in TYPES {
        let (glyph, tone) = super::type_glyph(kind);
        let key: &'static str = match kind {
            "laravel" => "type.laravel.desc",
            "php" => "type.php.desc",
            "wordpress" => "type.wordpress.desc",
            "nodejs" => "type.nodejs.desc",
            "nextjs" => "type.nextjs.desc",
            "react" => "type.react.desc",
            "vite" => "type.vite.desc",
            "vue" => "type.vue.desc",
            _ => "type.static.desc",
        };
        line = line.child(
            col()
                .key(format!("kind-{kind}"))
                .role("button")
                .label(super::type_name(ui.lang, kind))
                .w(0.0)
                .grow(1.0)
                .padding(16.0)
                .gap(10.0)
                .radius(12.0)
                .fill(ui.p.surface)
                .border(1.0, ui.p.border)
                .hover(ui.p.hover)
                .focusable(true)
                .on_press(move |s: &mut State| {
                    s.create.kind = Some(kind);
                    s.create.name = TextEdit::new("");
                    s.create.port = TextEdit::new(if kind == "wordpress" { "8080" } else if kind == "static" { "5500" } else { "3000" });
                })
                .child(ui.icon_tile(glyph, tone, 40.0))
                .child(text(super::type_name(ui.lang, kind)).font(ui::H3).color(ui.p.text))
                .child(ui.small(ui.t(key))),
        );
        in_line += 1;
        if in_line == 3 {
            grid = grid.child(line);
            line = row().w_full().gap(14.0);
            in_line = 0;
        }
    }
    if in_line > 0 {
        grid = grid.child(line);
    }
    col().w_full().gap(14.0).child(ui.muted(ui.t("new.choose"))).child(grid)
}

fn pick(ui: &Ui, key: &'static str, items: &[&str], current: usize, on: fn(&mut State, usize)) -> El {
    let opts: Vec<(usize, String)> = items.iter().enumerate().map(|(i, n)| (i, n.to_string())).collect();
    ui.segmented(key, &opts, current, on)
}

fn form(ui: &Ui, s: &State, kind: &'static str) -> El {
    let t = |k| ui.t(k);
    let c = &s.create;
    let mut f = ui.card().w_full().gap(14.0);
    f = f.child(ui.field(t("new.name"), ui.input_ltr("f-name", &c.name, "my-project", Some(&icons::PACKAGE), name)));
    if kind != "wordpress" {
        f = f.child(ui.field(t("new.location"), ui.input_ltr("f-loc", &c.location, &ui.ltr("~/Projects"), Some(&icons::FOLDER), location)));
    }
    match kind {
        "php" => {
            f = f
                .child(ui.field(t("new.description"), ui.input("f-desc", &c.description, "", None, description)))
                .child(ui.field(t("new.php_version"), ui.input_ltr("f-php", &c.php_version, "8.3", None, php_version)))
                .child(ui.field(t("new.entry"), ui.input_ltr("f-entry", &c.entry, "index.php", None, entry)))
                .child(ui.field(t("new.vendor"), ui.input_ltr("f-vendor", &c.vendor, "vendor", None, vendor)))
                .child(ui.field(t("new.package"), ui.input_ltr("f-pkg", &c.package, "my-package", None, package)))
                .child(ui.field(t("new.namespace"), ui.input_ltr("f-ns", &c.namespace, "App", None, namespace)));
        }
        "wordpress" => {
            f = f
                .child(ui.field(t("new.site_title"), ui.input("f-title", &c.site_title, "", None, site_title)))
                .child(ui.field(t("new.admin_user"), ui.input_ltr("f-au", &c.admin_user, "admin", None, admin_user)))
                .child(ui.field(t("new.admin_pass"), ui.input("f-ap", &c.admin_pass, "", None, admin_pass)))
                .child(ui.field(t("new.admin_email"), ui.input_ltr("f-ae", &c.admin_email, "", None, admin_email)))
                .child(ui.field(t("new.db_name"), ui.input_ltr("f-dbn", &c.db_name, "wordpress", None, db_name)))
                .child(ui.field(t("new.db_user"), ui.input_ltr("f-dbu", &c.db_user, "root", None, db_user)))
                .child(ui.field(t("new.db_pass"), ui.input_ltr("f-dbp", &c.db_pass, "", None, db_pass)))
                .child(ui.field(t("new.db_host"), ui.input_ltr("f-dbh", &c.db_host, "127.0.0.1", None, db_host)))
                .child(ui.field(t("c.port"), ui.input_ltr("f-port", &c.port, "8080", None, port)));
        }
        "nodejs" => {
            f = f
                .child(ui.field(t("new.framework"), pick(ui, "f-fw", &NODE_FRAMEWORKS, c.template, |s, i| s.create.template = i)))
                .child(ui.field(t("new.entry"), ui.input_ltr("f-entry", &c.entry, "index.js", None, entry)))
                .child(ui.field(t("c.port"), ui.input_ltr("f-port", &c.port, "3000", None, port)))
                .child(ui.field(t("new.description"), ui.input("f-desc", &c.description, "", None, description)));
        }
        "nextjs" => {
            f = f.child(ui.field(t("c.port"), ui.input_ltr("f-port", &c.port, "3000", None, port)));
        }
        "react" => {
            f = f.child(ui.field(t("new.template"), pick(ui, "f-tpl", &REACT_TEMPLATES, c.template, |s, i| s.create.template = i)));
        }
        "vite" => {
            f = f.child(ui.field(t("new.template"), pick(ui, "f-tpl", &VITE_TEMPLATES, c.template, |s, i| s.create.template = i)));
        }
        "static" => {
            f = f.child(ui.field(t("c.port"), ui.input_ltr("f-port", &c.port, "5500", None, port)));
        }
        _ => {}
    }
    if uses_node(kind) {
        f = f.child(ui.field(t("new.pm"), pick(ui, "f-pm", &MANAGERS, c.pm, |s, i| s.create.pm = i)));
    }
    if matches!(kind, "nodejs" | "vite") {
        f = f.child(toggle_row(ui, "f-deps", t("new.install_deps"), c.install_deps, |s| s.create.install_deps = !s.create.install_deps));
    }
    if kind == "static" {
        f = f
            .child(toggle_row(ui, "f-css", t("new.css"), c.css, |s| s.create.css = !s.create.css))
            .child(toggle_row(ui, "f-js", t("new.js"), c.js, |s| s.create.js = !s.create.js));
    }
    f
}

fn toggle_row(ui: &Ui, key: &'static str, label: &str, on: bool, flip: fn(&mut State)) -> El {
    row()
        .w_full()
        .gap(10.0)
        .items_center()
        .child(text(label.to_string()).font(ui::LABEL).color(ui.p.text).grow(1.0))
        .child(ui.toggle(key, on, move |s, _| flip(s)))
}

fn progress(ui: &Ui, s: &State) -> El {
    let c = &s.create;
    let mut log = col().key("create-log").w_full().h(300.0).padding(12.0).radius(10.0).fill(ui.p.log_bg).scroll(rune::ScrollSpec::default());
    for line in &c.log {
        log = log.child(ui.mono(line.clone()));
    }
    let mut card = ui.card().w_full().child(row().w_full().gap(10.0).items_center().child(ui.h2(
        if c.done {
            ui.t("new.created")
        } else if c.error.is_some() {
            ui.t("new.failed")
        } else {
            ui.t("new.creating")
        },
    )));
    if let Some(e) = &c.error {
        card = card.child(text(e.clone()).font(ui::BODY).color(ui.p.danger));
    }
    card = card.child(log);
    if c.done {
        card = card.child(row().w_full().justify_end().child(ui.button("new-open", ui.t("new.open_project"), Some(&icons::FOLDER), Kind::Primary, |s, _| {
            s.create.running = false;
            go(s, Page::Projects);
        })));
    } else if c.error.is_some() {
        card = card.child(row().w_full().justify_end().child(ui.button("new-retry", ui.t("c.back"), None, Kind::Secondary, |s, _| {
            s.create.running = false;
            s.create.error = None;
        })));
    }
    card
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let c = &s.create;
    let mut actions = vec![];
    let body = if c.running || c.done || c.error.is_some() {
        progress(ui, s)
    } else if let Some(kind) = c.kind {
        actions.push(ui.icon_button("new-back", t("c.back"), &icons::CHEVRON_LEFT, |s, _| s.create.kind = None));
        actions.push(ui.button("new-create", t("c.create"), Some(&icons::PLUS), Kind::Primary, move |s, _| submit(s, kind)));
        form(ui, s, kind)
    } else {
        choose(ui)
    };
    ui.page(t("new.title"), None, actions, body)
}

fn fail(s: &mut State, key: &'static str) {
    let m = crate::i18n::tr(s.lang, key);
    s.notify(m, Tone::Danger);
}

fn submit(s: &mut State, kind: &'static str) {
    let c = &s.create;
    let name = c.name.text.trim().to_string();
    if name.is_empty() {
        return fail(s, "new.name_required");
    }
    if !name.chars().all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.')) {
        return fail(s, "new.name_invalid");
    }
    let location = c.location.text.trim().to_string();
    if kind != "wordpress" && location.is_empty() {
        return fail(s, "new.path_required");
    }
    let port: Option<u16> = c.port.text.trim().parse().ok();
    let pm = MANAGERS[c.pm.min(3)].to_string();
    let run_id = format!("run-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default());
    let opt = |e: &TextEdit| Some(e.text.trim().to_string()).filter(|v| !v.is_empty());
    let sink = EventSink::new();
    let run = Some(run_id.clone());

    let job: std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send>> = match kind {
        "laravel" => Box::pin(modules::create_laravel_project(sink, location, name, vec![], run)),
        "php" => {
            let package = opt(&c.package).unwrap_or_else(|| name.to_lowercase());
            Box::pin(modules::create_php_project(
                sink,
                location,
                name,
                c.description.text.to_string(),
                c.php_version.text.trim().to_string(),
                c.entry.text.trim().to_string(),
                c.vendor.text.trim().to_string(),
                package,
                c.namespace.text.trim().to_string(),
                "src".to_string(),
                None,
                run,
            ))
        }
        "wordpress" => {
            let db_name = opt(&c.db_name).unwrap_or_else(|| name.replace(['-', '.'], "_"));
            let port = port.unwrap_or(8080);
            let req = modules::CreateWordPressRequest {
                name: name.clone(),
                description: opt(&c.description),
                source_type: "official".to_string(),
                version: "latest".to_string(),
                github_repo: None,
                github_branch: None,
                github_zip_url: None,
                db_driver: "mysql".to_string(),
                db_host: c.db_host.text.trim().to_string(),
                db_port: 3306,
                db_name,
                db_user: c.db_user.text.trim().to_string(),
                db_password: c.db_pass.text.to_string(),
                site_title: opt(&c.site_title).unwrap_or_else(|| name.clone()),
                site_url: format!("http://localhost:{port}"),
                admin_user: c.admin_user.text.trim().to_string(),
                admin_password: opt(&c.admin_pass),
                admin_email: c.admin_email.text.trim().to_string(),
                wp_path: None,
                port,
                host: "127.0.0.1".to_string(),
            };
            Box::pin(async move {
                let r = modules::create_wordpress_project(sink, req).await?;
                if r.success { Ok(()) } else { Err(r.error.unwrap_or(r.message)) }
            })
        }
        "nodejs" => Box::pin(modules::create_nodejs_project(
            sink,
            location,
            name,
            pm,
            NODE_FRAMEWORKS[c.template.min(3)].to_string(),
            c.entry.text.trim().to_string(),
            c.install_deps,
            opt(&c.description),
            Some("127.0.0.1".to_string()),
            port,
            None,
            false,
            None,
            None,
            Some("MIT".to_string()),
            run,
        )),
        "nextjs" => {
            let args = ["--js", "--app", "--no-tailwind", "--no-eslint", "--no-src-dir", "--import-alias", "@/*", "--yes"]
                .iter()
                .map(|a| a.to_string())
                .collect();
            Box::pin(modules::create_nextjs_project(sink, location, name, pm, args, None, port, Some("127.0.0.1".to_string()), None, run))
        }
        "react" => Box::pin(modules::create_react_project(sink, location, name, pm, REACT_TEMPLATES[c.template.min(1)].to_string(), vec![], run)),
        "vite" => Box::pin(modules::create_vite_project(sink, location, name, pm, VITE_TEMPLATES[c.template.min(4)].to_string(), c.install_deps, run)),
        "vue" => Box::pin(modules::create_vue_project(sink, location, name, pm, vec!["--default".to_string()], run)),
        _ => Box::pin(modules::create_static_project(
            sink,
            location,
            name,
            "index.html".to_string(),
            c.css,
            c.js,
            false,
            false,
            None,
            "127.0.0.1".to_string(),
            port.unwrap_or(5500),
            run,
        )),
    };

    s.create.running = true;
    s.create.done = false;
    s.create.error = None;
    s.create.log.clear();
    s.create.run_id = run_id;
    bridge::run(job, |s: &mut State, r| {
        s.create.running = false;
        match r {
            Ok(()) => {
                s.create.done = true;
                let m = crate::i18n::tr(s.lang, "new.created");
                s.notify(m, Tone::Ok);
                data::refresh_projects();
            }
            Err(e) => s.create.error = Some(e),
        }
    });
}
