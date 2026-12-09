use rune::{El, TextEdit, col, row, text};

use crate::app::State;
use crate::data;
use crate::i18n::Lang;
use crate::icons;
use crate::ui::{self, Kind, Tone, Ui};

pub struct OnboardState {
    pub folder: TextEdit,
}

impl OnboardState {
    pub fn new() -> Self {
        OnboardState { folder: TextEdit::new("") }
    }
}

fn folder(s: &mut State) -> &mut TextEdit {
    &mut s.onboard.folder
}

fn set_lang(s: &mut State, l: Lang) {
    s.lang = l;
    s.cfg.language = l.code().to_string();
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let langs: Vec<(Lang, String)> = Lang::ALL.iter().map(|l| (*l, l.native_name().to_string())).collect();
    let card = ui
        .card()
        .w(480.0)
        .padding(28.0)
        .gap(18.0)
        .child(row().w_full().center().child(ui.icon_tile(&icons::HIVE, Tone::Accent, 60.0)))
        .child(text(t("ob.welcome")).font(ui::H1).color(ui.p.text).align(rune::Align::Center))
        .child(ui.muted(t("ob.intro")).align(rune::Align::Center))
        .child(ui.field(t("ob.language"), ui.segmented("ob-lang", &langs, s.lang, set_lang)))
        .child(ui.field(
            t("ob.folder"),
            ui.input_ltr("ob-folder", &s.onboard.folder, &ui.ltr("~/Projects"), Some(&icons::FOLDER), folder),
        ))
        .child(ui.button("ob-start", t("ob.start"), Some(&icons::CHECK), Kind::Primary, |s, _| {
            let dir = s.onboard.folder.text.trim().to_string();
            if !dir.is_empty() {
                s.cfg.default_projects_path = dir;
            }
            s.cfg.onboarding_complete = true;
            s.onboarding = false;
            data::save_config(s);
            data::refresh_projects();
        }));
    col().w_full().h_full().center().child(card)
}
