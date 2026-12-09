use rune::{El, TextEdit, col, row, text};

use crate::app::{State, ThemeMode};
use crate::data;
use crate::i18n::Lang;
use crate::icons;
use crate::ui::{self, Ui};

pub struct SettingsState {
    pub projects_dir: TextEdit,
}

impl SettingsState {
    pub fn new() -> Self {
        SettingsState { projects_dir: TextEdit::new("") }
    }

    pub fn sync_from(&mut self, cfg: &hive_core::types::UserConfig) {
        self.projects_dir = TextEdit::new(cfg.default_projects_path.clone());
    }
}

pub fn open(s: &mut State) {
    let cfg = s.cfg.clone();
    s.settings.sync_from(&cfg);
}

fn projects_dir(s: &mut State) -> &mut TextEdit {
    &mut s.settings.projects_dir
}

fn set_lang(s: &mut State, l: Lang) {
    s.lang = l;
    s.cfg.language = l.code().to_string();
    data::save_config(s);
}

fn set_theme(s: &mut State, m: ThemeMode) {
    s.theme = m;
    s.cfg.theme = m.code().to_string();
    data::save_config(s);
}

fn row_setting(ui: &Ui, title: &str, hint: Option<&str>, control: El) -> El {
    row()
        .w_full()
        .gap(16.0)
        .items_center()
        .child(
            col()
                .grow(1.0)
                .gap(2.0)
                .child(text(title.to_string()).font(ui::H3).color(ui.p.text))
                .children(hint.map(|h| ui.small(h.to_string()))),
        )
        .child(control)
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let langs: Vec<(Lang, String)> = Lang::ALL.iter().map(|l| (*l, l.native_name().to_string())).collect();
    let themes = vec![
        (ThemeMode::Dark, t("st.theme_dark").to_string()),
        (ThemeMode::Light, t("st.theme_light").to_string()),
        (ThemeMode::System, t("st.theme_system").to_string()),
    ];

    let appearance = ui
        .card()
        .w_full()
        .gap(16.0)
        .child(ui.h2(t("st.appearance")))
        .child(row_setting(ui, t("st.language"), None, ui.segmented("st-lang", &langs, s.lang, set_lang)))
        .child(ui.divider())
        .child(row_setting(ui, t("st.theme"), None, ui.segmented("st-theme", &themes, s.theme, set_theme)));

    let workspace = ui
        .card()
        .w_full()
        .gap(14.0)
        .child(ui.h2(t("st.workspace")))
        .child(ui.field(
            t("st.projects_dir"),
            row()
                .w_full()
                .gap(8.0)
                .child(ui.input_ltr("st-dir", &s.settings.projects_dir, &ui.ltr("~/Projects"), Some(&icons::FOLDER), projects_dir).grow(1.0))
                .child(ui.button("st-dir-save", t("c.save"), Some(&icons::CHECK), crate::ui::Kind::Secondary, |s, _| {
                    s.cfg.default_projects_path = s.settings.projects_dir.text.trim().to_string();
                    data::save_config(s);
                    let m = crate::i18n::tr(s.lang, "st.saved");
                    s.notify(m, crate::ui::Tone::Ok);
                })),
        ))
        .child(row_setting(ui, t("st.data_dir"), None, ui.small(ui.ltr(hive_core::modules::common::path::hive_projects_dir().to_string_lossy()))));

    let behavior = ui
        .card()
        .w_full()
        .gap(16.0)
        .child(ui.h2(t("st.behavior")))
        .child(row_setting(
            ui,
            t("st.autostart"),
            None,
            ui.toggle("st-autostart", s.cfg.start_last_projects, |s, _| {
                s.cfg.start_last_projects = !s.cfg.start_last_projects;
                data::save_config(s);
            }),
        ));

    let about = ui
        .card()
        .w_full()
        .child(ui.h2(t("st.about")))
        .child(ui.muted(t("st.about_text")))
        .child(ui.small(format!("Hive v{}", env!("CARGO_PKG_VERSION"))));

    ui.page(t("st.title"), None, vec![], col().w_full().gap(16.0).child(appearance).child(workspace).child(behavior).child(about))
}
