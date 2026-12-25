//! The shows of a device whose files the operator does not see (N5, N6).

use std::path::{Path, PathBuf};

use egui::{RichText, Ui};
use fl_link::ToEngine;
use fl_store::Shelved;

use super::screen::{Page, Request, Screen};
use super::{theme, widgets};

#[derive(Default)]
pub(super) struct Shelf {
    shows: Vec<Shelved>,
    /// The file of the one that is open.
    open: Option<PathBuf>,
    /// The one that is about to be deleted.
    leaving: Option<PathBuf>,
}

impl Screen {
    /// The shows were read: they are seen.
    pub fn set_shows(&mut self, shows: Vec<Shelved>, open: Option<PathBuf>) {
        self.shows = Shelf {
            shows,
            open,
            leaving: None,
        };
        self.page = Page::Shows;
    }

    pub(super) fn shows_page(&mut self, ui: &mut Ui) {
        self.page_title(ui, &self.tr.t("shows-title"));
        let mut asked = None;
        self.when_open(ui, |s, ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(s.tr.t("menu-new")).clicked() {
                    s.new_show();
                    s.page = Page::List;
                }
                if ui.button(s.tr.t("shows-bring")).clicked() {
                    s.ask(Request::BringShow);
                }
            });
            widgets::note(ui, &s.tr.t("shows-bring-more"));
            for show in &s.shows.shows {
                ui.push_id(&show.path, |ui| {
                    ui.separator();
                    s.shelved(ui, show, &mut asked);
                });
            }
        });
        match asked {
            Some(Asked::Open(path)) => {
                self.ask(Request::Engine(ToEngine::Open(path)));
                self.page = Page::List;
            }
            Some(Asked::Leave(path)) => self.shows.leaving = path,
            Some(Asked::Delete(path)) => self.ask(Request::DeleteShow(path)),
            None => {}
        }
    }

    fn shelved(&self, ui: &mut Ui, show: &Shelved, asked: &mut Option<Asked>) {
        let name = match show.name.as_str() {
            "" => self.tr.t("show-unnamed"),
            name => name.to_owned(),
        };
        let title = RichText::new(&name).font(theme::semibold(16.0));
        ui.add(egui::Label::new(title).truncate());
        let is_open = self.shows.open.as_deref() == Some(Path::new(&show.path));
        let when = when(show.changed);
        widgets::note(
            ui,
            &match is_open {
                true => format!("{when} · {}", self.tr.t("shows-open-now")),
                false => when,
            },
        );
        if is_open {
            return;
        }
        let path = || show.path.clone();
        let button = |ui: &mut Ui, key: &str, says: &str| {
            let button = ui.button(self.tr.t(key));
            let says = self.tr.ta(says, &[("show", &name)]);
            super::controls::named(&button, &says);
            button.clicked()
        };
        ui.horizontal_wrapped(|ui| {
            if self.shows.leaving.as_ref() == Some(&show.path) {
                ui.colored_label(theme::AMBER_TEXT, self.tr.t("shows-delete-sure"));
                if button(ui, "shows-delete", "shows-delete-show") {
                    *asked = Some(Asked::Delete(path()));
                }
                if ui.button(self.tr.t("closing-cancel")).clicked() {
                    *asked = Some(Asked::Leave(None));
                }
                return;
            }
            if button(ui, "shows-open", "shows-open-show") {
                *asked = Some(Asked::Open(path()));
            }
            if button(ui, "shows-delete", "shows-delete-show") {
                *asked = Some(Asked::Leave(Some(path())));
            }
        });
    }
}

enum Asked {
    Open(PathBuf),
    /// Whether to delete it is asked, or not any more.
    Leave(Option<PathBuf>),
    Delete(PathBuf),
}

fn when(time: std::time::SystemTime) -> String {
    let at = jiff::Timestamp::try_from(time).unwrap_or_default();
    let at = at.to_zoned_datetime(jiff::tz::TimeZone::system());
    at.strftime("%Y-%m-%d %H:%M").to_string()
}
