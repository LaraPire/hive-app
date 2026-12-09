use rune::{El, col, row, text};

use crate::app::State;
use crate::data;
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let info = s.env.docker.as_ref();
    let actions = vec![
        ui.button(
            "dk-all",
            t("dk.show_all"),
            None,
            if s.docker.show_all { Kind::Primary } else { Kind::Secondary },
            |s, _| {
                s.docker.show_all = !s.docker.show_all;
                data::refresh_docker(s);
            },
        ),
        ui.icon_button("dk-refresh", t("c.refresh"), &icons::REFRESH, |s, _| data::refresh_docker(s)),
    ];

    let body: El = match info {
        Some(d) if !d.installed => ui
            .card()
            .w_full()
            .child(ui.empty(&icons::BOX, t("dk.not_installed")))
            .child(row().w_full().center().child(ui.button("dk-install", t("dk.install_url"), Some(&icons::EXTERNAL), Kind::Primary, |_, _| {
                data::open_external(&hive_core::modules::get_docker_install_url())
            }))),
        Some(d) if !d.daemon_running => ui.card().w_full().child(ui.empty(&icons::ALERT, t("dk.daemon_off"))),
        _ => {
            let mut list = col().w_full().gap(2.0);
            if s.docker.loading && s.docker.containers.is_empty() {
                list = list.child(ui.muted(t("c.loading")));
            } else if s.docker.containers.is_empty() {
                list = list.child(ui.empty(&icons::BOX, t("dk.no_containers")));
            }
            for c in &s.docker.containers {
                let running = c.state == "running";
                let ports = c
                    .ports
                    .iter()
                    .map(|p| format!("{}→{}", p.host_port, p.container_port))
                    .collect::<Vec<_>>()
                    .join("  ");
                let name = c.name.clone();
                let name2 = c.name.clone();
                list = list.child(
                    row()
                        .w_full()
                        .gap(14.0)
                        .px(14.0)
                        .py(12.0)
                        .items_center()
                        .child(ui.icon_tile(&icons::BOX, if running { Tone::Ok } else { Tone::Neutral }, 38.0))
                        .child(
                            col()
                                .grow(1.0)
                                .min_w(0.0)
                                .gap(2.0)
                                .child(text(c.name.clone()).font(ui::H3).color(ui.p.text))
                                .child(ui.small(format!("{} · {}", c.image, ui.num(&c.status))))
                                .children((!ports.is_empty()).then(|| ui.small(ui.ltr(ports)))),
                        )
                        .child(ui.status_badge(running))
                        .child(if running {
                            ui.icon_button(format!("dk-stop-{name}"), t("c.stop"), &icons::STOP, move |s, _| {
                                let n = name.clone();
                                s.docker.loading = true;
                                crate::bridge::run(
                                    async move { hive_core::modules::stop_docker_container(n).await.map(|_| ()) },
                                    |s: &mut State, r| {
                                        if let Err(e) = r {
                                            s.notify(e, Tone::Danger);
                                        }
                                        data::refresh_docker(s);
                                    },
                                );
                            })
                        } else {
                            ui.icon_button(format!("dk-start-{name2}"), t("c.start"), &icons::PLAY, move |s, _| {
                                let n = name2.clone();
                                s.docker.loading = true;
                                crate::bridge::run(
                                    async move { hive_core::modules::start_docker_container(n).await.map(|_| ()) },
                                    |s: &mut State, r| {
                                        if let Err(e) = r {
                                            s.notify(e, Tone::Danger);
                                        }
                                        data::refresh_docker(s);
                                    },
                                );
                            })
                        }),
                );
            }
            let mut card = ui.card().w_full().padding(8.0).child(list);
            if let Some(e) = &s.docker.error {
                card = card.child(text(e.clone()).font(ui::SMALL).color(ui.p.danger));
            }
            card
        }
    };

    let mut sub = String::new();
    if let Some(d) = info.filter(|d| d.installed) {
        sub = format!("Docker {}", ui.num(d.version.clone().unwrap_or_default()));
        if d.compose_available {
            sub.push_str(&format!(" · {} {}", t("dk.compose"), ui.num(d.compose_version.clone().unwrap_or_default())));
        }
    }
    ui.page(t("dk.title"), Some(if sub.is_empty() { t("dk.subtitle") } else { sub.as_str() }), actions, body)
}
