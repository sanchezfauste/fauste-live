//! The pages of the panel (R80, R81).

use egui::{RichText, Ui};
use egui_phosphor::regular as icon;
use fl_model::{Button, CueId, Edit};

use super::screen::{Field, Screen, Selected};
use super::{theme, widgets};

#[derive(Default)]
pub(super) struct Pages {
    /// The name of the one that is seen, if it is still there.
    seen: String,
    /// One that has no buttons yet.
    made: Option<String>,
    renaming: bool,
    /// The button whose details are open, so that its page is shown once.
    followed: Option<CueId>,
}

impl Pages {
    /// Brings a page into view.
    pub fn see(&mut self, page: &str) {
        page.clone_into(&mut self.seen);
        self.renaming = false;
    }
}

impl Screen {
    /// Those of the show, and the one that was just made.
    fn all_pages(&self) -> Vec<String> {
        let pages = self.view.show.pages().into_iter();
        let mut pages: Vec<String> = pages.map(str::to_owned).collect();
        let made = self.pages.made.iter();
        pages.extend(
            made.filter(|made| !self.view.show.pages().contains(&made.as_str()))
                .cloned(),
        );
        pages
    }

    /// The name of the page that is seen. It may be gone, by an edit or an undo.
    pub(super) fn page_seen(&self) -> String {
        let pages = self.all_pages();
        if pages.contains(&self.pages.seen) {
            return self.pages.seen.clone();
        }
        pages.into_iter().next().unwrap_or_default()
    }

    /// There is a page to go to, and it would be seen.
    pub(super) fn turns_pages(&self) -> bool {
        self.panel_is_open() && self.all_pages().len() > 1
    }

    /// Goes on by so many pages. After the last one comes the first.
    pub(super) fn turn_page(&mut self, by: isize) {
        let (pages, seen) = (self.all_pages(), self.page_seen());
        let at = pages.iter().position(|page| *page == seen).unwrap_or(0);
        let to = (at as isize + by).rem_euclid(pages.len().max(1) as isize);
        if let Some(page) = pages.get(to as usize) {
            self.pages.see(page);
        }
    }

    /// Those of its buttons, in one step of undo. What sounds stays (R15).
    fn remove_page(&mut self, page: &str) {
        let on_it = self.view.show.panel.iter().filter(|b| b.page == page);
        let cues: Vec<CueId> = on_it.map(|button| button.cue.id).collect();
        if self.pages.made.as_deref() == Some(page) {
            self.pages.made = None;
        }
        if !cues.is_empty() {
            self.edit(Edit::RemoveCues(cues));
        }
        self.pages.renaming = false;
    }

    pub(super) fn is_on_page(&self, button: &Button) -> bool {
        button.page == self.page_seen()
    }

    fn page_name(&self, page: &str) -> String {
        match page {
            "" => self.tr.ta("page-named", &[("n", "1")]),
            page => page.to_owned(),
        }
    }

    pub(super) fn new_page(&mut self) {
        let pages = self.all_pages();
        let name = |n: usize| self.tr.ta("page-named", &[("n", &n.to_string())]);
        // There is one for each page and one more, so one of them is free.
        let first = pages.len().max(1) + 1;
        let mut names = (first..=first + pages.len()).map(name);
        let Some(name) = names.find(|name| !pages.contains(name)) else {
            return;
        };
        self.pages.seen.clone_from(&name);
        self.pages.made = Some(name);
        self.pages.renaming = false;
    }

    /// The name was typed. One that is of another page is not taken.
    pub(super) fn rename_page(&mut self, from: String, to: &str) {
        let to = to.trim().to_owned();
        self.pages.renaming = false;
        if to.is_empty() || self.all_pages().contains(&to) {
            return;
        }
        if self.pages.seen == from || self.page_seen() == from {
            self.pages.seen.clone_from(&to);
        }
        if self.pages.made.as_ref() == Some(&from) {
            self.pages.made = Some(to.clone());
        }
        if self.view.show.pages().contains(&from.as_str()) {
            self.edit(Edit::RenamePage { from, to });
        }
    }

