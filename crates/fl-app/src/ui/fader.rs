//! The fader of a mixing desk, on its side, with its figure to type (U44, U47).

use egui::accesskit::{Action, ActionData};
use egui::{
    Align2, Color32, DragValue, EventFilter, Id, Key, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, WidgetInfo, pos2, vec2,
};
use fl_model::{Balance, Level};

use super::{theme, widgets};

/// The lowest level of the faders. The end is silence.
const LOW: f32 = -60.0;
/// The law of a desk: `dB = SCALE * (travel^(1 / ROOT) - 1)` under the top. It is
/// fine near the top and steep near silence.
const SCALE: f32 = 192.0;
const ROOT: f32 = 8.0;
/// How near the ends and the middle hold the cap, in points.
const NEAR: f32 = 4.0;
/// With Ctrl or Shift, the cap moves this part of what the pointer does.
const FINE: f32 = 0.1;
/// The room for the figure beside it.
const FIGURE: f32 = 82.0;
const SLOT: f32 = 4.0;
const MARKS: f32 = 12.0;

/// What a fader goes over, and where its cap is for each value.
struct Travel {
    low: f32,
    most: f32,
    desk: bool,
}

impl Travel {
    fn law(&self, value: f32) -> f32 {
        (1.0 + (value - self.most) / SCALE)
            .clamp(0.0, 1.0)
            .powf(ROOT)
    }

    /// From 0, at the left, to 1.
    fn at(&self, value: f32) -> f32 {
        let value = value.clamp(self.low, self.most);
        if self.desk {
            let low = self.law(self.low);
            (self.law(value) - low) / (1.0 - low)
        } else {
            (value - self.low) / (self.most - self.low)
        }
    }

    fn value(&self, at: f32) -> f32 {
        let at = at.clamp(0.0, 1.0);
        let value = if self.desk {
            let low = self.law(self.low);
            self.most + SCALE * ((low + at * (1.0 - low)).powf(1.0 / ROOT) - 1.0)
        } else {
            self.low + at * (self.most - self.low)
        };
        value.clamp(self.low, self.most)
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
}

impl Fader<'_> {
    /// Returns the new value when it changes.
    fn show(&self, ui: &mut Ui, label: Id, value: f32) -> Option<f32> {
        let new = ui.horizontal_top(|ui| {
            let moved = self.slot(ui, label, value);
            let mut typed = value;
            let figure = DragValue::new(&mut typed)
                .range(self.travel.low..=self.travel.most)
                .speed(self.step)
                .custom_formatter(|value, _| (self.figure)(value))
                .custom_parser(self.parse);
            let figure = ui.add(figure).labelled_by(label);
            moved.or_else(|| figure.changed().then_some(typed))
        });
        new.inner.filter(|new| new.to_bits() != value.to_bits())
    }

