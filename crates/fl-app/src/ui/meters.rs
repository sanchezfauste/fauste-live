//! The levels of what sounds and of the outputs (U22).

use std::collections::HashMap;

use egui::{Align2, Color32, Rect, Response, ScrollArea, Sense, Stroke, Ui, Vec2, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_model::OutputId;

use super::compact::Size;
use super::ruler::{self, FLOOR};
use super::screen::Screen;
use super::{theme, widgets};

/// The width of a meter.
pub(super) const METER: f32 = 150.0;
/// Where there is little room.
const SMALL: f32 = 90.0;
/// The widest of an output, where there is room, and what is beside it.
const WIDEST: f32 = 230.0;
const BESIDE: f32 = 170.0;
/// The bars of an output, and its ruler under them: a long tick for each
/// figure.
const BARS: f32 = 14.0;
const LONG: f32 = 5.0;
const SHORT: f32 = 3.0;
/// The room of a figure, along the scale and across it.
const FIGURE: f32 = 21.0;
const FIGURE_TALL: f32 = 12.0;
/// How fast a level falls, in decibels per second.
const FALL: f32 = 30.0;
/// The room for the ruler and the figures beside an upright one.
const SCALE: f32 = 24.0;
const ZONES: [(f32, f32, Color32); 3] = [
    (FLOOR, -18.0, theme::METER_NORMAL),
    (-18.0, -6.0, theme::METER_WARNING),
    (-6.0, 0.0, theme::METER_DANGER),
];

/// What the meter of an output shows, in decibels.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Levels {
    now: Vec<f32>,
    /// The peak that is held on each channel, and since when.
    held: Vec<(f32, f64)>,
    /// The highest one since it was cleared.
    highest: f32,
}

impl Levels {
    /// What it shows once these peaks arrive.
    fn after(before: Option<&Self>, peaks: &[f32], dt: f32, now: f64, hold: f64) -> Self {
        let levels = fall(before.map(|before| &before.now), peaks, dt);
        let held = levels.iter().enumerate().map(|(channel, level)| {
            let held = before.and_then(|before| before.held.get(channel)).copied();
            held.filter(|(held, since)| held > level && now - since < hold)
                .unwrap_or((*level, now))
        });
        let held = held.collect();
        let highest = peaks.iter().copied().map(decibels).fold(FLOOR, f32::max);
        Self {
            now: levels,
            held,
            highest: highest.max(before.map_or(FLOOR, |before| before.highest)),
        }
    }

    /// Something still moves.
    fn moves(&self) -> bool {
        let held = self.held.iter().map(|(held, _)| held);
        self.now.iter().chain(held).any(|level| *level > FLOOR)
    }

    /// Full scale was passed: the device cut the sound. A sample that is at
    /// full scale is not cut.
    fn is_over(&self) -> bool {
        self.highest > 0.001
    }
}

struct Meter {
    output: OutputId,
    name: String,
    /// Where it leaves.
    place: String,
    lost: bool,
    muted: bool,
    levels: Levels,
}

