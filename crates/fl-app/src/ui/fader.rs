//! The fader of a mixing desk, on its side with its figure to type (U44, U47),
//! or upright in the mixer (U57).

use egui::accesskit::{Action, ActionData};
use egui::{
    Align, Align2, Color32, DragValue, EventFilter, Id, Key, Layout, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};
use fl_model::{Balance, Desk, Level};

use super::{ruler, theme, widgets};

/// The lowest level of the faders. The end is silence.
const LOW: f32 = Desk::LOW;
/// How near the ends and the middle hold the cap, in points.
const NEAR: f32 = 4.0;
/// With Ctrl or Shift, the cap moves this part of what the pointer does.
const FINE: f32 = 0.1;
/// The room for the figure beside it.
const FIGURE: f32 = 82.0;
const SLOT: f32 = 4.0;
const MARKS: f32 = 12.0;
/// For a finger, where there is less room than this its figure is over it.
const ROOMY: f32 = 560.0;
/// For a finger: how tall one on its side is, and its cap.
const TALL: f32 = 48.0;
const CAP: Vec2 = vec2(30.0, 46.0);
/// What the figures of an upright one need beside its cap, and its widest cap.
const BESIDE: f32 = 23.0;
const WIDEST: f32 = 56.0;
/// How far apart its ticks may be, in decibels.
pub(super) const STEPS: [f32; 4] = [1.0, 2.0, 5.0, 10.0];

/// What a fader goes over, and where its cap is for each value.
struct Travel {
    low: f32,
    most: f32,
    desk: bool,
}

impl Travel {
    fn law(&self) -> Desk {
        Desk { most: self.most }
    }

    /// From 0, at the left, to 1.
    fn at(&self, value: f32) -> f32 {
        let value = value.clamp(self.low, self.most);
        if self.desk {
            self.law().at(value)
        } else {
            (value - self.low) / (self.most - self.low)
        }
    }

    fn value(&self, at: f32) -> f32 {
        let at = at.clamp(0.0, 1.0);
        let value = if self.desk {
            self.law().db(at)
        } else {
            self.low + at * (self.most - self.low)
        };
        value.clamp(self.low, self.most)
    }
}

/// The slot of a fader: on its side, or upright with the low end at the bottom.
struct Slot {
    rect: Rect,
    upright: bool,
}

impl Slot {
    fn long(&self) -> f32 {
        let long = match self.upright {
            true => self.rect.height(),
            false => self.rect.width(),
        };
        long.max(1.0)
    }

    /// How far a place is towards the top.
    fn along(&self, place: Pos2) -> f32 {
        match self.upright {
            true => -place.y,
            false => place.x,
        }
    }

    /// The place at `along` points from the low end and `across` from its middle.
    fn place(&self, along: f32, across: f32) -> Pos2 {
        match self.upright {
            true => pos2(self.rect.center().x + across, self.rect.bottom() - along),
            false => pos2(self.rect.left() + along, self.rect.center().y + across),
        }
    }

    /// The size along it, and the one across it.
    fn turned(&self, size: Vec2) -> (f32, f32) {
        match self.upright {
            true => (size.y, size.x),
            false => (size.x, size.y),
        }
    }
}

struct Fader<'a> {
    travel: Travel,
    /// Where nothing changes: two clicks on the cap bring it here.
    rest: f32,
    step: f32,
    /// From where the slot is lit up to the cap.
    from: f32,
    /// The marks, the first ones before the others if they do not fit.
    marks: &'a [f32],
    /// How far apart the ticks between two figures may be.
    steps: &'static [f32],
    mark: fn(f32) -> String,
    figure: fn(f64) -> String,
    parse: fn(&str) -> Option<f64>,
}

/// What a drag remembers: where it has taken the cap, also past an end, so that
/// the cap does not come back before the pointer does.
#[derive(Clone, Copy)]
struct Held {
    at: f32,
    pointer: f32,
    /// A finger that went across it: it scrolls, and moves no level (U58).
    scrolls: bool,
}

