use rune::{El, col, row, text};

use crate::app::State;
use crate::icons;
use crate::ui::{self, Tone, Ui};

fn runtime_card(
    ui: &Ui,
    glyph: &'static rune::Icon,
    name: &str,
    found: bool,
    is_hive: bool,
    version: Option<&String>,
    path: Option<&String>,
) -> El {
    let t = |k| ui.t(k);
    let mut c = ui
        .card()
        .w_full()
        .child(
            row()
                .w_full()
                .gap(12.0)
                .items_center()
                .child(ui.icon_tile(glyph, if found { Tone::Ok } else { Tone::Neutral }, 40.0))
                .child(ui.h2(name.to_string()).grow(1.0))
                .children((found && is_hive).then(|| ui.badge(t("rt.hive_managed"), Tone::Accent)))
                .child(ui.badge(if found { t("c.installed") } else { t("rt.not_found") }, if found { Tone::Ok } else { Tone::Neutral })),
        );
    if found {
        if let Some(v) = version.filter(|v| v.as_str() != "hive") {
            c = c.child(info(ui, t("c.version"), ui.num(v.clone())));
        }
        if let Some(p) = path {
            c = c.child(info(ui, t("c.path"), ui.ltr(p)));
        }
    }
    c
}

fn info(ui: &Ui, label: &str, value: String) -> El {
    row()
        .w_full()
        .gap(12.0)
        .child(text(label.to_string()).font(ui::LABEL).color(ui.p.muted).w(90.0).shrink())
        .child(text(value).font(ui::MONO).color(ui.p.text).grow(1.0).min_w(0.0))
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let e = &s.env;
    let mut body = col().w_full().gap(14.0);
    if !e.loaded {
        body = body.child(ui.muted(t("c.loading")));
    }
    let php = e.php.as_ref();
    let node = e.node.as_ref();
    body = body
        .child(runtime_card(ui, &icons::CODE, t("rt.php"), php.is_some_and(|r| r.found), php.is_some_and(|r| r.is_hive), php.and_then(|r| r.version.as_ref()), php.and_then(|r| r.path.as_ref())))
        .child(runtime_card(ui, &icons::PACKAGE, t("rt.node"), node.is_some_and(|r| r.found), node.is_some_and(|r| r.is_hive), node.and_then(|r| r.version.as_ref()), node.and_then(|r| r.path.as_ref())));
    ui.page(
        t("rt.title"),
        Some(t("rt.subtitle")),
        vec![ui.icon_button("rt-refresh", t("c.refresh"), &icons::REFRESH, |_, _| crate::data::refresh_environment())],
        body,
    )
}