    /// Their names, always, with what makes another one (U54).
    pub(super) fn page_tabs(&mut self, ui: &mut Ui) {
        // Once it has buttons it is as the others, and goes with the last one.
        let made = self.pages.made.as_deref();
        if made.is_some_and(|made| self.view.show.pages().contains(&made)) {
            self.pages.made = None;
        }
        let chosen = match self.selected {
            Some(Selected::Cue(cue)) => self.view.show.button(cue),
            _ => None,
        };
        let page = chosen.map(|button| button.page.clone());
        let chosen = chosen.map(|button| button.cue.id);
        if self.pages.followed != chosen {
            self.pages.followed = chosen;
            if let Some(page) = page {
                self.pages.seen = page;
            }
        }
        let pages = self.all_pages();
        let seen = self.page_seen();
        ui.horizontal_wrapped(|ui| {
            for page in &pages {
                let mut buttons = self.view.show.panel.iter().filter(|b| b.page == *page);
                let sounds = buttons.any(|button| self.view.voice(button.cue.id).is_some());
                let name = self.page_name(page);
                let text = match sounds {
                    true => RichText::new(format!("{} {name}", icon::SPEAKER_HIGH))
                        .color(theme::ON_AIR_TEXT),
                    false => RichText::new(&name),
                };
                let tab = ui.selectable_label(*page == seen, text);
                let says = match sounds {
                    true => self.tr.ta("page-sounding", &[("page", &name)]),
                    false => self.tr.ta("page-of", &[("page", &name)]),
                };
                super::controls::named(&tab, &says);
                if tab.clicked() {
                    self.pages.seen.clone_from(page);
                    self.pages.renaming = false;
                }
            }
            if self.view.rehearses() && !self.view.is_locked() {
                let new = ui.button(icon::PLUS);
                super::controls::named(&new, &self.tr.t("page-new"));
                if new.clicked() {
                    self.new_page();
                    // Its name is the first thing that it needs.
                    self.pages.renaming = true;
                }
                let rename = ui.button(icon::PENCIL_SIMPLE);
                super::controls::named(&rename, &self.tr.t("page-rename"));
                if rename.clicked() {
                    self.pages.renaming = !self.pages.renaming;
                }
                let mut on_it = self.view.show.panel.iter().filter(|b| b.page == seen);
                let sounds = on_it.any(|button| self.view.goes(button.cue.id));
                let remove = egui::Button::new(icon::TRASH);
                let remove = ui.add_enabled(!sounds && pages.len() > 1, remove);
                super::controls::named(&remove, &self.tr.t("page-remove"));
                if remove.clicked() {
                    self.remove_page(&seen);
                }
            }
        });
        if self.pages.renaming && !self.view.is_locked() {
            let label = self.tr.t("page-name");
            self.text_field(ui, Field::Page, &label, &seen, 1);
        }
        ui.add_space(4.0);
    }

    /// On which page a button is.
    pub(super) fn page_editor(&mut self, ui: &mut Ui, button: &Button) {
        let pages = self.all_pages();
        if pages.len() < 2 {
            return;
        }
        let label = widgets::field_label(ui, &self.tr.t("field-page"));
        let mut page = button.page.clone();
        let choice = egui::ComboBox::from_id_salt("page")
            .selected_text(self.page_name(&page))
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for one in &pages {
                ui.selectable_value(&mut page, one.clone(), self.page_name(one));
            }
        });
        let _ = choice.response.labelled_by(label);
        if page != button.page {
            self.pages.seen.clone_from(&page);
            self.edit(Edit::UpdateButton {
                cue: button.cue.id,
                key: button.key.clone(),
                again: button.again,
                page,
            });
        }
    }
}
