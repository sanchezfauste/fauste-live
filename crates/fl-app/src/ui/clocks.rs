//! The three times of a cue in the list: before it, its own and after it. The
//! one that runs fills as it goes, with what has passed inside (U53).

use egui::{Align2, Rect, Ui};
use egui_phosphor::regular as icon;
use fl_engine::director::{Looping, TimerState};
use fl_model::{Cue, CueId, CueKind, Show, Then};

use super::screen::Screen;
use super::{theme, widgets};

/// Which of its times runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Before,
    Lasts,
    After,
}

/// What of a cue runs now, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Runs {
    pub cue: CueId,
    pub part: Part,
    pub passed: f64,
    pub whole: f64,
}

/// How long an action takes, if it is one that takes time by itself.
fn takes(cue: &Cue) -> Option<u32> {
    match &cue.kind {
        CueKind::Fade(fade) => Some(fade.duration_ms),
        CueKind::Stop(stop) => Some(stop.fade_ms),
        CueKind::Wait(wait) => Some(wait.duration_ms),
        CueKind::Still(still) => Some(still.fade_ms),
        _ => None,
    }
}

fn secs(ms: u32) -> f64 {
    f64::from(ms) / 1000.0
}

/// What a cue that will be fired is waiting for. All that is left is one
/// figure: the end of the cue before, the time after it, and its own wait.
pub(super) fn runs(show: &Show, timer: &TimerState) -> Option<Runs> {
    let cue = show.cue(timer.cue)?;
    if timer.loading {
        return None;
    }
    let of = |cue: &Cue, part, left: f64, whole: f64| Runs {
        cue: cue.id,
        part,
        passed: (whole - left).clamp(0.0, whole),
        whole,
    };
    let wait = secs(cue.wait_ms);
    let Some(before) = timer.after.and_then(|before| show.cue(before)) else {
        return (wait > 0.0).then(|| of(cue, Part::Before, timer.left_secs, wait));
    };
    let left = timer.left_secs - wait;
    if left <= 0.0 {
        return (wait > 0.0).then(|| of(cue, Part::Before, timer.left_secs, wait));
    }
    let after = match before.then {
        Then::Continue { after_ms } | Then::Follow { after_ms } => secs(after_ms),
        Then::Nothing | Then::AtGo => 0.0,
    };
    if left <= after {
        return Some(of(before, Part::After, left, after));
    }
    let whole = secs(takes(before)?);
    (whole > 0.0).then(|| of(before, Part::Lasts, left - after, whole))
}

/// What a cell shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Cell {
    pub text: String,
    /// The same where there is little room.
    pub short: String,
    /// What is left, where there is room for only one figure (U62).
    pub left: String,
    /// What has passed, from 0 to 1, if it runs.
    pub done: Option<f32>,
}

impl Cell {
    fn still(text: String) -> Self {
        Self {
            short: text.clone(),
            left: text.clone(),
            text,
            done: None,
        }
    }

    fn running(passed: f64, whole: f64) -> Self {
        let now = widgets::time(passed);
        Self {
            text: format!("{now} / {}", widgets::time(whole)),
            short: now,
            left: widgets::remaining(whole, passed),
            done: Some((passed / whole.max(0.001)).clamp(0.0, 1.0) as f32),
        }
    }

    /// `is_wide`: there is room for the whole of it.
    pub fn draw(&self, ui: &Ui, rect: Rect, is_wide: bool, strong: bool, still: egui::Color32) {
        let painter = ui.painter();
        let text = match is_wide {
            true => &self.text,
            false => &self.short,
        };
        let Some(done) = self.done else {
            let font = if strong {
                theme::semibold(15.0)
            } else {
                theme::font(15.0)
            };
            widgets::line(painter, rect, Align2::RIGHT_CENTER, text, font, still);
            return;
        };
        running_box(ui, rect.shrink2(egui::vec2(0.0, 4.0)), text, done);
    }

    /// The same with what is left, in a list that is narrow (U62).
    pub fn draw_left(&self, ui: &Ui, rect: Rect) {
        let rect = rect.shrink2(egui::vec2(0.0, 8.0));
        running_box(ui, rect, &self.left, self.done.unwrap_or(0.0));
    }
}