impl Fader<'_> {
    /// Returns the new value when it changes.
    fn show(&self, ui: &mut Ui, label: &str, value: f32) -> Option<f32> {
        let is_over = theme::is_for_fingers(ui.ctx()) && ui.available_width() < ROOMY;
        let new = if is_over {
            let right = Layout::right_to_left(Align::Center);
            let top = ui.horizontal(|ui| {
                let top = ui.with_layout(right, |ui| {
                    let (figure, typed) = self.typed(ui, value);
                    // A long name takes more lines, and the figure stays.
                    let left = Layout::top_down(Align::Min);
                    let label = ui.with_layout(left, |ui| widgets::field_label(ui, label));
                    let _ = figure.labelled_by(label.inner);
                    (label.inner, typed)
                });
                top.inner
            });
            let (label, typed) = top.inner;
            self.slot(ui, label, value, 0.0).or(typed)
        } else {
            let label = widgets::field_label(ui, label);
            let row = ui.horizontal_top(|ui| {
                let moved = self.slot(ui, label, value, FIGURE);
                let (figure, typed) = self.typed(ui, value);
                let _ = figure.labelled_by(label);
                moved.or(typed)
            });
            row.inner
        };
        new.filter(|new| new.to_bits() != value.to_bits())
    }

    /// The figure, which is also typed.
    fn typed(&self, ui: &mut Ui, value: f32) -> (Response, Option<f32>) {
        let mut typed = value;
        let figure = DragValue::new(&mut typed)
            .range(self.travel.low..=self.travel.most)
            .speed(self.step)
            .custom_formatter(|value, _| (self.figure)(value))
            .custom_parser(self.parse);
        let figure = widgets::number(ui, figure);
        let typed = figure.changed().then_some(typed);
        (figure, typed)
    }

    /// `beside`: the room that it leaves at its right.
    fn slot(&self, ui: &mut Ui, label: Id, value: f32, beside: f32) -> Option<f32> {
        let (tall, cap) = match theme::is_for_fingers(ui.ctx()) {
            true => (TALL, CAP),
            false => {
                let tall = ui.spacing().interact_size.y;
                (tall, vec2((tall * 0.5).round(), tall - 2.0))
            }
        };
        let size = vec2((ui.available_width() - beside).max(80.0), tall + MARKS);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let slot = Slot {
            rect: Rect::from_min_max(
                pos2(rect.left() + cap.x / 2.0, rect.top()),
                pos2(rect.right() - cap.x / 2.0, rect.top() + tall),
            ),
            upright: false,
        };
        let response = response.labelled_by(label);
        self.moved(ui, &response, &slot, cap, "", value)
    }

    /// Upright, in all of `rect`, with its marks at the left.
    fn upright(&self, ui: &mut Ui, rect: Rect, name: &str, value: f32) -> Option<f32> {
        let cap = upright_cap(ui, rect.width());
        let response = ui.allocate_rect(rect, Sense::click_and_drag());
        let slot = Slot {
            rect: travel(ui, rect).with_min_x(rect.right() - cap.x),
            upright: true,
        };
        self.moved(ui, &response, &slot, cap, name, value)
    }

    fn moved(
        &self,
        ui: &Ui,
        response: &Response,
        slot: &Slot,
        cap: Vec2,
        name: &str,
        value: f32,
    ) -> Option<f32> {
        let new = self
            .dragged(ui, response, slot, cap, value)
            .or_else(|| self.asked(ui, response, value));
        let shown = f64::from(new.unwrap_or(value));
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), shown, name));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(f64::from(self.travel.low));
            node.set_max_numeric_value(f64::from(self.travel.most));
            node.set_numeric_value_step(f64::from(self.step));
            node.add_action(Action::SetValue);
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        });
        if ui.is_rect_visible(response.rect) {
            self.paint(ui, response, slot, cap, new.unwrap_or(value));
        }
        new
    }

    /// The cap goes with the pointer from where it was, so a press never makes
    /// a sound jump.
    fn dragged(
        &self,
        ui: &Ui,
        response: &Response,
        slot: &Slot,
        cap: Vec2,
        value: f32,
    ) -> Option<f32> {
        let now = self.travel.at(value);
        if response.double_clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let centre = slot.place(now * slot.long(), 0.0);
            let on = Rect::from_center_size(centre, cap).expand(NEAR);
            return on.contains(pointer).then_some(self.rest);
        }
        if !response.dragged() {
            ui.data_mut(|data| data.remove::<Held>(response.id));
            return None;
        }
        let place = ui.input(|i| i.pointer.latest_pos())?;
        let pointer = slot.along(place);
        let held = ui.data(|data| data.get_temp::<Held>(response.id));
        let mut held = held.unwrap_or_else(|| {
            let origin = ui.input(|i| i.pointer.press_origin()).unwrap_or(place);
            let went = place - origin;
            let (along, across) = slot.turned(went);
            Held {
                at: now,
                pointer: slot.along(origin),
                scrolls: theme::is_for_fingers(ui.ctx()) && across.abs() > along.abs(),
            }
        });
        if held.scrolls {
            ui.data_mut(|data| data.insert_temp(response.id, held));
            widgets::scroll(ui, response.drag_delta());
            return None;
        }
        let went = pointer - held.pointer;
        let fine = ui.input(|i| i.modifiers.command || i.modifiers.shift);
        held.at += went * if fine { FINE } else { 1.0 } / slot.long();
        held.pointer = pointer;
        ui.data_mut(|data| data.insert_temp(response.id, held));
        if went == 0.0 {
            return None;
        }
        let near = NEAR / slot.long();
        let stops = [self.travel.low, self.travel.most, self.rest];
        let mut stops = stops.into_iter().filter(|_| !fine);
        let stop = stops.find(|stop| (self.travel.at(*stop) - held.at).abs() <= near);
        let value = stop.unwrap_or_else(|| self.stepped(self.travel.value(held.at)));
        Some(value)
    }

    fn stepped(&self, value: f32) -> f32 {
        // Divided, and not multiplied, so that a tenth is the nearest one.
        let steps = (1.0 / self.step).round();
        ((value * steps).round() / steps).clamp(self.travel.low, self.travel.most)
    }

    /// By the keys, or by what reads the screen aloud.
    fn asked(&self, ui: &Ui, response: &Response, value: f32) -> Option<f32> {
        let id = response.id;
        let mut steps = 0.0;
        if response.has_focus() {
            let filter = EventFilter {
                horizontal_arrows: true,
                ..EventFilter::default()
            };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
            steps += ui.input(|i| {
                i.num_presses(Key::ArrowRight) as f32 - i.num_presses(Key::ArrowLeft) as f32
            });
        }
        steps += ui.input(|i| {
            i.num_accesskit_action_requests(id, Action::Increment) as f32
                - i.num_accesskit_action_requests(id, Action::Decrement) as f32
        });
        let set = ui.input(|i| {
            let requests = i.accesskit_action_requests(id, Action::SetValue);
            let values = requests.filter_map(|request| match request.data {
                Some(ActionData::NumericValue(value)) => Some(value as f32),
                _ => None,
            });
            values.last()
        });
        let set = set.filter(|value| value.is_finite());
        let stepped = (steps != 0.0).then_some(value + steps * self.step);
        set.or(stepped).map(|value| self.stepped(value))
    }

    fn paint(&self, ui: &Ui, response: &Response, slot: &Slot, cap: Vec2, value: f32) {
        let painter = ui.painter();
        let along = |value: f32| self.travel.at(value) * slot.long();
        let (cap_long, cap_wide) = slot.turned(cap);
        // A notch at both sides of the slot.
        let notch = |at: f32, long: f32, colour: Color32| {
            for side in [-1.0, 1.0] {
                let from = SLOT / 2.0 + 2.0;
                let to = from + (cap_wide / 2.0 - 2.0 - from) * long;
                let ends = [from, to].map(|across| slot.place(at, side * across));
                painter.line_segment(ends, Stroke::new(1.0, colour));
            }
        };
        // The marks whose figure fits, and the ruler between them.
        let mut taken: Vec<egui::Rangef> = Vec::new();
        let mut figures: Vec<f32> = Vec::new();
        for mark in self.marks {
            let at = along(*mark);
            let text = (self.mark)(*mark);
            let text = painter.layout_no_wrap(text, theme::font(9.5), theme::NEUTRAL_500);
            let half = slot.turned(text.size()).0 / 2.0;
            let place = egui::Rangef::new(at - half, at + half);
            let room = if slot.upright { 1.0 } else { 3.0 };
            if taken
                .iter()
                .all(|other| !place.expand(room).intersects(*other))
            {
                let (corner, from) = match slot.upright {
                    true => (Align2::RIGHT_CENTER, slot.place(at, -cap_wide / 2.0 - 3.0)),
                    false => (Align2::CENTER_TOP, slot.place(at, slot.rect.height() / 2.0)),
                };
                let top = corner.anchor_size(from, text.size());
                painter.galley(top.min, text, theme::NEUTRAL_500);
                taken.push(place);
                figures.push(*mark);
                notch(at, 1.0, theme::NEUTRAL_500);
            }
        }
        figures.sort_by(f32::total_cmp);
        let silence = self.travel.desk.then_some(LOW);
        for at in ruler::ticks(along, &figures, self.steps, silence) {
            notch(at, 0.5, theme::NEUTRAL_600);
        }
        // The slot, sunk and lit up to the cap.
        let line = |from: f32, to: f32| {
            Rect::from_two_pos(slot.place(from, -SLOT / 2.0), slot.place(to, SLOT / 2.0))
        };
        // Upright it is as long as the meter beside it.
        let past = if slot.upright { 0.0 } else { 2.0 };
        let whole = line(-past, slot.long() + past);
        painter.rect_filled(whole, 2.0, theme::BG);
        painter.rect_stroke(
            whole,
            2.0,
            Stroke::new(1.0, theme::NEUTRAL_800),
            StrokeKind::Outside,
        );
        let now = along(value);
        painter.rect_filled(line(along(self.from), now), 2.0, theme::ACCENT);
        // The cap: its shadow, a face with light from above, ridges, and the line
        // that says where it is.
        let cap = Rect::from_center_size(slot.place(now, 0.0), cap);
        let shadow = cap.translate(vec2(0.0, 2.0)).expand(1.0);
        painter.rect_filled(shadow, 3.0, Color32::from_black_alpha(110));
        let touched = response.hovered() || response.dragged();
        let (lit, body) = if touched {
            (theme::NEUTRAL_200, theme::NEUTRAL_400)
        } else {
            (theme::NEUTRAL_300, theme::NEUTRAL_500)
        };
        painter.rect_filled(cap, 2.0, body);
        let upper = Rect::from_min_max(cap.min, pos2(cap.right(), cap.center().y));
        painter.rect_filled(upper, 2.0, lit);
        let half = cap_wide / 2.0 - 2.0;
        let ridge = |at: f32, stroke: Stroke| {
            painter.line_segment([slot.place(at, -half), slot.place(at, half)], stroke);
        };
        for side in [-1.0, 1.0] {
            let at = now + side * (cap_long * 0.3).round();
            ridge(at, Stroke::new(1.0, theme::NEUTRAL_600));
        }
        ridge(now, Stroke::new(2.0, theme::BG));
        if response.has_focus() {
            let ring = Stroke::new(1.5, theme::ACCENT_300);
            painter.rect_stroke(cap.expand(2.0), 3.0, ring, StrokeKind::Outside);
        }
    }
}

