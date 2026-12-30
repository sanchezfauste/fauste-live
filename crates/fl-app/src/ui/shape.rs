//! The waveforms wherever a cue is seen (U20).

use std::collections::HashMap;
use std::sync::Arc;

use egui::{Color32, Mesh, Painter, Rect, pos2};
use fl_model::{CueId, CueKind};

use super::screen::{Page, Request, Screen};
use crate::shapes::{Shape, Subject, Wanted};

/// The width of a column, in points. A finer one is not seen in so little.
const COLUMN: f32 = 2.0;

/// The shapes that are known, and what is drawn of them.
#[derive(Default)]
pub(super) struct Shown {
    known: HashMap<Subject, Result<Arc<Shape>, String>>,
    /// As it was asked for last.
    wanted: Option<Wanted>,
    /// The show, its files or the configuration changed.
    stale: bool,
    /// The columns of what was drawn, because a file may have thousands of
    /// stretches for each one.
    drawn: HashMap<Drawing, Drawn>,
}

/// What a drawing is of: the cue, how many columns, and from where to where
/// in thousandths of a second.
type Drawing = (CueId, usize, u64, u64);

struct Drawn {
    columns: Arc<[[i8; 3]]>,
    /// In this frame. One that is not is forgotten.
    used: bool,
}

/// The colours of what was played and of what was not. The peaks take the
/// first of each pair, and the level the second.
pub(super) struct Colours {
    pub played: [Color32; 2],
    pub left: [Color32; 2],
}

impl Shown {
    pub fn look_again(&mut self) {
        self.stale = true;
    }
}

impl Screen {
    /// A file was analysed, or cannot be.
    pub fn set_shape(&mut self, subject: Subject, shape: Result<Arc<Shape>, String>) {
        if let Ok(shape) = &shape {
            let file = subject.file.clone();
            self.view.hear(file, subject.stamp, shape.secs);
        }
        self.shapes.known.insert(subject, shape);
        self.shapes.drawn.clear();
    }

    /// What a cue plays of its file, as the file is now.
    pub(super) fn subject(&self, cue: CueId) -> Option<Subject> {
        let CueKind::Audio(audio) = &self.view.show.cue(cue)?.kind else {
            return None;
        };
        Some(Subject {
            file: audio.file.clone(),
            channels: audio.channels.as_deref().cloned(),
            stamp: self.view.files.get(&cue).and_then(|file| file.stamp),
        })
    }

    /// `None`: it is not known yet.
    pub(super) fn shape_of(&self, cue: CueId) -> Option<&Result<Arc<Shape>, String>> {
        self.shapes.known.get(&self.subject(cue)?)
    }

    /// Asks for what is missing, when something changed.
    pub(super) fn want_shapes(&mut self) {
        self.shapes
            .drawn
            .retain(|_, drawn| std::mem::take(&mut drawn.used));
        // The files are of the other computer.
        if self.view.controls.is_some() {
            return;
        }
        let first = match self.page {
            Page::Part(cue) => self.subject(cue),
            _ => None,
        };
        let waits = self.view.is_locked() && !self.view.state.voices.is_empty();
        let old = self.shapes.wanted.as_ref();
        let same = old.is_some_and(|old| old.first == first && old.waits == waits);
        if same && !std::mem::take(&mut self.shapes.stale) {
            return;
        }
        self.shapes.stale = false;
        let mut seen = std::collections::HashSet::new();
        let mut rest = Vec::new();
        for cue in self.view.show.all_cues() {
            let file = self.view.files.get(&cue.id);
            // One that cannot be read is asked for when it can.
            if file.is_some_and(|file| file.error.is_none())
                && let Some(subject) = self.subject(cue.id)
                && seen.insert(subject.clone())
            {
                rest.push(subject);
            }
        }
        let wanted = Wanted {
            first,
            rest,
            waits,
            config: self.view.config.analysis.clone(),
        };
        if self.shapes.wanted.as_ref() == Some(&wanted) {
            return;
        }
        let first = wanted.first.as_ref();
        let known = &mut self.shapes.known;
        known.retain(|subject, _| seen.contains(subject) || first == Some(subject));
        self.shapes.wanted = Some(wanted.clone());
        self.ask(Request::Analyse(wanted));
    }

    /// Draws the waveform of what a cue plays, which goes from the left to
    /// the right of `rect`. `played`: how much of it, from 0 to 1. Returns
    /// false when it is not known, and nothing is drawn.
    pub(super) fn draw_shape(
        &mut self,
        painter: &Painter,
        rect: Rect,
        cue: CueId,
        played: f32,
        colours: &Colours,
    ) -> bool {
        let Some((from, to)) = self.view.span(cue).filter(|(from, to)| to > from) else {
            return false;
        };
        let count = (rect.width() / COLUMN).floor().max(0.0) as usize;
        let ms = |secs: f64| (secs * 1000.0) as u64;
        let drawing = (cue, count, ms(from), ms(to));
        if !self.shapes.drawn.contains_key(&drawing) {
            let Some(Ok(shape)) = self.shape_of(cue) else {
                return false;
            };
            let at = |column: usize| from + (to - from) * column as f64 / count as f64;
            let columns = (0..count).map(|n| shape.between(at(n), at(n + 1)));
            let columns = columns.collect();
            let used = true;
            self.shapes.drawn.insert(drawing, Drawn { columns, used });
        }
        let Some(drawn) = self.shapes.drawn.get_mut(&drawing) else {
            return false;
        };
        drawn.used = true;
        let mut mesh = Mesh::default();
        let (middle, half) = (rect.center().y, rect.height() / 2.0);
        let y = |peak: i8| middle - f32::from(peak) / 127.0 * half;
        for (n, [low, high, level]) in drawn.columns.iter().enumerate() {
            let left = rect.left() + n as f32 * COLUMN;
            let is_played = (n as f32 + 0.5) < played * count as f32;
            let [peaks, body] = if is_played {
                colours.played
            } else {
                colours.left
            };
            // Silence is a line.
            let column = |top: f32, bottom: f32| {
                Rect::from_min_max(
                    pos2(left, top - 0.5),
                    pos2(left + COLUMN - 0.5, bottom + 0.5),
                )
            };
            mesh.add_colored_rect(column(y(*high), y(*low)), peaks);
            mesh.add_colored_rect(column(y(*level), y(-*level)), body);
        }
        painter.add(mesh);
        true
    }
}
