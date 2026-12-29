//! The settings of a cue, copied to others (R112).

use egui::Ui;
use fl_model::{Cue, CueId, Edit, Settings};

use super::screen::Screen;
use super::view::full_name;
use super::widgets;

#[derive(Default)]
pub(super) struct Copied {
    /// As it was when it was copied.
    from: Option<Cue>,
    what: Settings,
}

impl Screen {
    pub(super) fn copy_settings(&mut self, cue: CueId) {
        self.copied.from = self.view.show.cue(cue).cloned();
    }

    /// `own`: the cue that is seen, which can be copied. `to`: those that
    /// take what is pasted.
    pub(super) fn settings_editor(&mut self, ui: &mut Ui, own: Option<CueId>, to: &[CueId]) {
        widgets::subheading(ui, &self.tr.t("field-settings"));
        if let Some(own) = own {
            ui.horizontal_wrapped(|ui| {
                if ui.button(self.tr.t("settings-copy")).clicked() {
                    self.copy_settings(own);
                }
                if ui.button(self.tr.t("cue-duplicate")).clicked() {
                    self.duplicate(own);
                }
            });
        }
        let Some(from) = self.copied.from.clone() else {
            if own.is_none() {
                widgets::note(ui, &self.tr.t("settings-none"));
            }
            return;
        };
        if own == Some(from.id) || to.is_empty() {
            return;
        }
        widgets::note(
            ui,
            &self.tr.ta("settings-of", &[("cue", &full_name(&from))]),
        );
        let what = &mut self.copied.what;
        for (on, key) in [
            (&mut what.levels, "settings-levels"),
            (&mut what.fades, "settings-fades"),
            (&mut what.times, "settings-times"),
            (&mut what.others, "settings-others"),
            (&mut what.colour, "settings-colour"),
        ] {
            ui.checkbox(on, self.tr.t(key));
        }
        if ui.button(self.tr.t("settings-paste")).clicked() {
            self.paste_settings(&from, to);
        }
    }

    /// One step of undo.
    fn paste_settings(&mut self, from: &Cue, to: &[CueId]) {
        let show = self.view.show.clone();
        let cues = to.iter().filter_map(|id| show.cue(*id));
        let changed = cues.filter_map(|cue| {
            let new = cue.with_settings(from, self.copied.what);
            (new != *cue).then_some(new)
        });
        let new: Vec<Cue> = changed.collect();
        for cue in &new {
            self.view.change_cue(cue);
        }
        if !new.is_empty() {
            self.edit(Edit::UpdateCues(new));
        }
    }
}
