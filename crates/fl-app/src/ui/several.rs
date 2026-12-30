//! Several cues of the list that are selected at once (U40), and what is done
//! with all of them in one step of undo (R150, R151).

use std::collections::HashSet;

use egui::Ui;
use fl_model::{Colour, Cue, CueId, CueKind, Edit, GroupCue, NewCue, Row};

use super::screen::{Screen, Selected};
use super::view::shown;
use super::widgets;

#[derive(Default)]
pub(super) struct Marked {
    /// Of the list, with the one that is selected. Empty: only that one.
    pub cues: HashSet<CueId>,
    /// Each press on a row adds it or takes it out, without a keyboard.
    pub adding: bool,
}

/// What can be done with all of them.
#[derive(Debug, Clone, Copy)]
pub(super) enum ToAll {
    Duplicate,
    /// `true`: off.
    Turn(bool),
    /// `true`: up.
    Move(bool),
    /// In a new group (R154).
    Gather,
    Remove,
}

impl Screen {
    /// Those that are selected, in the order of the list, if they are more
    /// than one.
    pub(super) fn several(&self) -> Option<Vec<CueId>> {
        if self.marked.cues.len() < 2 {
            return None;
        }
        let cues = self.view.show.cues.iter().map(|cue| cue.id);
        let cues: Vec<CueId> = cues.filter(|id| self.marked.cues.contains(id)).collect();
        (cues.len() > 1).then_some(cues)
    }

    pub(super) fn is_marked(&self, selected: Selected) -> bool {
        matches!(selected, Selected::Cue(cue) if self.marked.cues.contains(&cue))
    }

    /// What selects another row by itself leaves the rest.
    pub(super) fn settle_marks(&mut self) {
        if !self.selected.is_some_and(|now| self.is_marked(now)) {
            self.marked = Marked::default();
        }
    }

    /// Only what is seen counts, so nothing hidden is deleted.
    pub(super) fn keep_marks(&mut self, seen: &HashSet<CueId>) {
        self.marked.cues.retain(|cue| seen.contains(cue));
        if let Some(Selected::Cue(cue)) = self.selected
            && !self.marked.cues.is_empty()
            && !self.marked.cues.contains(&cue)
        {
            self.selected = self.first_marked();
        }
    }

    fn first_marked(&self) -> Option<Selected> {
        let mut cues = self.view.show.cues.iter().map(|cue| cue.id);
        let first = cues.find(|id| self.marked.cues.contains(id));
        first.map(Selected::Cue)
    }

    /// From now on a press adds a row.
    pub(super) fn start_marking(&mut self, ui: &Ui, cue: CueId) {
        self.select(ui, Selected::Cue(cue));
        self.marked.cues.insert(cue);
        self.marked.adding = true;
    }

    /// Adds a cue, or takes it out.
    pub(super) fn mark(&mut self, ui: &Ui, cue: CueId) {
        let mut marked = std::mem::take(&mut self.marked);
        if marked.cues.is_empty()
            && let Some(Selected::Cue(first)) = self.selected
            && self.view.show.position(first).is_some()
        {
            marked.cues.insert(first);
        }
        if marked.cues.remove(&cue) {
            self.marked = marked;
            if self.selected == Some(Selected::Cue(cue)) {
                self.selected = self.first_marked();
            }
        } else {
            marked.cues.insert(cue);
            self.select(ui, Selected::Cue(cue));
            self.marked = marked;
        }
    }

    /// The cues from the one that is selected to this row. The selected one
    /// stays, so another press changes how far they go.
    pub(super) fn mark_until(&mut self, ui: &Ui, until: Selected) {
        let rows = self.seen_rows();
        let place = |wanted: Selected| rows.iter().position(|row| *row == wanted);
        let from = self.selected.and_then(place);
        let (Some(from), Some(to)) = (from, place(until)) else {
            self.select(ui, until);
            return;
        };
        let range = rows.get(from.min(to)..=from.max(to)).unwrap_or_default();
        self.marked.cues = cues_of(range).collect();
        if !self.selected.is_some_and(|now| self.is_marked(now)) {
            self.selected = self.first_marked().or(Some(until));
        }
    }

    pub(super) fn mark_all(&mut self) {
        self.marked.cues = cues_of(&self.seen_rows()).collect();
        if !self.selected.is_some_and(|now| self.is_marked(now)) {
            self.selected = self.first_marked();
        }
    }

    fn seen_rows(&self) -> Vec<Selected> {
        let rows = shown(&self.view.show, &self.view.state, &self.folds());
        let rows = rows.into_iter().map(|row| match row.row {
            Row::Cue(cue) => Selected::Cue(cue.id),
            Row::Scene(scene) => Selected::Scene(scene.id),
        });
        rows.collect()
    }

