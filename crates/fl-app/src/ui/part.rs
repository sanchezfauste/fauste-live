//! The part of a file that a cue plays, on its waveform (U14).

use std::path::PathBuf;

use egui::{Align2, CursorIcon, DragValue, Rect, Sense, Stroke, Ui, pos2, vec2};
use fl_engine::wave::Wave;
use fl_model::{Channels, Command, CueId, CueKind, Loop, Part, SHORTEST_LOOP_MS};

use super::editor::time_field;
use super::screen::{Page, Request, Screen};
use super::view::full_name;
use super::{theme, widgets};

const HEIGHT: f32 = 190.0;
/// The strips where the marks are taken: those of the part above, and those of
/// the loop below, so that they never cover each other.
const STRIP: f32 = 18.0;
/// The shortest time that fills the whole width, in seconds.
const CLOSEST: f64 = 0.25;

/// The waveform of the page.
#[derive(Default)]
pub(super) struct Shape {
    file: PathBuf,
    channels: Option<Channels>,
    /// `None`: it is being read.
    wave: Option<Result<Wave, String>>,
    /// What is seen, in seconds.
    seen: Option<(f64, f64)>,
    /// The mark that is being dragged, and where it is.
    held: Option<(Mark, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Mark {
    Start,
    End,
    LoopStart,
    LoopEnd,
}

impl Mark {
    fn set(self, part: &mut Part, ms: u32) {
        match self {
            Self::Start => part.from_ms = ms,
            Self::End => part.to_ms = Some(ms),
            Self::LoopStart => {
                if let Some(looped) = &mut part.looped {
                    looped.from_ms = ms.min(looped.to_ms.saturating_sub(SHORTEST_LOOP_MS));
                }
            }
            Self::LoopEnd => {
                if let Some(looped) = &mut part.looped {
                    looped.to_ms = ms.max(looped.from_ms.saturating_add(SHORTEST_LOOP_MS));
                }
            }
        }
    }
}

fn secs(ms: u32) -> f64 {
    f64::from(ms) / 1000.0
}

fn millis(secs: f64) -> u32 {
    (secs.max(0.0) * 1000.0).round() as u32
}

impl Screen {
    pub(super) fn open_part(&mut self, cue: CueId) {
        self.page = Page::Part(cue);
    }

    /// The waveform of a file was read, or cannot be.
    pub fn set_wave(
        &mut self,
        file: &std::path::Path,
        channels: Option<&Channels>,
        wave: Result<Wave, String>,
    ) {
        if self.shape.file == file && self.shape.channels.as_ref() == channels {
            self.shape.wave = Some(wave);
        }
    }

    pub(super) fn part_page(&mut self, ui: &mut Ui, id: CueId) {
        let Some(cue) = self.view.show.cue(id).cloned() else {
            self.page = Page::List;
            return;
        };
        let CueKind::Audio(audio) = &cue.kind else {
            self.page = Page::List;
            return;
        };
        if self.shape.file != audio.file
            || self.shape.channels.as_ref() != audio.channels.as_deref()
        {
            self.shape = Shape {
                file: audio.file.clone(),
                channels: audio.channels.as_deref().cloned(),
                ..Shape::default()
            };
            self.ask(Request::Wave(
                audio.file.clone(),
                audio.channels.as_deref().cloned(),
            ));
        }
        let title = self.tr.ta("part-title", &[("cue", &full_name(&cue))]);
        self.page_title(ui, &title);
        let known = match &self.shape.wave {
            Some(Ok(wave)) => Some(wave.secs),
            _ => self.view.length(id),
        };
        let mut shown = audio.part.clone();
        if let Some((mark, ms)) = self.shape.held {
            mark.set(&mut shown, ms);
        }
        let length = known.unwrap_or_else(|| {
            let marks = [shown.from_ms, shown.to_ms.unwrap_or(0)];
            let last = shown.looped.map_or(0, |l| l.to_ms);
            secs(marks.into_iter().fold(last, u32::max)) + 10.0
        });
        self.waveform(ui, id, &audio.part, &shown, length);
        self.part_buttons(ui, id);
        self.when_open(ui, |s, ui| s.part_fields(ui, id, &shown, length));
        if shown.valid(known.map(|secs| (secs * 1000.0).ceil() as u32)) != shown {
            widgets::note(ui, &self.tr.t("part-invalid"));
        }
    }

    fn waveform(&mut self, ui: &mut Ui, id: CueId, old: &Part, part: &Part, length: f64) {
        // The bar that scrolls the page is over its right edge, and would take
        // the marks of the end.
        let size = vec2((ui.available_width() - 16.0).max(1.0), HEIGHT);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let name = self.tr.t("part-wave");
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, &name));
        let (from, to) = self.zoom(ui, rect, &response, length);
        let x = |at: f64| rect.left() + ((at - from) / (to - from)) as f32 * rect.width();
        let at = |x: f32| from + f64::from((x - rect.left()) / rect.width()) * (to - from);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, theme::BG);
        let start = secs(part.from_ms);
        let end = part.to_ms.map_or(length, secs);
        let plays = |from: f64, to: f64| {
            Rect::from_x_y_ranges(x(from)..=x(to).max(x(from)), rect.y_range())
        };
        if let Some(looped) = part.looped {
            let area = plays(secs(looped.from_ms), secs(looped.to_ms));
            painter.rect_filled(area, 0.0, theme::ACCENT_900);
        }
        let middle = rect.center().y;
        match &self.shape.wave {
            Some(Ok(wave)) => {
                let half = rect.height() / 2.0 - STRIP;
                for column in 0..rect.width() as usize {
                    let left = rect.left() + column as f32;
                    let (first, last) = (at(left), at(left + 1.0));
                    if first >= wave.secs {
                        break;
                    }
                    let [low, high] = wave.between(first, last);
                    let heard = first >= start && first < end;
                    let colour = if heard {
                        theme::ACCENT_400
                    } else {
                        theme::NEUTRAL_800
                    };
                    let y = |peak: i8| middle - f32::from(peak) / 127.0 * half;
                    let line = Stroke::new(1.0, colour);
                    painter.vline(left + 0.5, y(high) - 0.5..=y(low) + 0.5, line);
                }
            }
            other => {
                let text = match other {
                    Some(Err(error)) => format!("{} {error}", self.tr.t("file-broken")),
                    _ => self.tr.t("part-reading"),
                };
                let font = theme::font(15.0);
                let center = Align2::CENTER_CENTER;
                widgets::line(&painter, rect, center, &text, font, theme::NEUTRAL_400);
            }
        }
        let fade = Stroke::new(1.5, theme::AMBER_TEXT);
        let (top, bottom) = (rect.top() + STRIP, rect.bottom() - STRIP);
        for (low, high) in [
            (start, start + secs(part.fade_in_ms)),
            (end, end - secs(part.fade_out_ms)),
        ] {
            if low != high {
                painter.line_segment([pos2(x(low), bottom), pos2(x(high), top)], fade);
            }
        }
        if let Some(voice) = self.view.voice(id) {
            let line = Stroke::new(2.0, theme::ON_AIR_TEXT);
            painter.vline(x(voice.position_secs), rect.y_range(), line);
        }
        let listening = self.view.state.listening.filter(|now| now.cue == id);
        if let Some(now) = listening {
            let line = Stroke::new(2.0, theme::STANDBY_LIGHT);
            painter.vline(x(now.position_secs), rect.y_range(), line);
        }

