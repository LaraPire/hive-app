use rune::{El, col, row, text};

use crate::app::{Page, State, go};
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

fn stat(ui: &Ui, glyph: &'static rune::Icon, tone: Tone, value: usize, label: &str) -> El {
    ui.card()
        .grow(1.0)
        .w(0.0)
        .gap(10.0)
        .child(ui.icon_tile(glyph, tone, 36.0))
        .child(text(ui.num(value.to_string())).font(ui::STAT).color(ui.p.text))
        .child(ui.small(label.to_string()))
}

fn env_row(ui: &Ui, name: &str, ok: bool, detail: String) -> El {
    row()
        .w_full()
        .gap(10.0)
        .items_center()
        .child(ui.dot(if ok { Tone::Ok } else { Tone::Neutral }))
        .child(text(name.to_string()).font(ui::LABEL).color(ui.p.text).grow(1.0))
        .child(ui.small(detail))
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let running = s.servers.iter().filter(|x| x.is_running).count();
    let containers = s.docker.containers.iter().filter(|c| c.state == "running").count();

    let stats = row()
        .w_full()
        .gap(14.0)
        .child(stat(ui, &icons::FOLDER, Tone::Accent, s.projects.len(), t("dash.projects")))
        .child(stat(ui, &icons::ACTIVITY, Tone::Ok, running, t("dash.servers")))
        .child(stat(ui, &icons::BOX, Tone::Info, containers, t("dash.containers")))
        .child(stat(ui, &icons::LINK, Tone::Warn, s.tunnel.active.len(), t("dash.tunnels")));

    let mut recent = col().w_full().gap(2.0);
    if s.projects.is_empty() {
        recent = recent.child(ui.empty(&icons::FOLDER, if s.projects_loaded { t("dash.no_projects") } else { t("c.loading") }));
        if s.projects_loaded {
            recent = recent.child(
                row().w_full().center().child(ui.button(
                    "dash-create",
                    t("dash.create_first"),
                    Some(&icons::PLUS),
                    Kind::Primary,
                    |s, _| go(s, Page::NewProject),
                )),
            );
        }
    } else {
        for p in s.projects.iter().take(6) {
            recent = recent.child(super::project_row(ui, s, p));
        }
    }

    let projects_card = ui
        .card()
        .grow(2.0)
        .w(0.0)
        .child(
            row()
                .w_full()
                .items_center()
                .child(ui.h2(t("dash.recent")).grow(1.0))
                .child(ui.button("dash-all", t("dash.view_all"), None, Kind::Ghost, |s, _| go(s, Page::Projects))),
        )
        .child(recent);

    let e = &s.env;
    let php = e.php.as_ref().filter(|r| r.found);
    let node = e.node.as_ref().filter(|r| r.found);
    let docker = e.docker.as_ref().filter(|d| d.installed);
    let cf = e.cloudflared.as_ref().filter(|c| c.installed);
    let ver = |v: Option<&String>| ui.num(v.cloned().unwrap_or_default());
    let env_card = ui
        .card()
        .grow(1.0)
        .w(0.0)
        .child(ui.h2(t("dash.environment")))
        .child(env_row(ui, "PHP", php.is_some(), php.map(|r| ver(r.version.as_ref())).unwrap_or_else(|| t("rt.not_found").into())))
        .child(env_row(ui, "Node.js", node.is_some(), node.map(|r| ver(r.version.as_ref())).unwrap_or_else(|| t("rt.not_found").into())))
        .child(env_row(ui, "Docker", docker.is_some(), docker.map(|d| ver(d.version.as_ref())).unwrap_or_else(|| t("c.not_installed").into())))
        .child(env_row(ui, "cloudflared", cf.is_some(), cf.map(|c| ver(c.version.as_ref())).unwrap_or_else(|| t("c.not_installed").into())));

    let mut now = ui.card().w_full().child(ui.h2(t("dash.running_now")));
    if running == 0 {
        now = now.child(ui.muted(t("dash.nothing_running")));
    } else {
        for srv in s.servers.iter().filter(|x| x.is_running) {
            let url = srv.url.clone();
            let path = srv.project_path.clone();
            now = now.child(
                row()
                    .w_full()
                    .gap(10.0)
                    .items_center()
                    .child(ui.dot(Tone::Ok))
                    .child(
                        col()
                            .grow(1.0)
                            .child(text(srv.project_name.clone()).font(ui::H3).color(ui.p.text))
                            .child(ui.small(ui.ltr(&srv.url))),
                    )
                    .child(ui.icon_button(format!("dash-open-{path}"), t("c.open_browser"), &icons::EXTERNAL, move |_, _| {
                        crate::data::open_external(&url)
                    }))
                    .child(ui.icon_button(format!("dash-stop-{}", srv.project_path), t("c.stop"), &icons::STOP, move |s, _| {
                        crate::data::stop_server(s, &path)
                    })),
            );
        }
    }

    ui.page(
        t("dash.welcome"),
        Some(t("dash.subtitle")),
        vec![ui.button("dash-new", t("proj.new"), Some(&icons::PLUS), Kind::Primary, |s, _| go(s, Page::NewProject))],
        col()
            .w_full()
            .gap(18.0)
            .child(stats)
            .child(row().w_full().gap(14.0).items_start().child(projects_card).child(env_card))
            .child(now),
    )
}
