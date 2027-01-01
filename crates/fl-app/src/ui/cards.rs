//! What sounds as cards in a column at the right, where the window has room
//! for it (U55). It is always there, so nothing moves when something begins.

use egui::{Align2, Color32, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::Looping;

use super::meters::level_bars;
use super::screen::Screen;
use super::sounding::{Aside, Playing, SOUNDS, STOPS, Used};
use super::{theme, widgets};

/// With less than this the column would leave no room for the list and the
/// details.
const ROOM: f32 = 1260.0;
/// The outputs, under everything.
pub(super) const MASTERS: f32 = 52.0;

/// A cue that sounds, on a phone: who it is over its waveform, and its
/// controls beside.
pub(super) const SMALL_CARD: f32 = 46.0;
const SMALL_BUTTON: f32 = 40.0;
const SMALL_METER: f32 = 5.0;

const GAP: f32 = 6.0;
const PAD: f32 = 9.0;
const TITLE: f32 = 22.0;
const BAR: f32 = 34.0;
/// The letter of what was played, and the height of its line.
const PLAYED: f32 = 14.0;
const PLAYED_LINE: f32 = 18.0;
/// The level, under it.
const METER: f32 = 10.0;
/// Between the lines of a card.
const LINE: f32 = 5.0;

/// The width of the column, in a window of this one.
pub(super) fn width(window: f32) -> Option<f32> {
    (window >= ROOM).then(|| (window * 0.24).round().clamp(300.0, 400.0))
}

fn boxed(ui: &Ui, card: Rect, edge: Color32) {
    let painter = ui.painter();
    painter.rect_filled(card, 0.0, theme::SURFACE);
    let line = Stroke::new(1.0, theme::NEUTRAL_800);
    painter.rect_stroke(card, 0.0, line, StrokeKind::Inside);
    painter.rect_filled(card.with_max_x(card.left() + 3.0), 0.0, edge);
}

/// What was played, of how much, in the size that its place has room for. The
/// digits do not change it.
fn played_time(ui: &Ui, place: Rect, text: &str) {
    let painter = ui.painter();
    let zeros: String = text
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect();
    let full = painter.layout_no_wrap(zeros, theme::semibold(PLAYED), theme::TEXT);
    let fits = (place.width() / full.size().x.max(1.0)).min(1.0);
    // Rounded down, as the width of a letter is not exact.
    let font = theme::semibold((PLAYED * fits * 2.0).floor() / 2.0);
    widgets::line(painter, place, Align2::LEFT_CENTER, text, font, theme::TEXT);
}

impl Screen {
    pub(super) fn sounding_column(&mut self, ui: &mut Ui) {
        let all = ui.max_rect();
        self.fall_of_voices(ui);
        let title = all.with_max_y(all.top() + 18.0);
        self.sounding_title(ui, title);
        let list = all.with_min_y(title.bottom() + 6.0);
        let voices = self.playing();
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            // Each card brings its own space.
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = ScrollArea::vertical().id_salt("voices").auto_shrink(false);
            area.show(ui, |ui| {
                // What is projected goes first, where it is always seen (U32).
                if let Some(shown) = self.view.projected() {
                    self.projected(ui, shown);
                }
                for voice in &voices {
                    self.card(ui, voice);
                }
                self.other_rows(ui);
            });
        });
    }

    fn card(&mut self, ui: &mut Ui, voice: &Playing) {
        let side = if self.touch { 44.0 } else { 30.0 };
        let height = PAD * 2.0 + TITLE + BAR + side + LINE * 2.0;
        let size = vec2(ui.available_width(), height + GAP);
        let (card, response) = ui.allocate_exact_size(size, Sense::hover());
        let card = card.with_max_y(card.bottom() - GAP);
        if !ui.is_rect_visible(card) {
            return;
        }
        let (edge, colours) = match voice.stopping || voice.paused {
            true => (theme::AMBER, &STOPS),
            false => (theme::ON_AIR_TEXT, &SOUNDS),
        };
        boxed(ui, card, edge);
        // The controls of the card do not move the place of the next one.
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(card));
        let inside = card.shrink(PAD).with_min_x(card.left() + PAD + 3.0);

        // Which one it is, and what is left.
        let title = inside.with_max_y(inside.top() + TITLE);
        let time = title.with_min_x(title.right() - 76.0);
        self.time_left(ui, time, voice);
        let mut name = title.with_max_x(time.left() - 8.0);
        let left = Align2::LEFT_CENTER;
        let font = theme::semibold(15.0);
        if !voice.number.is_empty() {
            let number = &voice.number;
            let width = widgets::line(
                ui.painter(),
                name,
                left,
                number,
                font.clone(),
                theme::ACCENT_300,
            );
            name.min.x = (name.min.x + width + 8.0).min(name.max.x);
        }
        widgets::line(ui.painter(), name, left, &voice.name, font, theme::TEXT);

        // How far it is.
        let bar = Rect::from_min_size(
            pos2(inside.left(), title.bottom() + LINE),
            vec2(inside.width(), BAR),
        );
        let painter = ui.painter().clone();
        painter.rect_filled(bar, 0.0, theme::BG);
        let done = voice.done.unwrap_or(0.0);
        let edge_of = bar.left() + bar.width() * done;
        if !self.draw_shape(&painter, bar, voice.cue, done, colours) {
            painter.rect_filled(bar.with_max_x(edge_of), 0.0, theme::NEUTRAL_700);
        }
        painter.vline(edge_of, bar.y_range(), Stroke::new(1.0, theme::TEXT));
        let span = voice.span.filter(|_| !voice.stopping);
        if let Some(span) = span.filter(|_| self.view.rehearses()) {
            self.seek(ui, bar, voice, span);
        }
        self.tell_voice(&response, voice);

        // What can be done with it, always in the same places.
        let row = inside.with_min_y(bar.bottom() + LINE);
        let button = vec2(side.max(38.0), row.height());
        let place = |n: f32| {
            let x = row.right() - button.x * n - 6.0 * (n - 1.0);
            Rect::from_min_size(pos2(x, row.top()), button)
        };
        let (stop, pause, again) = (place(1.0), place(2.0), place(3.0));
        if !voice.stopping {
            self.repeat_voice(ui, again, voice);
            self.pause_voice(ui, pause, voice);
        }
        self.stop_voice(ui, stop, voice);
        let mut free = row.with_max_x(again.left() - 10.0);
        if voice.looping != Looping::No && !voice.stopping {
            let leave = free.with_min_x(free.right() - 38.0);
            self.leave_loop(ui, leave, icon::SIGN_OUT, voice);
            free.max.x = leave.left() - 10.0;
        }
        // What it played, of how much, and its level under it (U46).
        let both =
            Rect::from_center_size(free.center(), vec2(free.width(), PLAYED_LINE + METER + 2.0));
        if let Some(played) = &voice.played {
            let place = both.with_max_y(both.top() + PLAYED_LINE);
            played_time(ui, place, played);
        }
        if let Some(levels) = self.voice_meters.get(&voice.voice) {
            let meter = both.with_min_y(both.bottom() - METER);
            let who = format!("{} {}", voice.number, voice.name);
            let id = ui.scope_id().with(("meter", voice.voice));
            let response = ui.interact(meter, id, Sense::hover());
            level_bars(ui, meter, &response, who.trim(), levels);
        }
    }

    /// What sounds on a narrow screen, with the same as in the column (U62).
    pub(super) fn small_cards(&mut self, ui: &mut Ui, list: Rect, voices: &[Playing]) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = ScrollArea::vertical().id_salt("voices").auto_shrink(false);
            area.min_scrolled_height(0.0).show(ui, |ui| {
                if let Some(shown) = self.view.projected() {
                    self.projected(ui, shown);
                }
                for voice in voices {
                    self.small_card(ui, voice);
                }
                self.other_rows(ui);
            });
        });
    }

    fn small_card(&mut self, ui: &mut Ui, voice: &Playing) {
        let size = vec2(ui.available_width(), SMALL_CARD);
        let (card, response) = ui.allocate_exact_size(size, Sense::hover());
        if !ui.is_rect_visible(card) {
            return;
        }
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(card));
        let colours = match voice.stopping || voice.paused {
            true => &STOPS,
            false => &SOUNDS,
        };
        // The controls, always in the same places.
        let row = card.shrink2(vec2(0.0, 3.0));
        let place = |n: f32| {
            let x = row.right() - SMALL_BUTTON * n - 6.0 * (n - 1.0);
            Rect::from_min_size(pos2(x, row.top()), vec2(SMALL_BUTTON, row.height()))
        };
        let (stop, pause, again) = (place(1.0), place(2.0), place(3.0));
        if !voice.stopping {
            self.repeat_voice(ui, again, voice);
            self.pause_voice(ui, pause, voice);
        }
        self.stop_voice(ui, stop, voice);
        let mut free = row.with_max_x(again.left() - 8.0);
        if voice.looping != Looping::No && !voice.stopping {
            let leave = free.with_min_x(free.right() - SMALL_BUTTON);
            self.leave_loop(ui, leave, icon::SIGN_OUT, voice);
            free.max.x = leave.left() - 8.0;
        }

        // Who it is, and what is left.
        let title = free.with_max_y(free.top() + 18.0);
        let time = title.with_min_x(title.right() - 62.0);
        self.time_left(ui, time, voice);
        let mut name = title.with_max_x(time.left() - 8.0);
        let (left, font) = (Align2::LEFT_CENTER, theme::semibold(15.0));
        if !voice.number.is_empty() {
            let (painter, number) = (ui.painter(), &voice.number);
            let colour = theme::ACCENT_300;
            let width = widgets::line(painter, name, left, number, font.clone(), colour);
            name.min.x = (name.min.x + width + 8.0).min(name.max.x);
        }
        widgets::line(ui.painter(), name, left, &voice.name, font, theme::TEXT);
        self.tell_voice(&response, voice);

        // How far it is, what it played, and its level.
        let mut under = free.with_min_y(title.bottom() + 1.0);
        if let Some(played) = &voice.played
            && under.width() >= 150.0
        {
            let (align, font) = (Align2::RIGHT_CENTER, theme::font(12.0));
            let painter = ui.painter();
            let width = widgets::line(painter, under, align, played, font, theme::NEUTRAL_200);
            under.max.x -= width + 8.0;
        }
        let bar = under.with_max_y(under.bottom() - SMALL_METER - 1.0);
        let painter = ui.painter().clone();
        painter.rect_filled(bar, 0.0, theme::BG);
        let done = voice.done.unwrap_or(0.0);
        let edge = bar.left() + bar.width() * done;
        if !self.draw_shape(&painter, bar, voice.cue, done, colours) {
            painter.rect_filled(bar.with_max_x(edge), 0.0, theme::NEUTRAL_700);
        }
        painter.vline(edge, bar.y_range(), Stroke::new(1.0, theme::TEXT));
        let span = voice.span.filter(|_| !voice.stopping);
        if let Some(span) = span.filter(|_| self.view.rehearses()) {
            self.seek(ui, bar, voice, span);
        }
        if let Some(levels) = self.voice_meters.get(&voice.voice) {
            let meter = under.with_min_y(under.bottom() - SMALL_METER);
            let who = format!("{} {}", voice.number, voice.name);
            let id = ui.scope_id().with(("meter", voice.voice));
            let response = ui.interact(meter, id, Sense::hover());
            level_bars(ui, meter, &response, who.trim(), levels);
        }
    }

    pub(super) fn aside_card(&mut self, ui: &mut Ui, aside: &Aside) -> Option<Used> {
        let side = if self.touch { 44.0 } else { 28.0 };
        let height = PAD * 2.0 + TITLE + side + LINE;
        let size = vec2(ui.available_width(), height + GAP);
        let (card, response) = ui.allocate_exact_size(size, Sense::hover());
        let card = card.with_max_y(card.bottom() - GAP);
        boxed(ui, card, theme::NEUTRAL_600);
        let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(card));
        let inside = card.shrink(PAD).with_min_x(card.left() + PAD + 3.0);
        let title = inside.with_max_y(inside.top() + TITLE);
        let (left, right) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
        let painter = ui.painter();
        let font = theme::semibold(16.0);
        let width = widgets::line(painter, title, right, &aside.time, font, theme::NEUTRAL_200);
        let name = title.with_max_x(title.right() - width - 8.0);
        let font = theme::semibold(15.0);
        widgets::line(painter, name, left, &aside.name, font, theme::NEUTRAL_200);
        let row = inside.with_min_y(title.bottom() + LINE);
        let button = row.with_min_x(row.right() - 96.0);
        let next = Rect::from_min_max(
            pos2(button.left() - 6.0 - side.max(38.0), row.top()),
            pos2(button.left() - 6.0, row.bottom()),
        );
        let edge = if aside.next.is_some() { next } else { button };
        let what = row.with_max_x(edge.left() - 8.0);
        let text = format!("{} {}", aside.icon, aside.what);
        let font = theme::font(14.0);
        widgets::line(painter, what, left, &text, font, theme::NEUTRAL_400);
        self.aside_buttons(ui, aside, &response, button, next)
    }
}