impl Screen {
    pub(super) fn meters(&mut self, ui: &mut Ui, rect: Rect) {
        let dt = ui.input(|i| i.stable_dt).min(0.5);
        let hold = f64::from(self.view.config.interface.peak_hold_ms) / 1000.0;
        let names: HashMap<_, _> = self
            .view
            .show
            .outputs
            .iter()
            .map(|output| (output.id, output.name.clone()))
            .collect();
        let outputs = self.view.state.outputs.iter();
        let shown: Vec<Meter> = outputs
            .map(|state| {
                let before = self.meters.get(&state.output);
                let name = names.get(&state.output).cloned().unwrap_or_default();
                Meter {
                    output: state.output,
                    place: self.place_of(state, &name),
                    name,
                    lost: state.lost,
                    muted: self.view.patch.is_muted(state.output),
                    levels: Levels::after(before, &state.peaks, dt, self.now, hold),
                }
            })
            .collect();
        let moves = shown.iter().any(|meter| meter.levels.moves());
        let known = shown.iter().map(|m| (m.output, m.levels.clone()));
        self.meters = known.collect();
        let builder = egui::UiBuilder::new().max_rect(rect);
        ui.scope_builder(builder, |ui| {
            // It is not as tall as a finger, and all of its height is touched.
            ui.spacing_mut().interact_size.y = rect.height();
            let area = ScrollArea::horizontal()
                .id_salt("meters")
                .auto_shrink(false);
            area.show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    let each = rect.width() / shown.len().max(1) as f32;
                    for meter in &shown {
                        self.meter(ui, meter, each - BESIDE);
                    }
                });
            });
        });
        // While something sounds the states of the engine draw it.
        if moves && self.view.state.voices.is_empty() {
            let frame = std::time::Duration::from_millis(33);
            ui.ctx().request_repaint_after(frame);
        }
    }

    fn meter(&mut self, ui: &mut Ui, meter: &Meter, room: f32) {
        let name = &meter.name;
        let (text, colour) = if meter.lost {
            let lost = self.tr.t("output-lost");
            (
                format!("{} {name}: {lost}", icon::WARNING),
                theme::AMBER_TEXT,
            )
        } else if meter.muted {
            // Nobody has to look for why there is no sound (R162).
            let muted = self.tr.t("output-muted");
            (
                format!("{} {name}: {muted}", icon::SPEAKER_SLASH),
                theme::AMBER_TEXT,
            )
        } else {
            (name.clone(), theme::NEUTRAL_200)
        };
        let text = egui::RichText::new(text).font(theme::font(13.0));
        ui.label(text.color(colour)).on_hover_text(&meter.place);
        let height = ui.available_height();
        // The figures of the scale are under the bars, where they fit.
        let has_scale = height >= BARS + LONG + FIGURE_TALL;
        let width = match self.size {
            Size::Wide => room.clamp(METER, WIDEST),
            _ => SMALL,
        };
        let tall = if has_scale { height } else { BARS };
        let (rect, response) = ui.allocate_exact_size(vec2(width, tall), Sense::hover());
        let bars = rect.with_max_y(rect.top() + BARS);
        level_bars(ui, bars, &response, name, &meter.levels.now);
        let painter = ui.painter();
        let figures = ruler::figures(bars.width(), FIGURE);
        if has_scale {
            let tick = |x: f32, long: f32, colour: Color32| {
                let line = bars.bottom()..=bars.bottom() + long;
                painter.vline(x, line, Stroke::new(1.0, colour));
            };
            let at = |db| place(bars, db);
            for x in ruler::ticks(at, &figures, &ruler::DECIBELS, Some(FLOOR)) {
                tick(x, SHORT, theme::NEUTRAL_600);
            }
            for mark in figures {
                tick(at(mark), LONG, theme::NEUTRAL_400);
                let at = pos2(place(bars, mark), bars.bottom() + LONG + FIGURE_TALL / 2.0);
                let figure = Rect::from_center_size(at, vec2(24.0, FIGURE_TALL));
                let (text, font) = (ruler::figure(mark), theme::font(10.0));
                let center = Align2::CENTER_CENTER;
                widgets::line(painter, figure, center, &text, font, theme::NEUTRAL_400);
            }
        } else {
            for mark in figures {
                let line = Stroke::new(1.0, theme::PANEL);
                painter.vline(place(bars, mark), bars.y_range(), line);
            }
        }
        let count = meter.levels.held.len().max(1) as f32;
        for (channel, (held, _)) in meter.levels.held.iter().enumerate() {
            if *held > FLOOR {
                let top = bars.top() + channel as f32 * bars.height() / count;
                let line = Stroke::new(2.0, theme::TEXT);
                let bar = top..=top + bars.height() / count - 1.0;
                painter.vline(place(bars, *held), bar, line);
            }
        }
        let size = vec2(38.0, ui.available_height().max(14.0));
        self.highest(ui, meter.output, &meter.name, size);
        ui.add_space(18.0);
    }

    /// The highest peak. Touching it starts again.
    pub(super) fn highest(&mut self, ui: &mut Ui, output: OutputId, name: &str, size: Vec2) {
        let levels = self.meters.get(&output);
        let Some(levels) = levels.filter(|levels| levels.highest > FLOOR) else {
            ui.allocate_exact_size(size, Sense::hover());
            return;
        };
        let (highest, is_over) = (levels.highest, levels.is_over());
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let figure = rect.with_max_y(rect.top() + 14.0);
        let level = format!("{highest:+.1}");
        let arguments = [("output", name), ("level", &*level)];
        let key = if is_over {
            "meter-over"
        } else {
            "meter-highest"
        };
        super::controls::named(&response, &self.tr.ta(key, &arguments));
        let colour = if is_over {
            ui.painter().rect_filled(figure, 0.0, theme::ON_AIR);
            theme::TEXT
        } else {
            theme::NEUTRAL_400
        };
        let (center, font) = (Align2::CENTER_CENTER, theme::font(12.0));
        widgets::line(ui.painter(), figure, center, &level, font, colour);
        if response.has_focus() {
            let line = Stroke::new(1.5, theme::ACCENT_300);
            ui.painter()
                .rect_stroke(figure, 0.0, line, egui::StrokeKind::Outside);
        }
        if response.clicked()
            && let Some(levels) = self.meters.get_mut(&output)
        {
            levels.highest = FLOOR;
        }
    }
}

