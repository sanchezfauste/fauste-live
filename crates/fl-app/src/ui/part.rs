//! The part of a file that a cue plays, on its waveform (U14).

use egui::{Align2, CursorIcon, DragValue, Rect, Sense, Stroke, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_model::{
    Command, CueId, CueKind, DRAWN_SILENCE_DB, Level, Loop, MOST_LOOPS, Part, Point,
    SHORTEST_LOOP_MS, drawn_db, drawn_gain,
};

use crate::shapes::Subject;

use super::controls::named;
use super::editor::time_field;
use super::fader;
use super::screen::{Page, Screen, Selected};
use super::view::full_name;
use super::{theme, widgets};

const HEIGHT: f32 = 190.0;
/// The strips where the marks are taken: those of the part above, and those of
/// the loop below, so that they never cover each other.
const STRIP: f32 = 18.0;
/// What the window of a cue leaves to its details, and how wide it is.
const DETAILS: f32 = 364.0;
const NARROWEST: f32 = 560.0;
const WIDEST: f32 = 960.0;
/// The shortest time that fills the whole width, in seconds.
const CLOSEST: f64 = 0.25;

/// What the page shows of the waveform.
#[derive(Default)]
pub(super) struct Seen {
    /// Of what file.
    subject: Option<Subject>,
    /// From where to where, in seconds.
    seen: Option<(f64, f64)>,
    /// The mark that is being dragged, and where it is.
    held: Option<(Mark, u32)>,
    /// The point that is being dragged, and where it is.
    moved: Option<(usize, Point)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Mark {
    Start,
    End,
    LoopStart(usize),
    LoopEnd(usize),
}

impl Mark {
    fn set(self, part: &mut Part, ms: u32) {
        match self {
            Self::Start => part.from_ms = ms,
            Self::End => part.to_ms = Some(ms),
            // Never over the loop at its side (R147).
            Self::LoopStart(index) => {
                let before = index.checked_sub(1).and_then(|i| part.loops.get(i));
                let first = before.map_or(0, |before| before.to_ms);
                if let Some(looped) = part.loops.get_mut(index) {
                    let last = looped.to_ms.saturating_sub(SHORTEST_LOOP_MS);
                    looped.from_ms = ms.max(first).min(last);
                }
            }
            Self::LoopEnd(index) => {
                let after = part.loops.get(index.saturating_add(1));
                let last = after.map_or(u32::MAX, |after| after.from_ms);
                if let Some(looped) = part.loops.get_mut(index) {
                    let first = looped.from_ms.saturating_add(SHORTEST_LOOP_MS);
                    looped.to_ms = ms.min(last).max(first);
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

/// Where another loop fits: the longest time without one.
fn free_time(part: &Part, end_ms: u32) -> Option<(u32, u32)> {
    let mut free = Vec::new();
    let mut from = part.from_ms;
    for looped in &part.loops {
        free.push((from, looped.from_ms));
        from = from.max(looped.to_ms);
    }
    free.push((from, end_ms));
    let long = |(from, to): &(u32, u32)| to.saturating_sub(*from);
    let fits = free
        .into_iter()
        .filter(|time| long(time) >= SHORTEST_LOOP_MS);
    // The first one of those that are as long.
    fits.rev().max_by_key(long)
}

/// A moment that keeps a point between its neighbours.
fn between(points: &[Point], index: usize, at_ms: u32) -> u32 {
    let at = |index: Option<usize>| points.get(index?).map(|point| point.at_ms);
    let first = at(index.checked_sub(1)).map_or(0, |before| before.saturating_add(1));
    let last = at(index.checked_add(1)).map_or(u32::MAX, |after| after.saturating_sub(1));
    at_ms.min(last).max(first)
}

fn x_of(rect: Rect, (from, to): (f64, f64), secs: f64) -> f32 {
    rect.left() + ((secs - from) / (to - from)) as f32 * rect.width()
}

/// Where a level is on the waveform: 0 dB above, and silence below.
fn y_of(rect: Rect, db: f32) -> f32 {
    let down = db.clamp(DRAWN_SILENCE_DB, 0.0) / DRAWN_SILENCE_DB;
    let (top, bottom) = (rect.top() + STRIP, rect.bottom() - STRIP);
    top + down * (bottom - top)
}

fn level_at(rect: Rect, y: f32) -> Level {
    let (top, bottom) = (rect.top() + STRIP, rect.bottom() - STRIP);
    let down = ((y - top) / (bottom - top)).clamp(0.0, 1.0);
    // In steps of 0.1 dB, as every other level.
    let db = (down * DRAWN_SILENCE_DB * 10.0).round() / 10.0;
    if db <= DRAWN_SILENCE_DB {
        Level::OFF
    } else {
        Level::new(db)
    }
}

/// What is configured of an audio cue, in parts (U42).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tab {
    /// What it plays of its file.
    Part,
    Outputs,
    Picture,
    /// What it does to the others.
    Others,
}

impl Screen {
    pub(super) fn open_part(&mut self, cue: CueId) {
        self.page = Page::Part(cue);
    }

    /// Over the list, and never over the controls, the notices or what
    /// sounds, which are out of `free`. It stops nothing: GO is there.
    pub(super) fn part_window(&mut self, ctx: &egui::Context, free: Rect) {
        let Page::Part(id) = self.page else { return };
        // It is of the cue that is selected, whichever it is now.
        let id = match self.selected {
            Some(Selected::Cue(cue)) if self.several().is_none() => cue,
            _ => id,
        };
        let is_audio = |cue: &fl_model::Cue| cue.file().is_some();
        if !self.view.show.cue(id).is_some_and(is_audio) {
            self.page = Page::List;
            return;
        }
        self.page = Page::Part(id);
        let free = free.shrink2(vec2(12.0, 10.0));
        let frame = egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::ACCENT_300))
            .inner_margin(14.0);
        let around = frame.total_margin().sum();
        // The details stay in view, at its right.
        let wide = (free.width() - DETAILS).clamp(NARROWEST, WIDEST);
        let size = vec2(wide.min(free.width()), free.height()) - around;
        egui::Window::new("cue-window")
            .title_bar(false)
            .collapsible(false)
            .frame(frame)
            .default_pos(free.min)
            .default_size(size)
            .min_width(NARROWEST.min(free.width()) - around.x)
            .max_size(free.size() - around)
            .constrain_to(free)
            .show(ctx, |ui| {
                self.part_title(ui, id);
                egui::ScrollArea::vertical()
                    .id_salt("part")
                    .auto_shrink(false)
                    .show(ui, |ui| self.part_page(ui, id));
            });
    }

    fn part_title(&mut self, ui: &mut Ui, id: CueId) {
        let name = self.view.show.cue(id).map(full_name).unwrap_or_default();
        let title = self.tr.ta("part-title", &[("cue", &name)]);
        ui.horizontal(|ui| {
            let right = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(right, |ui| {
                let close = ui.button(icon::X);
                named(&close, &self.tr.t("part-close"));
                if close.clicked() {
                    self.page = Page::List;
                }
                let left = egui::Layout::left_to_right(egui::Align::Center);
                ui.with_layout(left, |ui| {
                    let title = egui::RichText::new(title).font(theme::semibold(16.0));
                    ui.add(egui::Label::new(title).truncate());
                });
            });
        });
        ui.add_space(4.0);
    }

    fn part_tabs(&mut self, ui: &mut Ui, is_video: bool) {
        let tabs = [
            (Tab::Part, "tab-part"),
            (Tab::Outputs, "tab-outputs"),
            (Tab::Picture, "tab-picture"),
            (Tab::Others, "tab-others"),
        ];
        if self.tab == Tab::Picture && !is_video {
            self.tab = Tab::Part;
        }
        ui.horizontal_wrapped(|ui| {
            for (tab, key) in tabs {
                if tab == Tab::Picture && !is_video {
                    continue;
                }
                let text = self.tr.t(key);
                if ui.selectable_label(self.tab == tab, text).clicked() {
                    self.tab = tab;
                }
            }
        });
        ui.add_space(8.0);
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
        let subject = self.subject(id);
        if self.shape.subject != subject {
            self.shape = Seen {
                subject,
                ..Seen::default()
            };
        }
        if !self.shows_list() {
            let title = self.tr.ta("part-title", &[("cue", &full_name(&cue))]);
            self.page_title(ui, &title);
        }
        let is_video = audio.picture.is_some() || fl_video::is_video(&audio.file);
        self.part_tabs(ui, is_video);
        if self.tab != Tab::Part {
            self.when_open(ui, |s, ui| {
                // A level is not easier to take on a longer line.
                ui.set_max_width(560.0);
                match s.tab {
                    Tab::Outputs => s.outputs_editor(ui, id, audio),
                    Tab::Picture => s.picture_editor(ui, id, audio),
                    _ => s.others_editor(ui, id, audio),
                }
            });
            return;
        }
        let known = match self.shape_of(id) {
            Some(Ok(shape)) => Some(shape.secs),
            _ => self.view.length(id),
        };
        let mut shown = audio.part.clone();
        if let Some((mark, ms)) = self.shape.held {
            mark.set(&mut shown, ms);
        }
        if let Some((index, point)) = self.shape.moved
            && let Some(own) = shown.points.get_mut(index)
        {
            *own = point;
        }
        let length = known.unwrap_or_else(|| {
            let marks = [shown.from_ms, shown.to_ms.unwrap_or(0)];
            let last = shown.loops.iter().map(|l| l.to_ms).max().unwrap_or(0);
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
        for looped in &part.loops {
            let area = plays(secs(looped.from_ms), secs(looped.to_ms));
            painter.rect_filled(area, 0.0, theme::ACCENT_900);
        }
        let middle = rect.center().y;
        match self.shape_of(id) {
            Some(Ok(wave)) => {
                let half = rect.height() / 2.0 - STRIP;
                for column in 0..rect.width() as usize {
                    let left = rect.left() + column as f32;
                    let (first, last) = (at(left), at(left + 1.0));
                    if first >= wave.secs {
                        break;
                    }
                    // As it is heard, with the level that is drawn.
                    let gain = drawn_gain(&part.points, first * 1000.0);
                    let [low, high, level] = wave.between(first, last);
                    let heard = first >= start && first < end;
                    let (colour, body) = if heard {
                        (theme::ACCENT, theme::ACCENT_300)
                    } else {
                        (theme::NEUTRAL_800, theme::NEUTRAL_700)
                    };
                    let y = |peak: i8| middle - f32::from(peak) / 127.0 * half * gain;
                    let line = Stroke::new(1.0, colour);
                    painter.vline(left + 0.5, y(high) - 0.5..=y(low) + 0.5, line);
                    // The level is the body, as in any other place.
                    let line = Stroke::new(1.0, body);
                    painter.vline(left + 0.5, y(level)..=y(-level), line);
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
        self.draw_level(&painter, rect, part, (from, to));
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
        if response.double_clicked()
            && !self.view.is_locked()
            && let Some(pointer) = pointer
        {
            let at_ms = millis(at(pointer.x).clamp(0.0, length));
            self.add_point(id, old, at_ms, level_at(rect, pointer.y));
        }
        self.drag_points(ui, rect, id, old, part, (from, to));
        let mut marks = vec![
            (Mark::Start, start, self.tr.t("part-start")),
            (Mark::End, end, self.tr.t("part-end")),
        ];
        for (index, looped) in part.loops.iter().enumerate() {
            let name = |key: &str| self.tr.ta(key, &[("n", &(index + 1).to_string())]);
            let from = secs(looped.from_ms);
            marks.push((Mark::LoopStart(index), from, name("loop-start")));
            marks.push((Mark::LoopEnd(index), secs(looped.to_ms), name("loop-end")));
        }
        for (mark, place, name) in marks {
            let ends = matches!(mark, Mark::End | Mark::LoopEnd(_));
            let of_loop = matches!(mark, Mark::LoopStart(_) | Mark::LoopEnd(_));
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
            let says = format!("{name}: {:.3} s", at(place));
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
            let trims = !self.view.is_locked() && matches!(self.shape_of(id), Some(Ok(_)));
            let trim = egui::Button::new(self.tr.t("trim-cue"));
            if ui.add_enabled(trims, trim).clicked() {
                self.trim(&[id]);
            }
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
        });
        widgets::note(ui, &self.tr.t("part-help"));
        self.loop_fields(ui, &mut new, length);
        self.point_fields(ui, &mut new, length);
        if self.shape.held.is_none() && self.shape.moved.is_none() && new != *part {
            self.change_part(id, new);
        }
    }

    /// Each loop in figures.
    fn loop_fields(&self, ui: &mut Ui, part: &mut Part, length: f64) {
        widgets::subheading(ui, &self.tr.t("loops-title"));
        let mut gone = None;
        let mut moved = None;
        for (index, looped) in part.loops.iter_mut().enumerate() {
            let n = (index + 1).to_string();
            let name = |key: &str| self.tr.ta(key, &[("n", &n)]);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 22.0;
                ui.vertical(|ui| {
                    if let Some(ms) = time_field(ui, &name("loop-start"), looped.from_ms) {
                        moved = Some((Mark::LoopStart(index), ms));
                    }
                });
                ui.vertical(|ui| {
                    if let Some(ms) = time_field(ui, &name("loop-end"), looped.to_ms) {
                        moved = Some((Mark::LoopEnd(index), ms));
                    }
                });
                ui.vertical(|ui| {
                    let mut forever = looped.times.is_none();
                    let text = name("loop-forever");
                    if ui.checkbox(&mut forever, text).changed() {
                        looped.times = (!forever).then_some(2);
                    }
                    if let Some(times) = &mut looped.times {
                        let label = widgets::field_label(ui, &name("loop-times"));
                        ui.add(DragValue::new(times).range(1..=9999).speed(0.05))
                            .labelled_by(label);
                    }
                });
                let remove = ui.button(icon::X);
                named(&remove, &name("loop-remove"));
                if remove.clicked() {
                    gone = Some(index);
                }
            });
        }
        if let Some((mark, ms)) = moved {
            mark.set(part, ms);
        }
        if let Some(index) = gone {
            part.loops.remove(index);
        }
        // Never past the end, not even by a rounding.
        let end_ms = part.to_ms.unwrap_or((length * 1000.0) as u32);
        let free = free_time(part, end_ms).filter(|_| part.loops.len() < MOST_LOOPS);
        let add = egui::Button::new(self.tr.t("loop-add"));
        if ui.add_enabled(free.is_some(), add).clicked()
            && let Some((from_ms, to_ms)) = free
        {
            let place = part.loops.partition_point(|l| l.from_ms < from_ms);
            let times = None;
            let new = Loop {
                from_ms,
                to_ms,
                times,
            };
            part.loops.insert(place, new);
        }
        widgets::note(ui, &self.tr.t("loops-help"));
    }

    fn draw_level(&self, painter: &egui::Painter, rect: Rect, part: &Part, seen: (f64, f64)) {
        if part.points.is_empty() {
            return;
        }
        let place = |at_ms: f64| {
            let db = drawn_db(&part.points, at_ms);
            pos2(x_of(rect, seen, at_ms / 1000.0), y_of(rect, db))
        };
        let mut line = vec![place(seen.0 * 1000.0)];
        for point in &part.points {
            let at = secs(point.at_ms);
            if at > seen.0 && at < seen.1 {
                let x = x_of(rect, seen, at);
                line.push(pos2(x, y_of(rect, point.level.db())));
            }
        }
        line.push(place(seen.1 * 1000.0));
        painter.line(line, Stroke::new(2.0, theme::TEXT));
    }

    /// Each point can be taken with the pointer, between its neighbours.
    fn drag_points(
        &mut self,
        ui: &Ui,
        rect: Rect,
        id: CueId,
        old: &Part,
        part: &Part,
        seen: (f64, f64),
    ) {
        let painter = ui.painter_at(rect);
        for (index, point) in part.points.iter().enumerate() {
            let at = secs(point.at_ms);
            if at < seen.0 || at > seen.1 {
                continue;
            }
            let center = pos2(x_of(rect, seen, at), y_of(rect, point.level.db()));
            painter.circle(center, 5.0, theme::BG, Stroke::new(2.0, theme::TEXT));
            let sense = match self.view.is_locked() {
                true => Sense::hover(),
                false => Sense::drag(),
            };
            let area = Rect::from_center_size(center, vec2(18.0, 18.0));
            let hand = ui.interact(area, ui.scope_id().with(("point", index)), sense);
            let n = (index + 1).to_string();
            let name = self.tr.ta("point-at", &[("n", &n)]);
            let says = format!("{name}: {at:.3} s, {}", widgets::decibels(point.level));
            hand.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, &says));
            let hand = hand.on_hover_cursor(CursorIcon::Move);
            if hand.dragged()
                && let Some(pointer) = hand.interact_pointer_pos()
            {
                let aside = f64::from((pointer.x - rect.left()) / rect.width());
                let there = millis(seen.0 + aside * (seen.1 - seen.0));
                let point = Point {
                    at_ms: between(&old.points, index, there),
                    level: level_at(rect, pointer.y),
                };
                self.shape.moved = Some((index, point));
            }
            if hand.drag_stopped()
                && let Some((index, point)) = self.shape.moved.take()
            {
                // The whole drag is one step of undo.
                let mut new = old.clone();
                if let Some(own) = new.points.get_mut(index) {
                    *own = point;
                }
                self.change_part(id, new);
            }
        }
    }

    fn add_point(&mut self, id: CueId, old: &Part, at_ms: u32, level: Level) {
        let mut new = old.clone();
        let place = new.points.partition_point(|point| point.at_ms < at_ms);
        // There is one there: it is that one that changes.
        match new.points.get_mut(place).filter(|own| own.at_ms == at_ms) {
            Some(own) => own.level = level,
            None => new.points.insert(place, Point { at_ms, level }),
        }
        self.change_part(id, new);
    }

    /// Each point in figures.
    fn point_fields(&mut self, ui: &mut Ui, part: &mut Part, length: f64) {
        widgets::subheading(ui, &self.tr.t("points-title"));
        let mut gone = None;
        let places = part.points.clone();
        for (index, point) in part.points.iter_mut().enumerate() {
            let n = (index + 1).to_string();
            let name = |key: &str| self.tr.ta(key, &[("n", &n)]);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 22.0;
                ui.vertical(|ui| {
                    if let Some(ms) = time_field(ui, &name("point-at"), point.at_ms) {
                        point.at_ms = between(&places, index, ms.min(millis(length)));
                    }
                });
                ui.vertical(|ui| {
                    ui.set_width(320.0_f32.min(ui.available_width() - 60.0));
                    if let Some(level) =
                        fader::level_up_to(ui, &name("point-level"), point.level, 0.0)
                    {
                        point.level = level;
                    }
                });
                let remove = ui.button(icon::X);
                named(&remove, &name("point-remove"));
                if remove.clicked() {
                    gone = Some(index);
                }
            });
        }
        if let Some(index) = gone {
            part.points.remove(index);
        }
        if ui.button(self.tr.t("point-add")).clicked() {
            let (from, to) = self.shape.seen.unwrap_or((0.0, length));
            let at_ms = millis((from + to) / 2.0);
            // On the line, so that nothing changes until it is moved.
            let db = drawn_db(&part.points, f64::from(at_ms));
            let level = match db <= DRAWN_SILENCE_DB {
                true => Level::OFF,
                false => Level::new(db),
            };
            let place = part.points.partition_point(|point| point.at_ms < at_ms);
            let is_free = part.points.get(place).is_none_or(|own| own.at_ms != at_ms);
            if is_free {
                part.points.insert(place, Point { at_ms, level });
            }
        }
        widgets::note(ui, &self.tr.t("points-help"));
    }

    fn change_part(&mut self, id: CueId, part: Part) {
        self.change_audio(id, |audio| audio.part = part);
    }
}
