//! What sounds, and the level of the outputs. Its height never changes.

use egui::{Align2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::{Looping, TimerState, VoiceState};
use fl_engine::listen::ListenState;
use fl_model::{Command, CueId, Going, NextTime, Then, VoiceId};

use super::cards::SMALL_CARD;
use super::compact::Size;
use super::meters::{METER, fall, level_bars};
use super::screen::Screen;
use super::shape::Colours;
use super::signs::{SMALL, Sign};
use super::view::{Link, full_name, name_of};
use super::{theme, widgets};

const ROW: f32 = 32.0;
/// The width of what was played, of how much.
const PLAYED: f32 = 118.0;
/// The same for a finger.
const TOUCH_ROW: f32 = 46.0;
/// In a narrower strip each cue is a card (U62).
const NARROW: f32 = 560.0;

pub(super) const SOUNDS: Colours = Colours {
    played: [theme::ON_AIR, theme::ON_AIR_TEXT],
    left: [theme::NEUTRAL_700, theme::NEUTRAL_500],
};
pub(super) const STOPS: Colours = Colours {
    played: [theme::AMBER_HOVER, theme::AMBER],
    ..SOUNDS
};

pub(super) struct Playing {
    pub voice: VoiceId,
    pub cue: CueId,
    pub number: String,
    pub name: String,
    /// What is played, from 0 to 1.
    pub done: Option<f32>,
    /// Where it starts and ends in its file, when it is known.
    pub span: Option<(f64, f64)>,
    pub looping: Looping,
    /// What is left.
    pub time: String,
    /// What it played, of how much (U46).
    pub played: Option<String>,
    /// It is about to end (U21), and whether this half second is lit.
    pub ending: Option<bool>,
    pub stopping: bool,
    pub stop_left: Option<f32>,
    pub paused: bool,
    /// It is heard once more when it ends (U51).
    pub repeats: bool,
    /// That can be asked of it.
    pub may_repeat: bool,
}

/// A row of something that is not a voice of the show.
pub(super) struct Aside {
    pub icon: &'static str,
    pub name: String,
    pub what: String,
    pub time: String,
    pub button: String,
    pub says: String,
    /// What a second button says: it goes to what comes next.
    pub next: Option<String>,
}

#[derive(PartialEq, Eq)]
pub(super) enum Used {
    Button,
    Next,
}

impl Screen {
    pub(super) fn sounding(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::PANEL);
        let stroke = Stroke::new(1.0, theme::NEUTRAL_800);
        ui.painter()
            .rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
        let inside = match self.size {
            Size::Wide => rect.shrink2(vec2(14.0, 8.0)),
            _ => rect.shrink2(vec2(8.0, 4.0)),
        };
        let voices: Vec<Playing> = self.playing();
        let timers = self.view.state.timers.clone();
        let going = self.view.state.going.clone();
        let listening = self.view.state.listening;
        self.fall_of_voices(ui);
        let mut title = Rect::from_min_size(inside.min, vec2(inside.width(), 16.0));
        // Where there is no room, the levels are beside the title.
        let row = match inside.width() < NARROW {
            true => 2.0 * SMALL_CARD,
            false => self.strip_row(),
        };
        let is_low = inside.height() < row + 40.0;
        if is_low {
            title.max.x = inside.center().x - 8.0;
        }
        self.sounding_title(ui, title);
        let meters = match is_low {
            true => title
                .with_min_x(title.right() + 8.0)
                .with_max_x(inside.right()),
            false => Rect::from_min_max(pos2(inside.left(), inside.bottom() - 28.0), inside.max),
        };
        let bottom = if is_low {
            inside.bottom()
        } else {
            meters.top() - 4.0
        };
        let list = Rect::from_min_max(
            pos2(inside.left(), title.bottom() + 2.0),
            pos2(inside.right(), bottom),
        );
        let times = self.view.state.times.clone();
        let others = going.len() + timers.len() + times.len();
        // What is projected goes first, where it is always seen (U32).
        let shown = self.view.projected();
        let above = usize::from(shown.is_some());
        if list.width() < NARROW {
            // There is more under the two that are seen.
            let all = voices.len() + others + usize::from(listening.is_some()) + above;
            if all > 2 {
                let (align, font) = (Align2::RIGHT_CENTER, theme::font(14.0));
                let sign = icon::CARET_DOUBLE_DOWN;
                widgets::line(ui.painter(), title, align, sign, font, theme::NEUTRAL_200);
            }
            self.small_cards(ui, list, &voices);
            self.meters(ui, meters);
            return;
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical()
                .id_salt("voices")
                .auto_shrink(false)
                .min_scrolled_height(0.0)
                .show_rows(
                    ui,
                    self.strip_row(),
                    above + voices.len() + others + usize::from(listening.is_some()),
                    |ui, range| {
                        if let Some(shown) = shown.filter(|_| range.start == 0) {
                            self.projected(ui, shown);
                        }
                        let range =
                            range.start.saturating_sub(above)..range.end.saturating_sub(above);
                        let is_last = range.end > voices.len() + others;
                        let first = range.start.saturating_sub(voices.len());
                        let last = range.end.saturating_sub(voices.len());
                        let range = range.start.min(voices.len())..range.end.min(voices.len());
                        for voice in voices.get(range).unwrap_or_default() {
                            self.voice(ui, voice);
                        }
                        for place in first..last.min(others) {
                            if let Some(group) = going.get(place) {
                                self.going(ui, place, *group);
                                continue;
                            }
                            let place = place - going.len();
                            if let Some(timer) = timers.get(place) {
                                self.timer(ui, place, timer);
                            } else if let Some(time) = times.get(place - timers.len()) {
                                self.next_time(ui, time);
                            }
                        }
                        if let Some(listening) = listening.filter(|_| is_last) {
                            self.headphones(ui, listening);
                        }
                    },
                );
        });
        self.meters(ui, meters);
    }

    pub(super) fn fall_of_voices(&mut self, ui: &Ui) {
        let dt = ui.input(|i| i.stable_dt).min(0.5);
        let levels = self.view.state.voices.iter().map(|voice| {
            let before = self.voice_meters.get(&voice.voice);
            (voice.voice, fall(before, &voice.peaks, dt))
        });
        self.voice_meters = levels.collect();
    }

    /// How many sound and wait.
    pub(super) fn sounding_title(&self, ui: &Ui, title: Rect) {
        // The other computer may go on with its show.
        let unknown = self.view.controls.is_some() && self.view.link != Link::Ready;
        let (mut text, colour) = if unknown {
            (self.tr.t("sounding-unknown"), theme::AMBER_TEXT)
        } else if self.view.state.voices.is_empty() {
            (self.tr.t("sounding-none"), theme::NEUTRAL_500)
        } else {
            (
                self.tr.tn("sounding", self.playing().len()),
                theme::ON_AIR_TEXT,
            )
        };
        if !self.view.state.timers.is_empty() {
            text = format!(
                "{text} · {}",
                self.tr.tn("waiting", self.view.state.timers.len())
            );
        }
        let font = theme::semibold(12.0);
        widgets::line(
            ui.painter(),
            title,
            Align2::LEFT_CENTER,
            &text,
            font,
            colour,
        );
        widgets::say(ui, title, "title", &text);
    }

    /// The groups in order, what waits, the times that come and the headphones.
    pub(super) fn other_rows(&mut self, ui: &mut Ui) {
        for (place, group) in self.view.state.going.clone().into_iter().enumerate() {
            self.going(ui, place, group);
        }
        for (place, timer) in self.view.state.timers.clone().iter().enumerate() {
            self.timer(ui, place, timer);
        }
        for time in &self.view.state.times.clone() {
            self.next_time(ui, time);
        }
        if let Some(listening) = self.view.state.listening {
            self.headphones(ui, listening);
        }
    }

    fn strip_row(&self) -> f32 {
        if self.touch { TOUCH_ROW } else { ROW }
    }

    pub(super) fn playing(&self) -> Vec<Playing> {
        let voices = self.view.state.voices.iter();
        let entering = self.view.state.entering;
        let ends_with_go =
            |voice: &VoiceState| entering.is_some_and(|entering| entering.after == voice.voice);
        let loops = |voice: &VoiceState| voice.looping == Looping::Yes;
        let describe = |voice: &VoiceState| {
            let cue = self.view.show.cue(voice.cue)?;
            let span = self.view.span(voice.cue).filter(|(from, to)| to > from);
            let done = |(from, to): (f64, f64)| (voice.position_secs - from) / (to - from);
            Some(Playing {
                voice: voice.voice,
                cue: voice.cue,
                number: cue.number.clone(),
                name: name_of(cue),
                done: span.map(|span| done(span).clamp(0.0, 1.0) as f32),
                span,
                looping: voice.looping,
                time: match span {
                    // Nobody knows when it ends.
                    _ if voice.looping == Looping::Yes => "∞".to_owned(),
                    Some((_, end)) => widgets::remaining(end, voice.position_secs),
                    None => widgets::time(voice.position_secs),
                },
                played: span.map(|(from, to)| {
                    let done = (voice.position_secs - from).clamp(0.0, to - from);
                    format!("{} / {}", widgets::time(done), widgets::time(to - from))
                }),
                ending: self.ending(voice),
                stopping: voice.stopping,
                stop_left: voice.stop_left,
                paused: voice.paused && !voice.stopping,
                repeats: voice.repeats,
                // The next GO brings what comes at its end (R83).
                may_repeat: !ends_with_go(voice) && (cue.then != Then::AtGo || !loops(voice)),
            })
        };
        voices.filter_map(describe).collect()
    }

    /// Whether a voice is about to end (U21), and if this half second is lit.
    pub(super) fn ending(&self, voice: &VoiceState) -> Option<bool> {
        let before = f64::from(self.view.config.interface.end_warning_secs);
        if voice.looping == Looping::Yes || voice.paused || voice.repeats {
            return None;
        }
        let (_, end) = self.view.span(voice.cue).filter(|(from, to)| to > from)?;
        let left = (end - voice.position_secs).max(0.0);
        (left < before).then_some((left * 2.0) as u64 % 2 == 1)
    }

    /// The one that will end first, of those that end by themselves.
    pub(super) fn ends_first(&self) -> Option<Playing> {
        let left = |voice: &Playing| {
            let (from, to) = voice.span?;
            Some((to - from) * f64::from(1.0 - voice.done?))
        };
        let voices = self.playing().into_iter();
        let ends = voices.filter(|v| v.looping != Looping::Yes && left(v).is_some());
        ends.min_by(|a, b| left(a).unwrap_or(0.0).total_cmp(&left(b).unwrap_or(0.0)))
    }

    fn voice(&mut self, ui: &mut Ui, voice: &Playing) {
        let height = self.strip_row();
        let size = vec2(ui.available_width(), height);
        let (row, response) = ui.allocate_exact_size(size, Sense::hover());
        // Once more, pause and stop, always in the same places.
        let side = if self.touch { 44.0 } else { 38.0 };
        let stop = Rect::from_min_max(pos2(row.right() - side, row.top() + 3.0), row.max)
            .with_max_y(row.bottom() - 3.0);
        let pause = stop.translate(vec2(-side - 6.0, 0.0));
        let again = pause.translate(vec2(-side - 6.0, 0.0));
        let button = again;
        let time = Rect::from_min_max(
            pos2(button.left() - 100.0, row.top()),
            pos2(button.left() - 14.0, row.bottom()),
        );
        let names = (row.width() * 0.26).min(300.0);
        let mut name = Rect::from_min_size(row.min, vec2(names - 12.0, height));
        let painter = ui.painter();
        let left = Align2::LEFT_CENTER;
        if !voice.number.is_empty() {
            let font = theme::semibold(15.0);
            let width = widgets::line(painter, name, left, &voice.number, font, theme::TEXT);
            name.min.x = (name.min.x + width + 8.0).min(name.max.x);
        }
        widgets::line(
            painter,
            name,
            left,
            &voice.name,
            theme::font(15.0),
            theme::TEXT,
        );
        let meter = Rect::from_min_size(
            pos2(row.left() + names, row.center().y - 7.0),
            vec2(METER.min(row.width() * 0.14), 14.0),
        );
        if let Some(levels) = self.voice_meters.get(&voice.voice) {
            let who = format!("{} {}", voice.number, voice.name);
            let id = ui.scope_id().with(("meter", voice.voice));
            let response = ui.interact(meter, id, Sense::hover());
            level_bars(ui, meter, &response, who.trim(), levels);
        }
        let bar = Rect::from_min_max(
            pos2(meter.right() + 16.0, row.center().y - 5.0),
            pos2(time.left() - 10.0, row.center().y + 5.0),
        );
        // What it played, of how much. Its place does not depend on the time.
        let mut bar = bar;
        if let Some(played) = voice.played.as_deref() {
            // The light behind a time that ends goes over its edge.
            let right = time.left() - 12.0;
            let place =
                Rect::from_min_max(pos2(right - PLAYED, row.top()), pos2(right, time.bottom()));
            let (align, font) = (Align2::RIGHT_CENTER, theme::font(14.0));
            widgets::line(ui.painter(), place, align, played, font, theme::NEUTRAL_200);
            bar.max.x = place.left() - 6.0;
        }
        let bar = if voice.looping == Looping::No || voice.stopping {
            bar
        } else {
            self.leave_button(ui, row, bar, voice)
        };
        let painter = ui.painter().clone();
        let (colour, colours) = match voice.stopping || voice.paused {
            true => (theme::AMBER, &STOPS),
            false => (theme::ON_AIR_TEXT, &SOUNDS),
        };
        let tall = Rect::from_x_y_ranges(bar.x_range(), row.y_range().shrink(3.0));
        let done = voice.done.unwrap_or(0.0);
        let edge = bar.left() + bar.width() * done;
        if self.draw_shape(&painter, tall, voice.cue, done, colours) {
            painter.vline(edge, tall.y_range(), Stroke::new(1.0, theme::TEXT));
        } else {
            painter.rect_filled(bar, 0.0, theme::NEUTRAL_800);
            painter.rect_filled(bar.with_max_x(edge), 0.0, colour);
        }
        // A finger is too wide for it, and it would be by accident.
        let span = voice.span.filter(|_| !voice.stopping);
        if let Some(span) = span.filter(|_| self.view.rehearses()) {
            self.seek(ui, bar, voice, span);
        }
        self.time_left(ui, time, voice);
        self.tell_voice(&response, voice);

        if !voice.stopping {
            self.repeat_voice(ui, again, voice);
            self.pause_voice(ui, pause, voice);
        }

        self.stop_voice(ui, stop, voice);
    }

    /// What is left, which says when it is about to end (U21).
    pub(super) fn time_left(&self, ui: &Ui, time: Rect, voice: &Playing) {
        let painter = ui.painter();
        let font = theme::semibold(18.0);
        let right = Align2::RIGHT_CENTER;
        let colour = match voice.ending {
            Some(true) => {
                let lit = time.expand2(vec2(6.0, 0.0)).shrink2(vec2(0.0, 3.0));
                painter.rect_filled(lit, 0.0, theme::ON_AIR);
                theme::TEXT
            }
            Some(false) => theme::ON_AIR_TEXT,
            None if voice.paused => theme::AMBER_TEXT,
            None => theme::TEXT,
        };
        widgets::line(painter, time, right, &voice.time, font, colour);
    }

    pub(super) fn tell_voice(&self, response: &egui::Response, voice: &Playing) {
        let mut spoken = format!("{} {}, {}", voice.number, voice.name, voice.time);
        if voice.ending.is_some() {
            spoken = format!("{spoken}, {}", self.tr.t("voice-ending"));
        }
        if voice.paused {
            spoken = format!("{spoken}, {}", self.tr.t("row-paused"));
        }
        if let Some(played) = &voice.played {
            spoken = format!("{spoken}, {played}");
        }
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, spoken.trim())
        });
    }

    pub(super) fn stop_voice(&mut self, ui: &mut Ui, stop: Rect, voice: &Playing) {
        // The second press cuts it (R31).
        let (colour, says) = if voice.stopping {
            (theme::AMBER_TEXT, "voice-cut-cue")
        } else {
            (theme::NEUTRAL_200, "voice-stop-cue")
        };
        let response = ui.put(stop, egui::Button::new(""));
        widgets::sweep(ui.painter(), stop, voice.stop_left, theme::AMBER_TEXT);
        let sign = Sign::of_stop(
            self.view.config.stop.fade_ms,
            voice.stopping || voice.paused,
        );
        sign.paint(ui.painter(), stop.center(), SMALL, colour);
        let cue = self.view.show.cue(voice.cue).map(full_name);
        let says = self.tr.ta(says, &[("cue", &cue.unwrap_or_default())]);
        super::controls::named(&response, &says);
        if self.used(ui, &response) {
            self.command(Command::StopCue(voice.cue));
        }
    }

    /// It waits where it is, or goes on (U27).
    pub(super) fn pause_voice(&mut self, ui: &mut Ui, place: Rect, voice: &Playing) {
        let (sign, says, command) = match voice.paused {
            true => (
                Sign::Play,
                "voice-resume-cue",
                Command::ResumeCue(voice.cue),
            ),
            false => (Sign::Pause, "voice-pause-cue", Command::PauseCue(voice.cue)),
        };
        let mut button = egui::Button::new("");
        let mut colour = theme::NEUTRAL_200;
        if voice.paused {
            colour = theme::AMBER;
            if widgets::blink(ui) {
                colour = theme::AMBER_TEXT;
                button = button.fill(theme::AMBER_BG);
            }
        }
        let response = ui.put(place, button);
        sign.paint(ui.painter(), place.center(), SMALL, colour);
        let who = format!("{} {}", voice.number, voice.name);
        super::controls::named(&response, &self.tr.ta(says, &[("cue", who.trim())]));
        if self.used(ui, &response) {
            self.command(command);
        }
    }

    /// It is heard once more when it ends, or not (U51).
    pub(super) fn repeat_voice(&mut self, ui: &mut Ui, place: Rect, voice: &Playing) {
        let says = match voice.repeats {
            true => "voice-repeat-off-cue",
            false => "voice-repeat-cue",
        };
        let button = egui::Button::new(icon::REPEAT_ONCE).selected(voice.repeats);
        let response = ui.add_enabled_ui(voice.may_repeat, |ui| ui.put(place, button));
        let response = response.inner;
        let who = format!("{} {}", voice.number, voice.name);
        super::controls::named(&response, &self.tr.ta(says, &[("cue", who.trim())]));
        if voice.may_repeat && self.used(ui, &response) {
            self.command(Command::Repeat {
                cue: voice.cue,
                on: !voice.repeats,
            });
        }
    }

    /// A cue that will be fired, with what is left (U15).
    fn timer(&mut self, ui: &mut Ui, place: usize, timer: &TimerState) {
        let Some(cue) = self.view.show.cue(timer.cue) else {
            return;
        };
        let name = full_name(cue);
        let (what, left) = if timer.loading {
            (self.tr.t("timer-loading"), String::new())
        } else {
            let left = widgets::remaining(timer.left_secs, 0.0);
            let what = if timer.paused {
                "row-paused"
            } else {
                "timer-waits"
            };
            (self.tr.t(what), left)
        };
        let row = Aside {
            icon: icon::TIMER,
            what,
            time: left,
            button: self.tr.t("timer-cancel"),
            says: self.tr.ta("timer-cancel-cue", &[("cue", &name)]),
            next: None,
            name,
        };
        let used = ui.push_id(("timer", place), |ui| self.aside(ui, &row));
        if used.inner.is_some() {
            self.command(Command::StopCue(timer.cue));
        }
    }

    /// A cue that the clock will fire, and what is left (R104).
    fn next_time(&mut self, ui: &mut Ui, next: &NextTime) {
        let Some((cue, at)) = self
            .view
            .show
            .cue(next.cue)
            .and_then(|cue| Some((cue, cue.time()?)))
        else {
            return;
        };
        let name = full_name(cue);
        let at = widgets::day_time(at);
        let (what, button, says, command) = match next.cancelled {
            true => (
                "time-cancelled",
                "time-restore",
                "time-restore-cue",
                Command::RestoreTime(next.cue),
            ),
            false => (
                "row-at",
                "timer-cancel",
                "time-cancel-cue",
                Command::CancelTime(next.cue),
            ),
        };
        let row = Aside {
            icon: icon::CLOCK,
            what: self.tr.ta(what, &[("time", &at)]),
            time: widgets::time(next.left_secs.into()),
            button: self.tr.t(button),
            says: self.tr.ta(says, &[("cue", &name)]),
            next: None,
            name,
        };
        let used = ui.push_id(("time", next.cue), |ui| self.aside(ui, &row));
        if used.inner.is_some() {
            self.command(command);
        }
    }

    /// What the operator hears in the headphones (R58).
    fn headphones(&mut self, ui: &mut Ui, listening: ListenState) {
        let cue = self.view.show.cue(listening.cue);
        let row = Aside {
            icon: icon::HEADPHONES,
            what: self.tr.t("listen-on"),
            time: widgets::time(listening.position_secs),
            button: self.tr.t("listen-stop"),
            says: self.tr.t("listen-stop-long"),
            name: cue.map(full_name).unwrap_or_default(),
            next: None,
        };
        let used = ui.push_id("headphones", |ui| self.aside(ui, &row));
        if used.inner.is_some() {
            self.listen(None, None);
        }
    }

    /// What is on the screen, and its way to black (U32).
    pub(super) fn projected(&mut self, ui: &mut Ui, cue: CueId) {
        let name = self.view.show.cue(cue).map(full_name);
        let row = Aside {
            icon: icon::PROJECTOR_SCREEN,
            what: self.tr.t("row-shown"),
            time: String::new(),
            button: self.tr.t("screen-black"),
            says: self.tr.t("screen-black-more"),
            name: name.unwrap_or_default(),
            next: None,
        };
        let used = ui.push_id("projected", |ui| self.aside(ui, &row));
        if used.inner.is_some() {
            self.command(Command::Black);
        }
    }

    /// A group in order (R100).
    fn going(&mut self, ui: &mut Ui, place: usize, going: Going) {
        let Some(cue) = self.view.show.cue(going.group) else {
            return;
        };
        let name = full_name(cue);
        let now = going.cue.and_then(|cue| self.view.show.cue(cue));
        let row = Aside {
            icon: icon::QUEUE,
            what: now.map(full_name).unwrap_or_default(),
            time: format!("{}/{}", going.place, going.count),
            button: self.tr.t("voice-stop"),
            says: self.tr.ta("voice-stop-cue", &[("cue", &name)]),
            next: Some(self.tr.ta("group-next", &[("cue", &name)])),
            name,
        };
        let used = ui.push_id(("going", place), |ui| self.aside(ui, &row));
        match used.inner {
            Some(Used::Button) => self.command(Command::StopCue(going.group)),
            Some(Used::Next) => self.command(Command::NextIn(going.group)),
            None => {}
        }
    }

    fn aside(&mut self, ui: &mut Ui, aside: &Aside) -> Option<Used> {
        if self.has_column {
            return self.aside_card(ui, aside);
        }
        let height = self.strip_row();
        let size = vec2(ui.available_width(), height);
        let is_narrow = size.x < NARROW;
        let (row, response) = ui.allocate_exact_size(size, Sense::hover());
        let button = Rect::from_min_max(pos2(row.right() - 86.0, row.top() + 3.0), row.max)
            .with_max_y(row.bottom() - 3.0);
        let side = if self.touch { 44.0 } else { 34.0 };
        let next = Rect::from_min_max(
            pos2(button.left() - 6.0 - side, button.top()),
            pos2(button.left() - 6.0, button.bottom()),
        );
        let edge = match aside.next {
            Some(_) => next.left(),
            None => button.left(),
        };
        let time = Rect::from_min_max(
            pos2(edge - if is_narrow { 74.0 } else { 100.0 }, row.top()),
            pos2(edge - if is_narrow { 8.0 } else { 14.0 }, row.bottom()),
        );
        let (left, right) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
        let names = match is_narrow {
            true => time.left() - row.left() - 24.0,
            false => (row.width() * 0.26).min(300.0),
        };
        let who = Rect::from_min_size(row.min, vec2(names - 12.0, height));
        let painter = ui.painter();
        let text = theme::font(15.0);
        widgets::line(
            painter,
            who,
            left,
            &aside.name,
            text.clone(),
            theme::NEUTRAL_200,
        );
        let middle = Rect::from_min_max(
            pos2(row.left() + names, row.top()),
            pos2(time.left() - 10.0, row.bottom()),
        );
        let signed = match is_narrow {
            true => aside.icon.to_owned(),
            false => format!("{} {}", aside.icon, aside.what),
        };
        widgets::line(painter, middle, left, &signed, text, theme::NEUTRAL_400);
        let font = theme::semibold(18.0);
        widgets::line(painter, time, right, &aside.time, font, theme::NEUTRAL_200);
        self.aside_buttons(ui, aside, &response, button, next)
    }

    /// What it says and what can be done with it.
    pub(super) fn aside_buttons(
        &mut self,
        ui: &mut Ui,
        aside: &Aside,
        response: &egui::Response,
        button: Rect,
        next: Rect,
    ) -> Option<Used> {
        let spoken = format!("{}, {} {}", aside.name, aside.what, aside.time);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, spoken.trim())
        });
        let button = ui.put(button, egui::Button::new(&aside.button));
        super::controls::named(&button, &aside.says);
        if self.used(ui, &button) {
            return Some(Used::Button);
        }
        let says = aside.next.as_deref()?;
        let next = ui.put(next, egui::Button::new(icon::SKIP_FORWARD));
        super::controls::named(&next, says);
        self.used(ui, &next).then_some(Used::Next)
    }

    /// Leaves the loop, in place of the end of the progress (R38). Returns
    /// what is left of it.
    fn leave_button(&mut self, ui: &mut Ui, row: Rect, bar: Rect, voice: &Playing) -> Rect {
        let place = Rect::from_min_max(
            pos2(bar.right() - 126.0, row.top() + 3.0),
            pos2(bar.right(), row.bottom() - 3.0),
        );
        let going = voice.looping == Looping::Yes;
        let text = self.tr.t(if going { "voice-leave" } else { "voice-last" });
        self.leave_loop(ui, place, &text, voice);
        bar.with_max_x(place.left() - 12.0)
    }

    pub(super) fn leave_loop(&mut self, ui: &mut Ui, place: Rect, text: &str, voice: &Playing) {
        let going = voice.looping == Looping::Yes;
        let button = egui::Button::new(text);
        let response = ui.add_enabled_ui(going, |ui| ui.put(place, button)).inner;
        if going {
            let who = format!("{} {}", voice.number, voice.name);
            let says = self.tr.ta("voice-leave-cue", &[("cue", who.trim())]);
            super::controls::named(&response, &says);
            if self.used(ui, &response) {
                self.command(Command::LeaveLoop(voice.cue));
            }
        }
    }

    /// A click on the progress takes the cue there; a drag does not (U13).
    pub(super) fn seek(&mut self, ui: &Ui, bar: Rect, voice: &Playing, (from, to): (f64, f64)) {
        let id = ui.scope_id().with(("seek", voice.voice));
        let response = ui.interact(bar.expand2(vec2(0.0, 8.0)), id, Sense::click());
        let who = format!("{} {}", voice.number, voice.name);
        let says = self.tr.ta("voice-position", &[("cue", who.trim())]);
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &says));
        let part = |x: f32| f64::from((x - bar.left()) / bar.width().max(1.0));
        let secs = |x: f32| from + part(x) * (to - from);
        if let Some(at) = response
            .hover_pos()
            .filter(|at| bar.x_range().contains(at.x))
        {
            let line = bar.expand2(vec2(0.0, 4.0)).y_range();
            ui.painter()
                .vline(at.x, line, Stroke::new(2.0, theme::ACCENT_300));
            let text = widgets::time(secs(at.x));
            response.clone().on_hover_text_at_pointer(text);
        }
        let at = response
            .interact_pointer_pos()
            .filter(|_| response.clicked());
        if let Some(at) = at {
            let secs = secs(at.x).clamp(from, to);
            self.command(Command::Seek {
                cue: voice.cue,
                secs,
            });
        }
    }
}
