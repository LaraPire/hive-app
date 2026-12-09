use hive_core::events::EventSink;
use hive_core::modules;
use rune::{El, col, row, text};

use crate::app::State;
use crate::bridge;
use crate::data;
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

fn session_row(ui: &Ui, s: &modules::TunnelSession, live: bool) -> El {
    let url = s.public_url.clone();
    let id = s.id;
    let mut text_col = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(2.0)
        .child(text(s.project_name.clone()).font(ui::H3).color(ui.p.text))
        .child(ui.small(ui.ltr(&s.local_url)));
    if let Some(u) = &s.public_url {
        text_col = text_col.child(text(u.clone()).font(ui::MONO).color(ui.p.accent));
    } else if let Some(e) = &s.error {
        text_col = text_col.child(text(e.clone()).font(ui::SMALL).color(ui.p.danger));
    }
    let mut r = row()
        .w_full()
        .gap(12.0)
        .px(14.0)
        .py(12.0)
        .items_center()
        .child(ui.icon_tile(&icons::LINK, if live { Tone::Ok } else { Tone::Neutral }, 38.0))
        .child(text_col);
    if live {
        if let Some(u) = url {
            let u2 = u.clone();
            r = r
                .child(ui.icon_button(format!("tn-open-{id}"), ui.t("c.open_browser"), &icons::EXTERNAL, move |_, _| data::open_external(&u)))
                .child(ui.icon_button(format!("tn-copy-{id}"), ui.t("c.copy"), &icons::COPY, move |s, tx| {
                    tx.copy(u2.clone());
                    let m = crate::i18n::tr(s.lang, "c.copied");
                    s.notify(m, Tone::Ok);
                }));
        }
        r = r.child(ui.icon_button(format!("tn-stop-{id}"), ui.t("c.stop"), &icons::STOP, move |_, _| {
            bridge::run(async move { modules::stop_tunnel(id).await }, |s: &mut State, r| {
                if let Err(e) = r {
                    s.notify(e, Tone::Danger);
                }
                data::refresh_tunnels();
            });
        }));
    } else {
        r = r.child(ui.badge(s.status.clone(), Tone::Neutral));
    }
    r
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let cf = s.env.cloudflared.as_ref();
    let installed = cf.is_some_and(|c| c.installed);

    let mut body = col().w_full().gap(18.0);

    let mut status = ui.card().w_full().child(
        row()
            .w_full()
            .gap(12.0)
            .items_center()
            .child(ui.icon_tile(&icons::CLOUD, if installed { Tone::Ok } else { Tone::Warn }, 40.0))
            .child(
                col()
                    .grow(1.0)
                    .gap(2.0)
                    .child(ui.h2(t("tn.cloudflared")))
                    .child(ui.small(if installed {
                        ui.num(cf.and_then(|c| c.version.clone()).unwrap_or_default())
                    } else {
                        t("tn.cf_missing").to_string()
                    })),
            )
            .children((!installed).then(|| {
                ui.button(
                    "tn-install",
                    if s.tunnel.installing { t("c.working") } else { t("tn.cf_install") },
                    Some(&icons::DOWNLOAD),
                    Kind::Primary,
                    |s, _| {
                        if s.tunnel.installing {
                            return;
                        }
                        s.tunnel.installing = true;
                        bridge::run(
                            async { modules::install_cloudflared(EventSink::new()).await },
                            |s: &mut State, r| {
                                s.tunnel.installing = false;
                                match r {
                                    Ok(info) => s.env.cloudflared = Some(info),
                                    Err(e) => s.notify(e, Tone::Danger),
                                }
                            },
                        );
                    },
                )
            })),
    );
    if installed {
        status = status.child(ui.small(t("tn.subtitle")));
    }
    body = body.child(status);

    // Running projects that can be exposed.
    if installed {
        let mut start = ui.card().w_full().gap(6.0).child(ui.h2(t("tn.start"))).child(ui.small(t("tn.pick_project")));
        let live: Vec<_> = s.servers.iter().filter(|x| x.is_running).collect();
        if live.is_empty() {
            start = start.child(ui.muted(t("tn.no_running")));
        }
        for srv in live {
            let has = s.tunnel.active.iter().any(|a| a.project_path == srv.project_path);
            let (url, name, path) = (srv.url.clone(), srv.project_name.clone(), srv.project_path.clone());
            let key = format!("tunnel:{}", srv.project_path);
            let busy = s.is_busy(&key);
            start = start.child(
                row()
                    .w_full()
                    .gap(10.0)
                    .items_center()
                    .py(6.0)
                    .child(ui.dot(Tone::Ok))
                    .child(text(srv.project_name.clone()).font(ui::LABEL).color(ui.p.text).grow(1.0))
                    .child(ui.small(ui.ltr(&srv.url)))
                    .child(ui.button(
                        format!("tn-start-{}", srv.project_path),
                        if busy { t("tn.starting") } else { t("tn.start") },
                        Some(&icons::PLAY),
                        if has { Kind::Secondary } else { Kind::Primary },
                        move |s, _| {
                            if !s.busy.insert(key.clone()) {
                                return;
                            }
                            let (url, name, path, key) = (url.clone(), name.clone(), path.clone(), key.clone());
                            bridge::run(
                                async move { modules::start_quick_tunnel(EventSink::new(), url, name, path).await },
                                move |s: &mut State, r| {
                                    s.busy.remove(&key);
                                    if let Err(e) = r {
                                        s.notify(e, Tone::Danger);
                                    }
                                    data::refresh_tunnels();
                                },
                            );
                        },
                    )),
            );
        }
        body = body.child(start);
    }

    let mut active = ui.card().w_full().padding(8.0).child(
        row().w_full().px(8.0).py(6.0).items_center().child(ui.h2(t("tn.active")).grow(1.0)).children(
            (!s.tunnel.active.is_empty()).then(|| {
                ui.button("tn-stop-all", t("tn.stop_all"), Some(&icons::STOP), Kind::Danger, |_, _| {
                    bridge::run(async { modules::stop_all_tunnels().await }, |_: &mut State, _| data::refresh_tunnels());
                })
            }),
        ),
    );
    if s.tunnel.active.is_empty() {
        active = active.child(ui.empty(&icons::LINK, t("tn.none_active")));
    }
    for a in &s.tunnel.active {
        active = active.child(session_row(ui, a, true));
    }
    body = body.child(active);

    let past: Vec<_> = s.tunnel.history.iter().filter(|h| !s.tunnel.active.iter().any(|a| a.id == h.id)).collect();
    if !past.is_empty() {
        let mut hist = ui.card().w_full().padding(8.0).child(row().px(8.0).py(6.0).child(ui.h2(t("tn.history"))));
        for h in past.into_iter().take(8) {
            hist = hist.child(session_row(ui, h, false));
        }
        body = body.child(hist);
    }

    ui.page(
        t("tn.title"),
        Some(t("tn.subtitle")),
        vec![ui.icon_button("tn-refresh", t("c.refresh"), &icons::REFRESH, |_, _| {
            data::refresh_tunnels();
            data::refresh_environment();
        })],
        body,
    )
}