    fn slot(&self, ui: &mut Ui, label: Id, value: f32) -> Option<f32> {
        let tall = ui.spacing().interact_size.y;
        // The cap grows with the other controls when they are for fingers.
        let cap = vec2((tall * 0.5).round(), tall - 2.0);
        let size = vec2((ui.available_width() - FIGURE).max(80.0), tall + MARKS);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let slot = Rect::from_min_max(
            pos2(rect.left() + cap.x / 2.0, rect.top()),
            pos2(rect.right() - cap.x / 2.0, rect.top() + tall),
        );
        let new = self
            .dragged(ui, &response, slot, cap, value)
            .or_else(|| self.asked(ui, &response, value));
        let shown = f64::from(new.unwrap_or(value));
        response.widget_info(|| WidgetInfo::slider(ui.is_enabled(), shown, ""));
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_min_numeric_value(f64::from(self.travel.low));
            node.set_max_numeric_value(f64::from(self.travel.most));
            node.set_numeric_value_step(f64::from(self.step));
            node.add_action(Action::SetValue);
            node.add_action(Action::Increment);
            node.add_action(Action::Decrement);
        });
        let response = response.labelled_by(label);
        if ui.is_rect_visible(rect) {
            self.paint(ui, &response, slot, cap, new.unwrap_or(value));
        }
        new
    }

    /// The cap goes with the pointer from where it was, so a press never makes
    /// a sound jump.
    fn dragged(
        &self,
        ui: &Ui,
        response: &Response,
        slot: Rect,
        cap: egui::Vec2,
        value: f32,
    ) -> Option<f32> {
        let now = self.travel.at(value);
        if response.double_clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let centre = pos2(slot.left() + now * slot.width(), slot.center().y);
            let on = Rect::from_center_size(centre, cap).expand(NEAR);
            return on.contains(pointer).then_some(self.rest);
        }
        if !response.dragged() {
            ui.data_mut(|data| data.remove::<Held>(response.id));
            return None;
        }
        let pointer = ui.input(|i| i.pointer.latest_pos())?.x;
        let held = ui.data(|data| data.get_temp::<Held>(response.id));
        let mut held = held.unwrap_or_else(|| Held {
            at: now,
            pointer: ui
                .input(|i| i.pointer.press_origin())
                .map_or(pointer, |origin| origin.x),
        });
        let went = pointer - held.pointer;
        let fine = ui.input(|i| i.modifiers.command || i.modifiers.shift);
        held.at += went * if fine { FINE } else { 1.0 } / slot.width().max(1.0);
        held.pointer = pointer;
        ui.data_mut(|data| data.insert_temp(response.id, held));
        if went == 0.0 {
            return None;
        }
        let near = NEAR / slot.width().max(1.0);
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

    fn paint(&self, ui: &Ui, response: &Response, slot: Rect, cap: egui::Vec2, value: f32) {
        let painter = ui.painter();
        let (x, y) = (
            |value: f32| slot.left() + self.travel.at(value) * slot.width(),
            slot.center().y,
        );
        // The marks: a notch at both sides of the slot, and its figure if it fits.
        let mut taken: Vec<egui::Rangef> = Vec::new();
        for mark in self.marks {
            let at = x(*mark);
            for side in [-1.0, 1.0] {
                let notch = [
                    pos2(at, y + side * (SLOT / 2.0 + 2.0)),
                    pos2(at, y + side * (cap.y / 2.0 - 2.0)),
                ];
                painter.line_segment(notch, Stroke::new(1.0, theme::NEUTRAL_700));
            }
            let text = (self.mark)(*mark);
            let text = painter.layout_no_wrap(text, theme::font(9.5), theme::NEUTRAL_500);
            let half = text.size().x / 2.0;
            let place = egui::Rangef::new(at - half, at + half);
            if taken
                .iter()
                .all(|other| !place.expand(3.0).intersects(*other))
            {
                let top = Align2::CENTER_TOP.anchor_size(pos2(at, slot.bottom()), text.size());
                painter.galley(top.min, text, theme::NEUTRAL_500);
                taken.push(place);
            }
        }
        // The slot, sunk and lit up to the cap.
        let line = |from: f32, to: f32| {
            Rect::from_min_max(
                pos2(from.min(to), y - SLOT / 2.0),
                pos2(from.max(to), y + SLOT / 2.0),
            )
        };
        let whole = line(slot.left() - 2.0, slot.right() + 2.0);
        painter.rect_filled(whole, 2.0, theme::BG);
        painter.rect_stroke(
            whole,
            2.0,
            Stroke::new(1.0, theme::NEUTRAL_800),
            StrokeKind::Outside,
        );
        painter.rect_filled(line(x(self.from), x(value)), 2.0, theme::ACCENT);
        // The cap: its shadow, a face with light from above, ridges, and the line
        // that says where it is.
        let cap = Rect::from_center_size(pos2(x(value), y), cap);
        let shadow = cap.translate(vec2(0.0, 2.0)).expand(1.0);
        painter.rect_filled(shadow, 3.0, Color32::from_black_alpha(110));
        let touched = response.hovered() || response.dragged();
        let (lit, body) = if touched {
            (theme::NEUTRAL_200, theme::NEUTRAL_400)
        } else {
            (theme::NEUTRAL_300, theme::NEUTRAL_500)
        };
        painter.rect_filled(cap, 2.0, body);
        let upper = Rect::from_min_max(cap.min, pos2(cap.right(), y));
        painter.rect_filled(upper, 2.0, lit);
        let ridge = |x: f32, stroke: Stroke| {
            painter.line_segment(
                [pos2(x, cap.top() + 2.0), pos2(x, cap.bottom() - 2.0)],
                stroke,
            );
        };
        for side in [-1.0, 1.0] {
            let x = cap.center().x + side * (cap.width() * 0.3).round();
            ridge(x, Stroke::new(1.0, theme::NEUTRAL_600));
        }
        ridge(cap.center().x, Stroke::new(2.0, theme::BG));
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
    let label = widgets::field_label(ui, label);
    let marks = [LOW, most, 0.0, -12.0, -6.0, -20.0, -40.0, -30.0, 6.0, -3.0];
    let marks: Vec<f32> = marks.into_iter().filter(|mark| *mark <= most).collect();
    let fader = Fader {
        travel: Travel {
            low: LOW,
            most,
            desk: true,
        },
        rest: 0.0,
        step: 0.1,
        from: LOW,
        marks: &marks,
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
    };
    let new = fader.show(ui, label, level.db().max(LOW));
    new.map(level_of)
}

/// In hundredths: to the left with a minus, to the right with a plus.
pub(super) fn balance(ui: &mut Ui, label: &str, balance: Balance) -> Option<Balance> {
    let label = widgets::field_label(ui, label);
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
        marks: &[-100.0, 100.0, 0.0, -50.0, 50.0],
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
