//! The part and the level that are proposed from the sound of the cues (R73
//! to R75). Each time it is one step of undo.

use std::path::PathBuf;

use egui::Ui;
use fl_model::{Cue, CueId, CueKind, Edit, Level, Row, SceneId, Show};

use super::screen::{Request, Screen};
use crate::shapes::{Loud, Measure};

/// How long the answer is seen, in seconds.
const ANSWER: f64 = 6.0;

#[derive(Default)]
pub(super) struct Proposing {
    going: Option<Going>,
    /// Files that were just added, whose cues are not in the show yet.
    entering: Vec<PathBuf>,
    /// The cues that entered, whose level is to be matched (R156).
    new: Vec<CueId>,
    /// What came of the last one, and until when it is seen.
    said: Option<(String, f64)>,
}

struct Going {
    /// Of cues that just entered, and not because somebody asked.
    new: bool,
    cues: Vec<CueId>,
    measured: Vec<(Measure, Result<Loud, String>)>,
}

impl Proposing {
    pub fn is_going(&self) -> bool {
        self.going.is_some()
    }

    /// What just entered is measured when it can be again.
    pub fn stop(&mut self) {
        let Some(going) = self.going.take() else {
            return;
        };
        if going.new {
            self.new.extend(going.cues);
        }
    }

    pub fn enter(&mut self, file: PathBuf) {
        self.entering.push(file);
    }

    /// The file of this cue is another one.
    pub fn renew(&mut self, cue: CueId) {
        self.new.push(cue);
    }

    /// What was added is in the show now.
    pub fn entered(&mut self, before: &Show, now: &Show) {
        if self.entering.is_empty() {
            return;
        }
        for cue in now.all_cues().filter(|cue| before.cue(cue.id).is_none()) {
            let mut files = self.entering.iter();
            if let Some(at) = files.position(|file| cue.file() == Some(file)) {
                self.entering.remove(at);
                self.new.push(cue.id);
            }
        }
    }

    /// The ids are of another show.
    pub fn forget(&mut self) {
        self.entering.clear();
        self.new.clear();
        if let Some(going) = &mut self.going {
            going.cues.clear();
        }
    }
}

impl Screen {
    /// The two buttons, for some cues.
    pub(super) fn propose_buttons(&mut self, ui: &mut Ui, cues: &[CueId]) {
        ui.horizontal_wrapped(|ui| {
            let trim = ui.button(self.tr.t("trim-cue"));
            if trim.on_hover_text(self.tr.t("trim-cue-more")).clicked() {
                self.trim(cues);
            }
            let going = self.proposing.is_going();
            let level = egui::Button::new(self.tr.t("match-cue"));
            let level = ui.add_enabled(!going, level);
            if level.on_hover_text(self.tr.t("match-cue-more")).clicked() {
                self.match_levels(cues);
            }
        });
    }

    /// The audio cues of a scene and of the ones inside of it.
    pub(super) fn cues_of_scene(&self, scene: SceneId) -> Vec<CueId> {
        let mut cues = self.all_of_scene(scene);
        let is_audio = |id: &CueId| self.view.show.cue(*id).is_some_and(|c| c.file().is_some());
        cues.retain(is_audio);
        cues
    }

    pub(super) fn all_of_scene(&self, scene: SceneId) -> Vec<CueId> {
        let show = &self.view.show;
        let (start, end) = show.scene_rows(scene).unwrap_or_default();
        let rows = show.rows().skip(start).take(end.saturating_sub(start));
        let cues = rows.filter_map(|row| match row {
            Row::Cue(cue) => Some(cue.id),
            Row::Scene(_) => None,
        });
        cues.collect()
    }

    /// Takes away the silences at the ends of what these cues play (R73).
    pub(super) fn trim(&mut self, cues: &[CueId]) {
        if !self.can_change() {
            return;
        }
        let (mut new, mut left) = (Vec::new(), 0);
        for cue in cues.iter().filter_map(|id| self.view.show.cue(*id)) {
            let CueKind::Audio(audio) = &cue.kind else {
                continue;
            };
            let Some(Ok(shape)) = self.shape_of(cue.id) else {
                left += 1;
                continue;
            };
            let length = (shape.secs * 1000.0).ceil() as u32;
            let sounds = shape.sounds.unwrap_or_default();
            let part = audio.part.trimmed(sounds, Some(length));
            if part != audio.part {
                let mut cue = cue.clone();
                if let CueKind::Audio(audio) = &mut cue.kind {
                    audio.part = part;
                }
                new.push(cue);
            }
        }
        self.propose(new, "trim-done", left);
    }

    /// Asks for how loud these cues are, to match their levels (R74).
    pub(super) fn match_levels(&mut self, cues: &[CueId]) {
        if self.proposing.is_going() || !self.can_change() {
            return;
        }
        let wanted: Vec<Measure> = cues.iter().filter_map(|id| self.measure_of(*id)).collect();
        if wanted.is_empty() {
            self.propose(Vec::new(), "match-done", 0);
            return;
        }
        self.measure(wanted, false);
    }

    fn measure(&mut self, wanted: Vec<Measure>, new: bool) {
        self.proposing.going = Some(Going {
            new,
            cues: wanted.iter().map(|what| what.cue).collect(),
            measured: Vec::new(),
        });
        self.ask(Request::Measure(wanted));
    }