fn level_of(db: f32) -> Level {
    if db <= LOW {
        Level::OFF
    } else {
        Level::new(db)
    }
}

/// Returns the new level when it changes.
pub(super) fn level(ui: &mut Ui, label: &str, level: Level) -> Option<Level> {
    level_up_to(ui, label, level, 12.0)
}

pub(super) fn level_up_to(ui: &mut Ui, label: &str, level: Level, most: f32) -> Option<Level> {
    let marks = marks(most);
    let new = desk(&marks, most).show(ui, label, level.db().max(LOW));
    new.map(level_of)
}

/// In a place so wide.
fn upright_cap(ui: &Ui, wide: f32) -> Vec2 {
    if theme::is_for_fingers(ui.ctx()) {
        return vec2((wide - BESIDE).clamp(28.0, WIDEST), 30.0);
    }
    let tall = ui.spacing().interact_size.y;
    vec2(tall.max(28.0), (tall * 0.5).max(16.0).round())
}

/// From the lowest to the highest place of the cap of an upright fader in
/// `rect`: its meter goes between them too.
pub(super) fn travel(ui: &Ui, rect: Rect) -> Rect {
    rect.shrink2(vec2(0.0, upright_cap(ui, 0.0).y / 2.0))
}

/// The fader of a strip in all of `rect`, and its figure in `figure` (U57).
pub(super) fn strip(
    ui: &mut Ui,
    rect: Rect,
    figure: Rect,
    name: &str,
    level: Level,
) -> Option<Level> {
    let most = Desk::OUTPUT.most;
    let marks = marks(most);
    let desk = desk(&marks, most);
    let value = level.db().max(LOW);
    let moved = desk.upright(ui, rect, name, value);
    let centred = egui::Layout::centered_and_justified(egui::Direction::LeftToRight);
    let place = egui::UiBuilder::new().max_rect(figure).layout(centred);
    let typed = ui.scope_builder(place, |ui| {
        ui.spacing_mut().button_padding.x = 4.0;
        let (figure, typed) = desk.typed(ui, value);
        super::controls::named(&figure, name);
        typed
    });
    let new = moved.or(typed.inner);
    new.filter(|new| new.to_bits() != value.to_bits())
        .map(level_of)
}