/// A time that runs, which fills as it goes.
fn running_box(ui: &Ui, rect: Rect, text: &str, done: f32) {
    let painter = ui.painter();
    let bar = rect.expand2(egui::vec2(4.0, 0.0));
    painter.rect_filled(bar, 0.0, theme::BG);
    let passed = bar.with_max_x(bar.left() + bar.width() * done);
    painter.rect_filled(passed, 0.0, theme::ACCENT.gamma_multiply(0.55));
    let font = theme::semibold(14.0);
    widgets::line(painter, bar, Align2::CENTER_CENTER, text, font, theme::TEXT);
}

/// The three of a cue.
#[derive(Debug, Clone, Default)]
pub(super) struct Clocks {
    pub before: Cell,
    pub lasts: Cell,
    pub after: Cell,
}

impl Clocks {
    /// Those that run, its own first.
    pub fn running(&self) -> impl Iterator<Item = &Cell> {
        let all = [&self.lasts, &self.before, &self.after];
        all.into_iter().filter(|cell| cell.done.is_some())
    }
}

impl Screen {
    pub(super) fn clocks(&self, cue: &Cue) -> Clocks {
        let mut clocks = Clocks::default();
        if cue.wait_ms > 0 {
            clocks.before = Cell::still(widgets::short_time(cue.wait_ms));
        }
        let voice = self.view.voice(cue.id);
        clocks.lasts = match (voice, self.view.span(cue.id)) {
            (Some(voice), Some((from, to))) if to > from => {
                let passed = (voice.position_secs - from).clamp(0.0, to - from);
                let mut cell = Cell::running(passed, to - from);
                if voice.looping == Looping::Yes {
                    cell.text = format!("{} / ∞", cell.short);
                    cell.left = "∞".to_owned();
                }
                cell
            }
            (Some(_), _) => Cell::still(self.time_text(cue)),
            // Not the count of what waits before it, which has its own cell.
            (None, _) => Cell::still(self.own_time(cue)),
        };
        let (sign, ms) = match cue.then {
            Then::Nothing => ("", 0),
            Then::Continue { after_ms } => (icon::ARROW_DOWN, after_ms),
            Then::Follow { after_ms } => (icon::ARROW_LINE_DOWN, after_ms),
            Then::AtGo => (icon::REPEAT, 0),
        };
        clocks.after = Cell::still(match (cue.then, ms) {
            (Then::AtGo, _) => format!("{sign} GO"),
            (_, 0) => sign.to_owned(),
            (_, ms) => format!("{sign} {}", widgets::short_time(ms)),
        });
        for timer in &self.view.state.timers {
            let Some(runs) = runs(&self.view.show, timer).filter(|runs| runs.cue == cue.id) else {
                continue;
            };
            let mut cell = Cell::running(runs.passed, runs.whole);
            // Its whole length is not seen in these two, which are narrow.
            match runs.part {
                Part::Before => {
                    cell.text.clone_from(&cell.short);
                    clocks.before = cell;
                }
                Part::Lasts => clocks.lasts = cell,
                Part::After => {
                    cell.left = format!("{sign} {}", cell.left);
                    cell.text = format!("{sign} {}", cell.short);
                    cell.short.clone_from(&cell.text);
                    clocks.after = cell;
                }
            }
        }
        clocks
    }
}

#[cfg(test)]
mod tests {
    use fl_model::{NewCue, WaitCue};

    use super::*;

    #[test]
    fn u53_what_is_left_is_told_apart() {
        let mut show = Show::new("a");
        let wait = WaitCue { duration_ms: 4000 };
        let mut first = NewCue::new("first", CueKind::Wait(wait));
        first.then = Then::Follow { after_ms: 2000 };
        let first = show.push(first);
        let mut second = NewCue::new("second", CueKind::Wait(wait));
        second.wait_ms = 1000;
        let second = show.push(second);
        let at = |left_secs, after| {
            let timer = TimerState {
                cue: second,
                left_secs,
                paused: false,
                loading: false,
                after,
            };
            runs(&show, &timer).map(|runs| (runs.cue, runs.part, runs.passed, runs.whole))
        };
        let after = Some(first);
        assert_eq!(at(7.0, after), Some((first, Part::Lasts, 0.0, 4.0)));
        assert_eq!(at(4.0, after), Some((first, Part::Lasts, 3.0, 4.0)));
        assert_eq!(at(3.0, after), Some((first, Part::After, 0.0, 2.0)));
        assert_eq!(at(1.5, after), Some((first, Part::After, 1.5, 2.0)));
        assert_eq!(at(0.75, after), Some((second, Part::Before, 0.25, 1.0)));
        assert_eq!(at(0.75, None), Some((second, Part::Before, 0.25, 1.0)));
    }
}