    /// The audios that entered are as loud as the others, without asking
    /// (R156). Never in Show, nor while the cue sounds.
    pub(super) fn match_new(&mut self) {
        if self.proposing.new.is_empty()
            || self.proposing.is_going()
            || self.view.is_locked()
            || self.view.controls.is_some()
        {
            return;
        }
        if !self.view.config.analysis.match_new {
            self.proposing.new.clear();
            return;
        }
        let mut wanted = Vec::new();
        let mut wait = Vec::new();
        for id in std::mem::take(&mut self.proposing.new) {
            if !self.is_untouched(id) {
                continue;
            }
            // What is known of its file comes a little later.
            match self.view.files.get(&id) {
                Some(file) if file.error.is_some() => {}
                Some(_) if self.view.voice(id).is_none() => wanted.extend(self.measure_of(id)),
                _ => wait.push(id),
            }
        }
        self.proposing.new = wait;
        if !wanted.is_empty() {
            self.measure(wanted, true);
        }
    }

    /// It has the level with which it entered.
    fn is_untouched(&self, id: CueId) -> bool {
        let kind = self.view.show.cue(id).map(|cue| &cue.kind);
        matches!(kind, Some(CueKind::Audio(audio)) if audio.level == Level::UNITY)
    }

    fn measure_of(&self, id: CueId) -> Option<Measure> {
        let CueKind::Audio(audio) = &self.view.show.cue(id)?.kind else {
            return None;
        };
        let length = self.view.length(id);
        let part = audio
            .part
            .valid(length.map(|secs| (secs * 1000.0).ceil() as u32));
        Some(Measure {
            cue: id,
            subject: self.subject(id)?,
            from_ms: part.from_ms,
            to_ms: part.to_ms,
        })
    }

    /// One cue was measured, or its file cannot be read.
    pub fn set_measured(&mut self, what: Measure, loud: Result<Loud, String>) {
        if let Some(going) = &mut self.proposing.going {
            going.measured.push((what, loud));
        }
    }

    /// All were measured: their levels change at once.
    pub fn end_measuring(&mut self) {
        let Some(going) = self.proposing.going.take() else {
            return;
        };
        let (mut new, mut left) = (Vec::new(), 0);
        let mut entered = Vec::new();
        let (target, peak) = {
            let config = &self.view.config.analysis;
            (config.loudness_db, config.peak_db)
        };
        for (what, loud) in going.measured {
            // It is another cue by now.
            let is_same = self.measure_of(what.cue).as_ref() == Some(&what);
            if going.new && (!is_same || self.view.voice(what.cue).is_some()) {
                // Once more, when it is quiet.
                self.proposing.new.push(what.cue);
                continue;
            }
            if !is_same {
                continue;
            }
            let level = match loud {
                Ok(Some((lufs, most))) => Level::to_match(lufs, most, target, peak),
                _ => None,
            };
            let (Some(level), Some(cue)) = (level, self.view.show.cue(what.cue)) else {
                left += 1;
                continue;
            };
            // Also of one that was changed meanwhile, whose first level may
            // come back with an undo.
            entered.push((what.cue, level));
            let mut cue = cue.clone();
            let is_free = !going.new || self.is_untouched(what.cue);
            if let CueKind::Audio(audio) = &mut cue.kind
                && audio.level != level
                && is_free
            {
                audio.level = level;
                new.push(cue);
            }
        }
        if going.new && !entered.is_empty() {
            self.edit(Edit::MatchNew(entered));
        }
        if !going.new {
            self.propose(new, "match-done", left);
        } else if !new.is_empty() || left > 0 {
            self.say_proposed("match-done", new.len(), left);
            for cue in &new {
                self.view.change_cue(cue);
            }
        }
    }

    fn say_proposed(&mut self, says: &str, done: usize, left: usize) {
        let mut said = self.tr.tn(says, done);
        if left > 0 {
            said = format!("{said}. {}", self.tr.tn("propose-left", left));
        }
        self.proposing.said = Some((said, self.now + ANSWER));
    }

    /// Changes the cues, and says how many. `left`: those that could not be.
    fn propose(&mut self, new: Vec<Cue>, says: &str, left: usize) {
        self.say_proposed(says, new.len(), left);
        if !new.is_empty() {
            for cue in &new {
                self.view.change_cue(cue);
            }
            self.edit(Edit::UpdateCues(new));
        }
    }

    pub(super) fn proposing_notice(&self) -> Option<String> {
        if let Some(going) = &self.proposing.going {
            let (done, total) = (
                going.measured.len().to_string(),
                going.cues.len().to_string(),
            );
            let numbers = [("done", &*done), ("total", &*total)];
            return Some(self.tr.ta("match-going", &numbers));
        }
        self.proposing.said.as_ref().map(|(said, _)| said.clone())
    }

    /// After drawing: what lasts long enough goes, and Show stops it (R75).
    pub(super) fn follow_proposing(&mut self, ctx: &egui::Context) {
        if self.proposing.is_going() && self.view.is_locked() {
            self.proposing.stop();
            self.ask(Request::StopMeasuring);
        }
        if let Some((_, until)) = &self.proposing.said {
            let left = until - self.now;
            if left <= 0.0 {
                self.proposing.said = None;
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
            }
        }
    }
}