/// Upright, with a bar for each channel and its scale at the right (U57).
pub(super) fn upright(ui: &mut Ui, rect: Rect, name: &str, levels: Option<&Levels>) {
    let response = ui.allocate_rect(rect, Sense::hover());
    let silent = [FLOOR; 2];
    let now = levels.map_or(&silent[..], |levels| &levels.now);
    speak(&response, name, now);
    let bars = rect.with_max_x(rect.right() - SCALE);
    let y = |db: f32| bars.bottom() - bars.height() * ruler::share(db);
    let painter = ui.painter();
    let width = bars.width() / now.len().max(1) as f32;
    for (channel, level) in now.iter().enumerate() {
        let left = bars.left() + channel as f32 * width;
        let bar = bars.with_min_x(left).with_max_x(left + width - 1.0);
        painter.rect_filled(bar, 0.0, theme::NEUTRAL_800);
        for (from, to, colour) in ZONES {
            if *level > from {
                let part = bar.with_max_y(y(from)).with_min_y(y(level.min(to)));
                painter.rect_filled(part, 0.0, colour);
            }
        }
        let held = levels.and_then(|levels| levels.held.get(channel));
        if let Some((held, _)) = held.filter(|(held, _)| *held > FLOOR) {
            painter.hline(bar.x_range(), y(*held), Stroke::new(2.0, theme::TEXT));
        }
    }
    let figures = ruler::figures(bars.height(), FIGURE_TALL);
    let tick = |y: f32, long: f32, colour: Color32| {
        let line = bars.right()..=bars.right() + long;
        painter.hline(line, y, Stroke::new(1.0, colour));
    };
    for up in ruler::ticks(|db| -y(db), &figures, &ruler::DECIBELS, Some(FLOOR)) {
        tick(-up, SHORT, theme::NEUTRAL_600);
    }
    for mark in figures {
        let at = y(mark);
        tick(at, LONG, theme::NEUTRAL_400);
        let place = Rect::from_min_max(
            pos2(bars.right() + LONG + 2.0, at - 6.0),
            pos2(rect.right(), at + 6.0),
        );
        let (corner, font) = (Align2::LEFT_CENTER, theme::font(9.5));
        widgets::line(
            painter,
            place,
            corner,
            &ruler::figure(mark),
            font,
            theme::NEUTRAL_400,
        );
    }
}

fn speak(response: &Response, name: &str, levels: &[f32]) {
    let loudest = levels.iter().copied().fold(FLOOR, f32::max);
    let spoken = format!("{name}: {loudest:.0} dB");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Meter, true, &spoken));
}

fn decibels(peak: f32) -> f32 {
    20.0 * peak.max(1.0e-6).log10()
}

/// The levels to show, in decibels: they rise at once and fall slowly.
pub(super) fn fall(before: Option<&Vec<f32>>, peaks: &[f32], dt: f32) -> Vec<f32> {
    let level = |(channel, peak): (usize, &f32)| {
        let before = before.and_then(|levels| levels.get(channel)).copied();
        let fallen = before.unwrap_or(FLOOR) - FALL * dt;
        decibels(*peak).max(fallen).max(FLOOR)
    };
    peaks.iter().enumerate().map(level).collect()
}

fn place(bar: Rect, db: f32) -> f32 {
    bar.left() + bar.width() * ruler::share(db)
}

/// A bar for each channel.
pub(super) fn level_bars(ui: &Ui, rect: Rect, response: &Response, name: &str, levels: &[f32]) {
    speak(response, name, levels);
    let height = rect.height() / levels.len().max(1) as f32;
    for (channel, level) in levels.iter().enumerate() {
        let top = rect.top() + channel as f32 * height;
        let size = vec2(rect.width(), (height - 1.0).max(1.0));
        let bar = Rect::from_min_size(pos2(rect.left(), top), size);
        ui.painter().rect_filled(bar, 0.0, theme::NEUTRAL_800);
        for (from, to, colour) in ZONES {
            if *level > from {
                let (from, to) = (place(bar, from), place(bar, level.min(to)));
                let part = bar.with_min_x(from).with_max_x(to);
                ui.painter().rect_filled(part, 0.0, colour);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::indexing_slicing)]

    use super::*;

    #[test]
    fn u22_a_peak_is_held_and_the_highest_stays() {
        let after = |before: &Levels, peak: f32, now: f64| {
            Levels::after(Some(before), &[peak], 0.1, now, 2.0)
        };
        let first = Levels::after(None, &[0.5], 0.1, 0.0, 2.0);
        let close = |a: f32, b: f32| (a - b).abs() < 0.03;
        assert!(close(first.highest, -6.02));
        assert!(!first.is_over());
        let second = after(&first, 0.0, 1.0);
        assert!(close(second.now[0], -9.02), "it falls");
        assert!(close(second.held[0].0, -6.02), "it is held");
        let third = after(&second, 0.0, 2.1);
        assert!(close(third.held[0].0, -12.02), "no longer");
        assert!(close(third.highest, -6.02));
        // A higher one takes its place at once.
        let fourth = after(&second, 1.0, 1.1);
        assert!(close(fourth.held[0].0, 0.0));
        assert!(!fourth.is_over(), "full scale is not cut");
        assert!(after(&fourth, 1.01, 1.2).is_over());
        // Without holding, it goes with the level.
        let free = Levels::after(Some(&first), &[0.0], 0.1, 0.1, 0.0);
        assert_eq!(free.held[0].0, free.now[0]);
    }
}
