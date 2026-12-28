//! What sounds, and the level of the outputs. Its height never changes.

use egui::{Align2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::{Looping, TimerState};
use fl_engine::listen::ListenState;
use fl_model::{Command, CueId, VoiceId};

use super::compact::Size;
use super::screen::Screen;
use super::shape::Colours;
use super::view::{Link, full_name, name_of};
use super::{theme, widgets};

const ROW: f32 = 32.0;
/// The same for a finger.
const TOUCH_ROW: f32 = 46.0;
/// A narrower strip has no meter for each cue.
const NARROW: f32 = 560.0;
/// The width of a meter.
const METER: f32 = 150.0;
/// The bottom of the meters, in decibels.
const FLOOR: f32 = -60.0;
/// How fast a level falls, in decibels per second.
const FALL: f32 = 30.0;

const SOUNDS: Colours = Colours {
    played: [theme::ON_AIR, theme::ON_AIR_TEXT],
    left: [theme::NEUTRAL_700, theme::NEUTRAL_500],
};
const STOPS: Colours = Colours {
    played: [theme::AMBER_HOVER, theme::AMBER],
    ..SOUNDS
};

struct Playing {
    voice: VoiceId,
    cue: CueId,
    number: String,
    name: String,
    /// What is played, from 0 to 1.
    done: Option<f32>,
    /// Where it starts and ends in its file, when it is known.
    span: Option<(f64, f64)>,
    looping: Looping,
    time: String,
    stopping: bool,
}

/// A row of something that is not a voice of the show.
struct Aside {
    icon: &'static str,
    name: String,
    what: String,
    time: String,
    button: String,
    says: String,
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
        let listening = self.view.state.listening;
        let dt = ui.input(|i| i.stable_dt).min(0.5);
        let levels = self.view.state.voices.iter().map(|voice| {
            let before = self.voice_meters.get(&voice.voice);
            (voice.voice, fall(before, &voice.peaks, dt))
        });
        self.voice_meters = levels.collect();
        let mut title = Rect::from_min_size(inside.min, vec2(inside.width(), 16.0));
        // Where there is no room, the levels are beside the title.
        let is_low = inside.height() < self.strip_row() + 40.0;
        if is_low {
            title.max.x = inside.center().x - 8.0;
        }
        // The other computer may go on with its show.
        let unknown = self.view.controls.is_some() && self.view.link != Link::Ready;
        let (mut text, colour) = if unknown {
            (self.tr.t("sounding-unknown"), theme::AMBER_TEXT)
        } else if voices.is_empty() {
            (self.tr.t("sounding-none"), theme::NEUTRAL_500)
        } else {
            (self.tr.tn("sounding", voices.len()), theme::ON_AIR_TEXT)
        };
        if !timers.is_empty() {
            text = format!("{text} · {}", self.tr.tn("waiting", timers.len()));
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

        let meters = match is_low {
            true => title
                .with_min_x(title.right() + 8.0)
                .with_max_x(inside.right()),
            false => Rect::from_min_max(pos2(inside.left(), inside.bottom() - 18.0), inside.max),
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
        widgets::say(ui, title, "title", &text);
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ScrollArea::vertical()
                .id_salt("voices")
                .auto_shrink(false)
                .min_scrolled_height(0.0)
                .show_rows(
                    ui,
                    self.strip_row(),
                    voices.len() + timers.len() + usize::from(listening.is_some()),
                    |ui, range| {
                        let is_last = range.end > voices.len() + timers.len();
                        let first = range.start.saturating_sub(voices.len());
                        let last = range.end.saturating_sub(voices.len());
                        let range = range.start.min(voices.len())..range.end.min(voices.len());
                        for voice in voices.get(range).unwrap_or_default() {
                            self.voice(ui, voice);
                        }
                        for (place, timer) in timers.iter().enumerate().take(last).skip(first) {
                            self.timer(ui, place, timer);
                        }
                        if let Some(listening) = listening.filter(|_| is_last) {
                            self.headphones(ui, listening);
                        }
                    },
                );
        });
        self.meters(ui, meters);
    }

    fn strip_row(&self) -> f32 {
        if self.touch { TOUCH_ROW } else { ROW }
    }

    fn playing(&self) -> Vec<Playing> {
        let voices = self.view.state.voices.iter();
        let describe = |voice: &fl_engine::director::VoiceState| {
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
                stopping: voice.stopping,
            })
        };
        voices.filter_map(describe).collect()
    }

    fn voice(&mut self, ui: &mut Ui, voice: &Playing) {
        let height = self.strip_row();
        let size = vec2(ui.available_width(), height);
        let is_narrow = size.x < NARROW;
        let (row, response) = ui.allocate_exact_size(size, Sense::hover());
        let button = Rect::from_min_max(pos2(row.right() - 86.0, row.top() + 3.0), row.max)
            .with_max_y(row.bottom() - 3.0);
        let time = Rect::from_min_max(
            pos2(
                button.left() - if is_narrow { 74.0 } else { 100.0 },
                row.top(),
            ),
            pos2(
                button.left() - if is_narrow { 8.0 } else { 14.0 },
                row.bottom(),
            ),
        );
        let names = match is_narrow {
            // The progress is under the name, and the way out of a loop beside.
            true if voice.looping == Looping::No => time.left() - row.left(),
            true => time.left() - row.left() - 58.0,
            false => (row.width() * 0.26).min(300.0),
        };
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
        if let Some(levels) = self.voice_meters.get(&voice.voice).filter(|_| !is_narrow) {
            let who = format!("{} {}", voice.number, voice.name);
            let id = ui.scope_id().with(("meter", voice.voice));
            let response = ui.interact(meter, id, Sense::hover());
            level_bars(ui, meter, &response, who.trim(), levels);
        }
        let bar = Rect::from_min_max(
            pos2(meter.right() + 16.0, row.center().y - 5.0),
            pos2(time.left() - 10.0, row.center().y + 5.0),
        );
        let bar = if is_narrow {
            if voice.looping != Looping::No && !voice.stopping {
                let place = Rect::from_min_max(
                    pos2(row.left() + names - 4.0, row.top() + 3.0),
                    pos2(time.left(), row.bottom() - 3.0),
                );
                self.leave_loop(ui, place, icon::SIGN_OUT, voice);
            }
            Rect::from_min_max(
                pos2(row.left(), row.bottom() - 4.0),
                pos2(row.left() + names - 12.0, row.bottom() - 1.0),
            )
        } else if voice.looping == Looping::No || voice.stopping {
            bar
        } else {
            self.leave_button(ui, row, bar, voice)
        };
        let painter = ui.painter().clone();
        let (colour, colours) = match voice.stopping {
            true => (theme::AMBER, &STOPS),
            false => (theme::ON_AIR_TEXT, &SOUNDS),
        };
        let tall = Rect::from_x_y_ranges(bar.x_range(), row.y_range().shrink(3.0));
        let done = voice.done.unwrap_or(0.0);
        let edge = bar.left() + bar.width() * done;
        if !is_narrow && self.draw_shape(&painter, tall, voice.cue, done, colours) {
            painter.vline(edge, tall.y_range(), Stroke::new(1.0, theme::TEXT));
        } else {
            painter.rect_filled(bar, 0.0, theme::NEUTRAL_800);
            painter.rect_filled(bar.with_max_x(edge), 0.0, colour);
        }
        // A finger is too wide for it, and it would be by accident.
        let span = voice.span.filter(|_| !voice.stopping && !is_narrow);
        if let Some(span) = span.filter(|_| self.view.rehearses()) {
            self.seek(ui, bar, voice, span);
        }
        let painter = ui.painter();
        let font = theme::semibold(18.0);
        let right = Align2::RIGHT_CENTER;
        widgets::line(painter, time, right, &voice.time, font, theme::TEXT);
        let spoken = format!("{} {}, {}", voice.number, voice.name, voice.time);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, spoken.trim())
        });

        // The second press cuts it (R31).
        let (text, says) = if voice.stopping {
            (self.tr.t("voice-cut"), "voice-cut-cue")
        } else {
            (self.tr.t("voice-stop"), "voice-stop-cue")
        };
        let response = ui.put(button, egui::Button::new(text));
        let cue = self.view.show.cue(voice.cue).map(full_name);
        let says = self.tr.ta(says, &[("cue", &cue.unwrap_or_default())]);
        super::controls::named(&response, &says);
        if self.used(ui, &response) {
            self.command(Command::StopCue(voice.cue));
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
            (self.tr.t("timer-waits"), left)
        };
        let row = Aside {
            icon: icon::TIMER,
            what,
            time: left,
            button: self.tr.t("timer-cancel"),
            says: self.tr.ta("timer-cancel-cue", &[("cue", &name)]),
            name,
        };
        if ui
            .push_id(("timer", place), |ui| self.aside(ui, &row))
            .inner
        {
            self.command(Command::StopCue(timer.cue));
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
        };
        if ui.push_id("headphones", |ui| self.aside(ui, &row)).inner {
            self.listen(None, None);
        }
    }

    /// Returns whether its button was used.
    fn aside(&mut self, ui: &mut Ui, aside: &Aside) -> bool {
        let height = self.strip_row();
        let size = vec2(ui.available_width(), height);
        let is_narrow = size.x < NARROW;
        let (row, response) = ui.allocate_exact_size(size, Sense::hover());
        let button = Rect::from_min_max(pos2(row.right() - 86.0, row.top() + 3.0), row.max)
            .with_max_y(row.bottom() - 3.0);
        let time = Rect::from_min_max(
            pos2(button.left() - 100.0, row.top()),
            pos2(button.left() - 14.0, row.bottom()),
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
        let spoken = format!("{}, {} {}", aside.name, aside.what, aside.time);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, spoken.trim())
        });
        let button = ui.put(button, egui::Button::new(&aside.button));
        super::controls::named(&button, &aside.says);
        self.used(ui, &button)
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

    fn leave_loop(&mut self, ui: &mut Ui, place: Rect, text: &str, voice: &Playing) {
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
    fn seek(&mut self, ui: &Ui, bar: Rect, voice: &Playing, (from, to): (f64, f64)) {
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

    fn meters(&mut self, ui: &mut Ui, rect: Rect) {
        let dt = ui.input(|i| i.stable_dt).min(0.5);
        let outputs = self.view.state.outputs.iter();
        let names: std::collections::HashMap<_, _> = self
            .view
            .show
            .outputs
            .iter()
            .map(|output| (output.id, output.name.clone()))
            .collect();
        let mut meters = std::collections::HashMap::new();
        let mut falling = false;
        let builder = egui::UiBuilder::new().max_rect(rect);
        let lost = self.tr.t("output-lost");
        let old = &self.meters;
        let shown: Vec<_> = outputs
            .map(|state| {
                let levels = fall(old.get(&state.output), &state.peaks, dt);
                falling |= levels.iter().any(|level| *level > FLOOR);
                meters.insert(state.output, levels.clone());
                let name = names.get(&state.output).cloned().unwrap_or_default();
                (name, state.lost, levels)
            })
            .collect();
        ui.scope_builder(builder, |ui| {
            // Nothing here is touched, so it is not as tall as a finger.
            ui.spacing_mut().interact_size.y = rect.height();
            let area = ScrollArea::horizontal()
                .id_salt("meters")
                .auto_shrink(false);
            area.show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (name, is_lost, levels) in shown {
                        meter(ui, &name, is_lost.then_some(&*lost), &levels);
                    }
                });
            });
        });
        self.meters = meters;
        // While something sounds the states of the engine draw it.
        if falling && self.view.state.voices.is_empty() {
            let frame = std::time::Duration::from_millis(33);
            ui.ctx().request_repaint_after(frame);
        }
    }
}

