use rune::{El, TextEdit, col, row, text};

use crate::app::{Page, State, go};
use crate::icons;
use crate::ui::{Kind, Tone, Ui};

fn filter_field(s: &mut State) -> &mut TextEdit {
    &mut s.filter
}

pub fn view(ui: &Ui, s: &State) -> El {
    let t = |k| ui.t(k);
    let needle = s.filter.text.to_lowercase();
    let shown: Vec<_> = s
        .projects
        .iter()
        .filter(|p| needle.is_empty() || p.name.to_lowercase().contains(&needle) || p.project_type.contains(&needle))
        .collect();

    let mut list = col().w_full().gap(2.0);
    if shown.is_empty() {
        list = list.child(ui.empty(&icons::FOLDER, if s.projects_loaded { t("proj.empty") } else { t("c.loading") }));
    }
    for p in shown {
        list = list.child(super::project_row(ui, s, p));
    }

    ui.page(
        t("proj.title"),
        None,
        vec![
            ui.icon_button("proj-refresh", t("c.refresh"), &icons::REFRESH, |_, _| crate::data::refresh_projects()),
            ui.button("proj-new", t("proj.new"), Some(&icons::PLUS), Kind::Primary, |s, _| go(s, Page::NewProject)),
        ],
        col()
            .w_full()
            .gap(14.0)
            .child(row().w_full().child(ui.input("proj-filter", &s.filter, t("proj.search"), Some(&icons::SEARCH), filter_field)))
            .child(ui.card().w_full().padding(8.0).child(list)),
    )
}

/// The "delete this project?" confirmation, shown above everything else.
pub fn delete_dialog(ui: &Ui, s: &State) -> Option<El> {
    let path = s.confirm_delete.clone()?;
    let name = s.project(&path).map(|p| p.name.clone()).unwrap_or_default();
    let t = |k| ui.t(k);
    let confirm_path = path.clone();
    let files = s.delete_files;

    let panel = col()
        .key("delete-dialog")
        .w(420.0)
        .padding(22.0)
        .gap(14.0)
        .radius(14.0)
        .fill(ui.p.surface)
        .border(1.0, ui.p.border)
        .child(
            row()
                .gap(12.0)
                .items_center()
                .child(ui.icon_tile(&icons::TRASH, Tone::Danger, 38.0))
                .child(ui.h2(format!("{} {}", t("proj.delete_title"), ui.ltr(&name)))),
        )
        .child(ui.muted(t("proj.delete_body")))
        .child(
            row()
                .w_full()
                .gap(10.0)
                .items_center()
                .child(ui.toggle("delete-files", files, |s, _| s.delete_files = !s.delete_files))
                .child(text(t("proj.delete_files")).font(crate::ui::LABEL).color(ui.p.text).grow(1.0)),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .justify_end()
                .child(ui.button("delete-cancel", t("c.cancel"), None, Kind::Secondary, |s, _| s.confirm_delete = None))
                .child(ui.button("delete-ok", t("c.delete"), Some(&icons::TRASH), Kind::Danger, move |s, _| {
                    s.confirm_delete = None;
                    let remove_files = s.delete_files;
                    crate::data::delete_project(s, &confirm_path, remove_files);
                })),
        );

    Some(
        row()
            .key("scrim")
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .center()
            .fill(ui.p.scrim)
            .on_press(|s: &mut State| s.confirm_delete = None)
            .child(panel),
    )
}
