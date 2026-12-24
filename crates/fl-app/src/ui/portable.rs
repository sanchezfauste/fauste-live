//! Saving the show with a copy of its media (S7).

use std::path::PathBuf;

use egui::Ui;
use fl_store::{CopyError, Portable};

use super::screen::{Page, Request, Screen};
use super::widgets;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Copying {
    /// The bytes that are done, and all of them.
    Going(u64, u64),
    Ended(Result<Portable, CopyError>),
}

impl Screen {
    /// The copy goes on, or has ended.
    pub fn set_copying(&mut self, done: u64, total: u64) {
        self.copying = Some(Copying::Going(done, total));
    }

    /// The copy starts: it is seen.
    pub fn start_copying(&mut self) {
        self.set_copying(0, 0);
        self.page = Page::Portable;
        self.capturing = None;
    }

    pub fn end_copying(&mut self, end: Result<Portable, CopyError>) {
        self.copying = Some(Copying::Ended(end));
    }

    /// Asks where, or shows the one that is being made.
    pub(super) fn save_portable(&mut self) {
        if let Some(Copying::Going(..)) = self.copying {
            self.page = Page::Portable;
        } else if self.can_change() {
            self.ask(Request::SavePortable);
        }
    }

    pub(super) fn portable_page(&mut self, ui: &mut Ui) {
        self.page_title(ui, &self.tr.t("portable-title"));
        match self.copying.clone() {
            Some(Copying::Going(done, total)) => {
                let part = if total == 0 {
                    0.0
                } else {
                    (done as f64 / total as f64) as f32
                };
                let bar = ui.add(egui::ProgressBar::new(part).show_percentage());
                let name = self.tr.t("portable-progress");
                let value = f64::from(part);
                bar.widget_info(|| {
                    let mut info =
                        egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, &name);
                    info.value = Some(value);
                    info
                });
                ui.add_space(8.0);
                widgets::note(ui, &self.tr.t("portable-going"));
                if ui.button(self.tr.t("portable-stop")).clicked() {
                    self.ask(Request::StopCopying);
                }
            }
            Some(Copying::Ended(Ok(copy))) => {
                let folder = copy.show.parent().unwrap_or(&copy.show);
                let folder = folder.display().to_string();
                ui.label(self.tr.ta("portable-done", &[("folder", &folder)]));
                widgets::note(ui, &self.tr.t("portable-done-more"));
                if !copy.missing.is_empty() {
                    ui.add_space(8.0);
                    let text = self.tr.tn("portable-missing", copy.missing.len());
                    ui.colored_label(super::theme::AMBER_TEXT, text);
                    let shown = |file: &PathBuf| file.display().to_string();
                    for file in copy.missing.iter().map(shown) {
                        widgets::note(ui, &file);
                    }
                }
            }
            Some(Copying::Ended(Err(CopyError::Stopped))) => {
                ui.label(self.tr.t("portable-stopped"));
            }
            Some(Copying::Ended(Err(CopyError::Io(error)))) => {
                ui.colored_label(super::theme::AMBER_TEXT, self.tr.t("portable-failed"));
                widgets::note(ui, &error);
            }
            None => self.page = Page::List,
        }
    }
}