/// The levels to show, in decibels: they rise at once and fall slowly.
fn fall(before: Option<&Vec<f32>>, peaks: &[f32], dt: f32) -> Vec<f32> {
    let level = |(channel, peak): (usize, &f32)| {
        let new = 20.0 * peak.max(1.0e-6).log10();
        let before = before.and_then(|levels| levels.get(channel)).copied();
        new.max(before.unwrap_or(FLOOR) - FALL * dt).max(FLOOR)
    };
    peaks.iter().enumerate().map(level).collect()
}

fn meter(ui: &mut Ui, name: &str, lost: Option<&str>, levels: &[f32]) {
    let text = match lost {
        Some(lost) => format!("{} {name}: {lost}", icon::WARNING),
        None => name.to_owned(),
    };
    let colour = if lost.is_some() {
        theme::AMBER_TEXT
    } else {
        theme::NEUTRAL_200
    };
    ui.label(
        egui::RichText::new(text)
            .font(theme::font(13.0))
            .color(colour),
    );
    let (rect, response) = ui.allocate_exact_size(vec2(METER, 14.0), Sense::hover());
    level_bars(ui, rect, &response, name, levels);
    ui.add_space(18.0);
}

/// A bar for each channel.
fn level_bars(ui: &Ui, rect: Rect, response: &egui::Response, name: &str, levels: &[f32]) {
    let loudest = levels.iter().copied().fold(FLOOR, f32::max);
    let spoken = format!("{name}: {loudest:.0} dB");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Meter, true, &spoken));
    let height = rect.height() / levels.len().max(1) as f32;
    for (channel, level) in levels.iter().enumerate() {
        let top = rect.top() + channel as f32 * height;
        let size = vec2(rect.width(), (height - 1.0).max(1.0));
        let bar = Rect::from_min_size(pos2(rect.left(), top), size);
        ui.painter().rect_filled(bar, 0.0, theme::NEUTRAL_800);
        let at = |db: f32| bar.left() + bar.width() * ((db - FLOOR) / -FLOOR).clamp(0.0, 1.0);
        for (from, to, colour) in [
            (FLOOR, -18.0, theme::METER_NORMAL),
            (-18.0, -6.0, theme::METER_WARNING),
            (-6.0, 0.0, theme::METER_DANGER),
        ] {
            if *level > from {
                let part = bar.with_min_x(at(from)).with_max_x(at(level.min(to)));
                ui.painter().rect_filled(part, 0.0, colour);
            }
        }
    }
}
