//! The part and the level that are proposed from the sound of the cues (R73
//! to R75). Each time it is one step of undo.

use egui::Ui;
use fl_model::{Cue, CueId, CueKind, Edit, Level, Row, SceneId};

use super::screen::{Request, Screen};
use crate::shapes::{Loud, Measure};

/// How long the answer is seen, in seconds.
const ANSWER: f64 = 6.0;

#[derive(Default)]
pub(super) struct Proposing {
    going: Option<Going>,
    /// What came of the last one, and until when it is seen.
    said: Option<(String, f64)>,
}

struct Going {
    total: usize,
    measured: Vec<(Measure, Result<Loud, String>)>,
}

impl Proposing {
    pub fn is_going(&self) -> bool {
        self.going.is_some()
    }

    pub fn stop(&mut self) {
        self.going = None;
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
        self.proposing.going = Some(Going {
            total: wanted.len(),
            measured: Vec::new(),
        });
        self.ask(Request::Measure(wanted));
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
        let (target, peak) = {
            let config = &self.view.config.analysis;
            (config.loudness_db, config.peak_db)
        };
        for (what, loud) in going.measured {
            // It is another cue by now.
            if self.measure_of(what.cue).as_ref() != Some(&what) {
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
            let mut cue = cue.clone();
            if let CueKind::Audio(audio) = &mut cue.kind
                && audio.level != level
            {
                audio.level = level;
                new.push(cue);
            }
        }
        self.propose(new, "match-done", left);
    }

    /// Changes the cues, and says how many. `left`: those that could not be.
    fn propose(&mut self, new: Vec<Cue>, says: &str, left: usize) {
        let mut said = self.tr.tn(says, new.len());
        if left > 0 {
            said = format!("{said}. {}", self.tr.tn("propose-left", left));
        }
        self.proposing.said = Some((said, self.now + ANSWER));
        if !new.is_empty() {
            for cue in &new {
                self.view.change_cue(cue);
            }
            self.edit(Edit::UpdateCues(new));
        }
    }

    pub(super) fn proposing_notice(&self) -> Option<String> {
        if let Some(going) = &self.proposing.going {
            let (done, total) = (going.measured.len().to_string(), going.total.to_string());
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