    /// Changes some cues in one step of undo.
    pub(super) fn change_cues(&mut self, ids: &[CueId], change: impl Fn(&mut Cue)) {
        let show = self.view.show.clone();
        let cues = ids.iter().filter_map(|id| show.cue(*id));
        let changed = cues.filter_map(|cue| {
            let mut new = cue.clone();
            change(&mut new);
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

    pub(super) fn do_to_all(&mut self, cues: Vec<CueId>, what: ToAll) {
        match what {
            ToAll::Duplicate => {
                self.adding = true;
                self.edit(Edit::DuplicateCues(cues));
            }
            ToAll::Turn(off) => self.change_cues(&cues, |cue| cue.off = off),
            ToAll::Move(up) => {
                let rows = cues.iter().filter_map(|id| self.view.show.cue_row(*id));
                let rows: Vec<usize> = rows.collect();
                let before = match (up, rows.first(), rows.last()) {
                    (true, Some(first), _) => first.checked_sub(1),
                    (false, _, Some(last)) => Some(last + 2),
                    _ => None,
                };
                let total = self.view.show.rows().count();
                if let Some(before) = before.filter(|before| *before <= total) {
                    self.move_all_before(cues, before);
                }
            }
            ToAll::Gather => self.gather(cues),
            ToAll::Remove => self.edit(Edit::RemoveCues(cues)),
        }
    }

    /// In a new group, in the place of the first one (R154).
    pub(super) fn gather(&mut self, cues: Vec<CueId>) {
        let row = cues.iter().filter_map(|id| self.view.show.cue_row(*id));
        let row = row.min().unwrap_or(usize::MAX);
        let kind = CueKind::Group(GroupCue::default());
        let mut group = NewCue::new(&self.tr.t("group-named"), kind);
        group.number = self.view.show.next_cue_number(row);
        self.adding = true;
        self.edit(Edit::Gather { cues, group });
    }

    /// Together, before the row that is now in `before`.
    pub(super) fn move_all_before(&mut self, cues: Vec<CueId>, before: usize) {
        let all = self.view.show.with_blocks(&cues);
        let rows = all.iter().filter_map(|id| self.view.show.cue_row(*id));
        let to = before - rows.filter(|row| *row < before).count();
        self.reveal = self.selected;
        self.edit(Edit::MoveCues { cues, to });
    }

    /// The details of several.
    pub(super) fn several_editor(&mut self, ui: &mut Ui, cues: &[CueId]) {
        let show = self.view.show.clone();
        let all: Vec<&Cue> = cues.iter().filter_map(|id| show.cue(*id)).collect();
        let mut asked = None;
        ui.horizontal_wrapped(|ui| {
            for (key, what, can) in [
                ("group-make", ToAll::Gather, true),
                ("move-up", ToAll::Move(true), true),
                ("move-down", ToAll::Move(false), true),
                ("cue-duplicate", ToAll::Duplicate, true),
                (
                    "cue-turn-off",
                    ToAll::Turn(true),
                    all.iter().any(|cue| !cue.off),
                ),
                (
                    "cue-turn-on",
                    ToAll::Turn(false),
                    all.iter().any(|cue| cue.off),
                ),
                // Those that sound stay (R15).
                (
                    "cue-remove",
                    ToAll::Remove,
                    cues.iter().all(|id| self.view.voice(*id).is_none()),
                ),
            ] {
                let button = egui::Button::new(self.tr.t(key));
                if ui.add_enabled(can, button).clicked() {
                    asked = Some(what);
                }
            }
        });
        if let Some(what) = asked {
            self.do_to_all(cues.to_vec(), what);
        }
        ui.add_space(4.0);
        let mut colours = all.iter().map(|cue| cue.colour);
        let first: Option<Option<Colour>> = colours.next();
        let same = first.filter(|first| colours.all(|colour| colour == *first));
        if let Some(colour) = self.colours(ui, same) {
            self.change_cues(cues, |cue| cue.colour = colour);
        }
        let is_audio = |id: &CueId| show.cue(*id).is_some_and(|cue| cue.file().is_some());
        let audio: Vec<CueId> = cues.iter().copied().filter(is_audio).collect();
        if !audio.is_empty() {
            widgets::subheading(ui, &self.tr.t("scene-sound"));
            self.propose_buttons(ui, &audio);
        }
        self.settings_editor(ui, None, cues);
    }
}

fn cues_of(rows: &[Selected]) -> impl Iterator<Item = CueId> {
    rows.iter().filter_map(|row| match row {
        Selected::Cue(cue) => Some(*cue),
        Selected::Scene(_) => None,
    })
}
