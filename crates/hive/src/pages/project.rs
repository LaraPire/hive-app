use rune::{El, col, row, text};

use crate::app::{Page, State, go};
use crate::data;
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

fn info_row(ui: &Ui, label: &str, value: String) -> El {
    row()
        .w_full()
        .gap(12.0)
        .items_center()
        .child(text(label.to_string()).font(ui::LABEL).color(ui.p.muted).w(130.0).shrink())
        .child(text(value).font(ui::BODY).color(ui.p.text).grow(1.0).min_w(0.0))
}

pub fn view(ui: &Ui, s: &State, path: &str) -> El {
    let t = |k| ui.t(k);
    let Some(p) = s.project(path) else {
        return ui.page(
            t("proj.not_found"),
            None,
            vec![ui.button("back", t("c.back"), None, Kind::Secondary, |s, _| go(s, Page::Projects))],
            ui.empty(&icons::ALERT, t("proj.missing")),
        );
    };

    let server = s.server_for(path);
    let busy = s.is_busy(&format!("server:{path}"));
    let runnable = hive_core::service::is_runnable(&p.project_type);
    let (glyph, tone) = super::type_glyph(&p.project_type);
    let p_start = path.to_string();
    let p_stop = path.to_string();
    let p_restart = path.to_string();
    let p_folder = path.to_string();
    let p_delete = path.to_string();

    let mut actions = vec![ui.icon_button("back", t("c.back"), &icons::CHEVRON_LEFT, |s, _| go(s, Page::Projects))];
    if runnable {
        if server.is_some() {
            let url = server.map(|x| x.url.clone()).unwrap_or_default();
            actions.push(ui.button("open-browser", t("c.open_browser"), Some(&icons::EXTERNAL), Kind::Secondary, move |_, _| {
                data::open_external(&url)
            }));
            actions.push(ui.button("restart", t("c.restart"), Some(&icons::REFRESH), Kind::Secondary, move |s, _| {
                data::restart_server(s, &p_restart)
            }));
            actions.push(ui.button("stop", t("c.stop"), Some(&icons::STOP), Kind::Danger, move |s, _| {
                data::stop_server(s, &p_stop)
            }));
        } else {
            let label = if busy { t("c.working") } else { t("c.start") };
            actions.push(ui.button("start", label, Some(&icons::PLAY), Kind::Primary, move |s, _| {
                data::start_server(s, &p_start)
            }));
        }
    }

    let mut details = ui
        .card()
        .w_full()
        .child(ui.h2(t("proj.info")))
        .child(info_row(ui, t("c.type"), super::type_name(ui.lang, &p.project_type)))
        .child(info_row(ui, t("c.path"), ui.ltr(&p.path)));
    let mut add = |label: &str, v: Option<String>| {
        if let Some(v) = v.filter(|v| !v.is_empty()) {
            details = std::mem::replace(&mut details, col()).child(info_row(ui, label, if v.starts_with('\u{2066}') { v } else { ui.num(v) }));
        }
    };
    add(t("proj.created"), p.created_at.clone());
    add(t("proj.entry"), p.entry_point.clone());
    add(t("proj.pm"), p.package_manager.clone());
    add(t("new.php_version"), p.php_version.clone());
    add("Node", p.node_version.clone());
    add(t("c.host"), p.host.as_ref().map(|h| ui.ltr(h)));
    add(t("c.port"), p.port.map(|x| x.to_string()));
    if let Some(sv) = server {
        add(t("proj.pid"), Some(sv.pid.to_string()));
        add(t("c.url"), Some(ui.ltr(&sv.url)));
    }

    let mut log = col()
        .key("server-log")
        .w_full()
        .h(260.0)
        .padding(12.0)
        .radius(10.0)
        .fill(ui.p.log_bg)
        .scroll(rune::ScrollSpec::default());
    if s.detail_log.is_empty() {
        log = log.child(ui.small(t("proj.no_log")));
    }
    for line in s.detail_log.iter() {
        log = log.child(ui.mono(line.clone()));
    }
    let log_card = ui
        .card()
        .w_full()
        .child(row().w_full().items_center().child(ui.h2(t("proj.server_log")).grow(1.0)))
        .child(log);

    let danger = ui.card().w_full().child(
        row()
            .w_full()
            .items_center()
            .gap(12.0)
            .child(ui.muted(t("proj.delete_body")).grow(1.0))
            .child(ui.button("folder", t("c.open_folder"), Some(&icons::FOLDER), Kind::Secondary, move |_, _| {
                data::open_external(&p_folder)
            }))
            .child(ui.button("delete", t("c.delete"), Some(&icons::TRASH), Kind::Danger, move |s, _| {
                s.delete_files = false;
                s.confirm_delete = Some(p_delete.clone());
            })),
    );

    let header_badge = if runnable { ui.status_badge(server.is_some()) } else { ui.badge(t("c.none"), Tone::Neutral) };
    let mut body = col().w_full().gap(18.0).child(
        row()
            .w_full()
            .gap(12.0)
            .items_center()
            .child(ui.icon_tile(glyph, tone, 42.0))
            .child(ui.small(super::type_name(ui.lang, &p.project_type)))
            .child(header_badge),
    );
    body = body.child(details);
    if runnable {
        body = body.child(log_card);
    }
    body = body.child(danger);

    ui.page(&p.name, p.description.as_deref().filter(|d| !d.is_empty()), actions, body)
}