        // A click takes the cue there; a drag of a mark does not.
        let pointer = response.interact_pointer_pos();
        if response.clicked()
            && listening.is_some()
            && let Some(pointer) = pointer
        {
            // In the headphones, whatever the audience hears.
            let secs = at(pointer.x).clamp(0.0, length);
            self.listen(Some(id), Some(secs));
        } else if response.clicked()
            && let Some(pointer) = pointer.filter(|_| self.view.rehearses())
            && self.view.voice(id).is_some()
        {
            let secs = at(pointer.x).clamp(0.0, length);
            self.command(Command::Seek { cue: id, secs });
        }
        let mut marks = vec![
            (Mark::Start, start, "part-start"),
            (Mark::End, end, "part-end"),
        ];
        if let Some(looped) = part.looped {
            marks.push((Mark::LoopStart, secs(looped.from_ms), "loop-start"));
            marks.push((Mark::LoopEnd, secs(looped.to_ms), "loop-end"));
        }
        for (mark, place, key) in marks {
            let ends = matches!(mark, Mark::End | Mark::LoopEnd);
            let of_loop = matches!(mark, Mark::LoopStart | Mark::LoopEnd);
            let place = x(place);
            if place < rect.left() - 1.0 || place > rect.right() + 1.0 {
                continue;
            }
            let colour = if of_loop {
                theme::STANDBY_LIGHT
            } else {
                theme::TEXT
            };
            painter.vline(place, rect.y_range(), Stroke::new(1.0, colour));
            let y = if of_loop {
                rect.bottom() - STRIP
            } else {
                rect.top()
            };
            // Its tab is inside of what it marks.
            let left = if ends { place - 14.0 } else { place };
            let tab = Rect::from_min_size(pos2(left, y), vec2(14.0, STRIP));
            painter.rect_filled(tab, 0.0, colour);
            let hand = ui.interact(
                tab.expand2(vec2(4.0, 0.0)),
                ui.scope_id().with(("mark", mark)),
                if self.view.is_locked() {
                    Sense::hover()
                } else {
                    Sense::drag()
                },
            );
            let says = format!("{}: {:.3} s", self.tr.t(key), at(place));
            hand.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, &says));
            let hand = hand.on_hover_cursor(CursorIcon::ResizeHorizontal);
            if hand.dragged()
                && let Some(pointer) = hand.interact_pointer_pos()
            {
                let there = at(pointer.x).clamp(0.0, length);
                self.shape.held = Some((mark, millis(there)));
            }
            if hand.drag_stopped()
                && let Some((mark, ms)) = self.shape.held.take()
            {
                // The whole drag is one step of undo.
                let mut new = old.clone();
                mark.set(&mut new, ms);
                self.change_part(id, new);
            }
        }
    }

    /// The wheel brings it near or far, around the pointer.
    fn zoom(&mut self, ui: &Ui, rect: Rect, over: &egui::Response, length: f64) -> (f64, f64) {
        let length = length.max(CLOSEST);
        let (mut from, mut to) = self.shape.seen.unwrap_or((0.0, length));
        if let Some(pointer) = over.hover_pos() {
            let scroll = ui.input(|i| i.smooth_scroll_delta());
            let wide = to - from;
            if scroll.y != 0.0 {
                let part = f64::from((pointer.x - rect.left()) / rect.width());
                let new = (wide * f64::from(-scroll.y / 200.0).exp()).clamp(CLOSEST, length);
                from += (wide - new) * part;
                to = from + new;
            }
            let aside = f64::from(scroll.x / rect.width()) * (to - from);
            (from, to) = (from - aside, to - aside);
        }
        let wide = (to - from).clamp(CLOSEST, length);
        from = from.clamp(0.0, length - wide);
        to = from + wide;
        self.shape.seen = (wide < length).then_some((from, to));
        (from, to)
    }

    fn part_buttons(&mut self, ui: &mut Ui, id: CueId) {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(self.tr.t("part-fit")).clicked() {
                self.shape.seen = None;
            }
            let plays = self.view.rehearses() && self.view.broken(id).is_none();
            let play = egui::Button::new(self.tr.t("part-play"));
            if ui.add_enabled(plays, play).clicked() {
                self.command(Command::Play(id));
            }
            if self.view.voice(id).is_some() && ui.button(self.tr.t("voice-stop")).clicked() {
                self.command(Command::StopCue(id));
            }
            self.listen_button(ui, id);
        });
        ui.add_space(6.0);
    }

    fn part_fields(&mut self, ui: &mut Ui, id: CueId, part: &Part, length: f64) {
        let mut new = part.clone();
        let label = |key: &str| self.tr.t(key);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 22.0;
            ui.vertical(|ui| {
                if let Some(ms) = time_field(ui, &label("part-start"), part.from_ms) {
                    new.from_ms = ms;
                }
                if let Some(ms) = time_field(ui, &label("part-fade-in"), part.fade_in_ms) {
                    new.fade_in_ms = ms;
                }
            });
            ui.vertical(|ui| {
                let end = part.to_ms.unwrap_or_else(|| millis(length));
                if let Some(ms) = time_field(ui, &label("part-end"), end) {
                    new.to_ms = Some(ms);
                }
                if let Some(ms) = time_field(ui, &label("part-fade-out"), part.fade_out_ms) {
                    new.fade_out_ms = ms;
                }
                let mut whole = part.to_ms.is_none();
                if ui.checkbox(&mut whole, label("part-to-end")).changed() {
                    new.to_ms = (!whole).then(|| millis(length));
                }
            });
            ui.vertical(|ui| {
                let mut on = part.looped.is_some();
                if ui.checkbox(&mut on, label("loop-on")).changed() {
                    new.looped = on.then(|| Loop {
                        from_ms: part.from_ms,
                        // Never past the end, not even by a rounding.
                        to_ms: part.to_ms.unwrap_or((length * 1000.0) as u32),
                        times: None,
                    });
                }
                let Some(looped) = &mut new.looped else {
                    return;
                };
                if let Some(ms) = time_field(ui, &label("loop-start"), looped.from_ms) {
                    looped.from_ms = ms;
                }
                if let Some(ms) = time_field(ui, &label("loop-end"), looped.to_ms) {
                    looped.to_ms = ms;
                }
            });
            ui.vertical(|ui| {
                let Some(looped) = &mut new.looped else {
                    return;
                };
                let mut forever = looped.times.is_none();
                if ui.checkbox(&mut forever, label("loop-forever")).changed() {
                    looped.times = (!forever).then_some(2);
                }
                if let Some(times) = &mut looped.times {
                    let name = widgets::field_label(ui, &label("loop-times"));
                    ui.add(DragValue::new(times).range(1..=9999).speed(0.05))
                        .labelled_by(name);
                }
            });
        });
        if self.shape.held.is_none() && new != *part {
            self.change_part(id, new);
        }
        widgets::note(ui, &self.tr.t("part-help"));
    }

    fn change_part(&mut self, id: CueId, part: Part) {
        self.change_audio(id, |audio| audio.part = part);
    }
}
