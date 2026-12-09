//! One module per screen.

pub mod create;
pub mod dashboard;
pub mod docker;
pub mod onboarding;
pub mod project;
pub mod projects;
pub mod runtimes;
pub mod settings;
pub mod tunnel;

use rune::El;

use crate::app::{Page, State, go};
use crate::i18n::tr;
use crate::icons;
use crate::ui::{self, Tone, Ui};
use hive_core::core::ProjectInfo;

/// The icon and tone that identify a project type.
pub fn type_glyph(kind: &str) -> (&'static rune::Icon, Tone) {
    match kind {
        "laravel" => (&icons::ZAP, Tone::Danger),
        "php" => (&icons::CODE, Tone::Info),
        "wordpress" => (&icons::WORDPRESS, Tone::Info),
        "nodejs" => (&icons::PACKAGE, Tone::Ok),
        "nextjs" => (&icons::LAYOUT, Tone::Neutral),
        "react" => (&icons::SPARK, Tone::Info),
        "vite" => (&icons::ZAP, Tone::Warn),
        "vue" => (&icons::LAYOUT, Tone::Ok),
        "static" => (&icons::GLOBE, Tone::Accent),
        _ => (&icons::FOLDER, Tone::Neutral),
    }
}

/// The translated name of a project type.
pub fn type_name(lang: crate::i18n::Lang, kind: &str) -> String {
    let key = match kind {
        "laravel" => "type.laravel",
        "php" => "type.php",
        "wordpress" => "type.wordpress",
        "nodejs" => "type.nodejs",
        "nextjs" => "type.nextjs",
        "react" => "type.react",
        "vite" => "type.vite",
        "vue" => "type.vue",
        "static" => "type.static",
        _ => "type.unknown",
    };
    tr(lang, key).to_string()
}

/// A clickable row for one project, used by the dashboard and the project list.
pub fn project_row(ui: &Ui, s: &State, p: &ProjectInfo) -> El {
    let (glyph, tone) = type_glyph(&p.project_type);
    let running = s.server_for(&p.path);
    let path = p.path.clone();
    rune::row()
        .key(format!("proj-{}", p.path))
        .role("button")
        .label(p.name.clone())
        .w_full()
        .gap(14.0)
        .px(14.0)
        .py(12.0)
        .items_center()
        .radius(10.0)
        .hover(ui.p.hover)
        .focusable(true)
        .on_press(move |s: &mut State| go(s, Page::Project(path.clone())))
        .child(ui.icon_tile(glyph, tone, 38.0))
        .child(
            rune::col()
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(rune::text(p.name.clone()).font(ui::H3).color(ui.p.text))
                .child(ui.small(format!("{} · {}", type_name(ui.lang, &p.project_type), ui.ltr(&p.path)))),
        )
        .children(running.map(|r| ui.badge(ui.ltr(format!(":{}", r.port)), Tone::Ok)))
        .child(ui.status_badge(running.is_some()))
}