fn marks(most: f32) -> Vec<f32> {
    let marks = [
        LOW, most, 0.0, -12.0, -6.0, -20.0, -40.0, -30.0, 6.0, -3.0, 3.0, 9.0, -9.0,
    ];
    marks.into_iter().filter(|mark| *mark <= most).collect()
}

fn desk(marks: &[f32], most: f32) -> Fader<'_> {
    Fader {
        travel: Travel {
            low: LOW,
            most,
            desk: true,
        },
        rest: 0.0,
        step: 0.1,
        from: LOW,
        marks,
        steps: &STEPS,
        mark: |db| match db {
            LOW => "-∞".to_owned(),
            0.0 => "0".to_owned(),
            db => format!("{db:+.0}"),
        },
        figure: |db| widgets::decibels(level_of(db as f32)),
        parse: |text| {
            let text = text.trim().trim_end_matches("dB").trim();
            match text {
                "-∞" | "-inf" => Some(f64::from(LOW)),
                text => text.replace(',', ".").parse().ok(),
            }
        },
    }
}

/// In hundredths: to the left with a minus, to the right with a plus.
pub(super) fn balance(ui: &mut Ui, label: &str, balance: Balance) -> Option<Balance> {
    let side = |side: f64| match side {
        0.0 => "0".to_owned(),
        side => format!("{side:+.0}"),
    };
    let fader = Fader {
        travel: Travel {
            low: -100.0,
            most: 100.0,
            desk: false,
        },
        rest: 0.0,
        step: 1.0,
        from: 0.0,
        marks: &[-100.0, 100.0, 0.0, -50.0, 50.0, -25.0, 25.0, -75.0, 75.0],
        steps: &[5.0, 12.5, 25.0],
        mark: |side| match side {
            0.0 => "0".to_owned(),
            side => format!("{side:+.0}"),
        },
        figure: side,
        parse: |text| text.trim().replace(',', ".").parse().ok(),
    };
    let new = fader.show(ui, label, (balance.side() * 100.0).round());
    new.map(|side| Balance::new(side / 100.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn u47_the_travel_goes_and_comes_back_and_is_finer_near_the_top() {
        for most in [0.0, 12.0] {
            let travel = Travel {
                low: LOW,
                most,
                desk: true,
            };
            assert_eq!((travel.at(LOW), travel.at(most)), (0.0, 1.0));
            assert_eq!((travel.value(0.0), travel.value(1.0)), (LOW, most));
            for db in [-50.0, -20.0, -6.0, -0.5] {
                assert!((travel.value(travel.at(db)) - db).abs() < 0.01, "{db}");
            }
            let room = |from: f32| travel.at(from) - travel.at(from - 6.0);
            assert!(room(most) > 2.0 * room(-20.0));
        }
    }
}
