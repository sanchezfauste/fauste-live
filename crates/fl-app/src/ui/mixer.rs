//! The mixer: a strip for each output, with its fader, its meter and its mute
//! (U57). They are the levels of this computer, and never of the show.

use egui::{Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_link::ToEngine;
use fl_model::{Output, OutputId, Patch, Strip};

use super::screen::{Request, Screen};
use super::{fader, meters, theme, widgets};

/// The width of a strip, and the room between two.
pub(super) const STRIP: f32 = 118.0;
const GAP: f32 = 8.0;
/// What is inside of a strip begins so far from its edge.
const INSIDE: f32 = 10.0;
/// The fader with its marks, and the meter with its scale.
const FADER: f32 = 52.0;
/// The widest strip, for fingers: they share the room there is (U58).
const WIDEST: f32 = 170.0;
const NARROWEST: f32 = 108.0;
const METER: f32 = 42.0;
/// No strip is shorter: the fader could not be used.
const LEAST: f32 = 200.0;
/// With less than this, the figure and the mute are in one row.
const LOW: f32 = 340.0;
/// With less than this, all the height is for the strips.
const ROOMY: f32 = 400.0;

impl Screen {
    pub(super) fn mixer(&mut self, ui: &mut Ui) {
        if ui.available_height() >= ROOMY {
            widgets::note(ui, &self.tr.t("mixer-text"));
            ui.add_space(6.0);
        }
        let outputs = self.view.show.outputs.clone();
        ScrollArea::both()
            .id_salt("mixer")
            .auto_shrink(false)
            .show(ui, |ui| {
                // The bar of the scroll is under the strips.
                let tall = (ui.available_height() - 8.0).max(LEAST);
                let count = outputs.len().max(1) as f32;
                let wide = match self.touch {
                    true => (ui.available_width() + GAP) / count - GAP,
                    false => STRIP,
                };
                let size = vec2(wide.floor().clamp(NARROWEST, WIDEST), tall);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = GAP;
                    for output in &outputs {
                        ui.push_id(output.id, |ui| self.strip(ui, output, size));
                    }
                });
            });
    }

    fn strip(&mut self, ui: &mut Ui, output: &Output, size: Vec2) {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let muted = self.view.patch.is_muted(output.id);
        let edge = if muted {
            theme::AMBER
        } else {
            theme::NEUTRAL_800
        };
        ui.painter().rect_filled(rect, 4.0, theme::PANEL);
        let edge = Stroke::new(1.0, edge);
        ui.painter()
            .rect_stroke(rect, 4.0, edge, egui::StrokeKind::Inside);
        let inside = rect.shrink(INSIDE);
        let row = ui.spacing().interact_size.y;
        let is_low = self.touch && size.y < LOW;
        let mut mute = inside.with_min_y(inside.bottom() - row);
        let mut figure = mute.translate(vec2(0.0, -row - 6.0));
        if is_low {
            figure = mute.with_max_x(mute.right() - row - 4.0);
            mute.min.x = mute.right() - row;
        }
        let title = if self.touch { 22.0 } else { 42.0 };
        let top = inside.with_max_y(inside.top() + title);
        let body = Rect::from_min_max(top.left_bottom(), pos2(inside.right(), figure.top()));
        let body = body.shrink2(vec2(0.0, 6.0));

        ui.scope_builder(egui::UiBuilder::new().max_rect(top), |ui| {
            let mut states = self.view.state.outputs.iter();
            let lost = states.any(|state| state.output == output.id && state.lost);
            let (text, colour) = match lost {
                true => (
                    format!("{} {}", icon::WARNING, output.name),
                    theme::AMBER_TEXT,
                ),
                false => (output.name.clone(), theme::TEXT),
            };
            let text = RichText::new(text)
                .font(theme::semibold(14.0))
                .color(colour);
            let name = ui.add(egui::Label::new(text).truncate());
            if lost {
                name.on_hover_text(self.tr.t("output-lost"));
            }
            let size = vec2(ui.available_width(), 16.0);
            self.highest(ui, output.id, &output.name, size);
        });

        let says = self.tr.ta("mixer-level", &[("output", &output.name)]);
        let fader = match self.touch {
            true => body.width() - METER,
            false => FADER,
        };
        let place = body.with_max_x(body.left() + fader);
        let level = self.view.patch.level(output.id);
        if let Some(level) = fader::strip(ui, place, figure, &says, level) {
            self.change_strip(output.id, Strip::Level(level));
        }
        // As tall as the fader: they are read together.
        let place = body.with_min_x(body.right() - METER);
        let place = fader::travel(ui, place);
        meters::upright(ui, place, &output.name, self.meters.get(&output.id));
        self.mute(ui, mute, output, muted);
    }

    fn mute(&mut self, ui: &mut Ui, place: Rect, output: &Output, muted: bool) {
        let sign = match muted {
            true => icon::SPEAKER_SLASH,
            false => icon::SPEAKER_HIGH,
        };
        // Where there is no room, the sign alone.
        let text = match place.width() < 60.0 {
            true => RichText::new(sign),
            false => RichText::new(format!("{sign} {}", self.tr.t("mixer-mute"))),
        };
        let button = match muted {
            true => egui::Button::new(text.color(theme::BG)).fill(theme::AMBER),
            false => egui::Button::new(text),
        };
        let button = ui.put(place, button.truncate());
        let says = self.tr.ta("mixer-mute-output", &[("output", &output.name)]);
        button.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, muted, &says));
        if button.clicked() {
            self.change_strip(output.id, Strip::Muted(!muted));
        }
    }

    /// Only what changes is sent: a controller may be moving another one.
    pub(super) fn change_strip(&mut self, output: OutputId, change: Strip) {
        let mut patch = Patch::clone(&self.view.patch);
        match change {
            Strip::Level(level) => patch.set_level(output, level),
            Strip::Muted(muted) => patch.set_muted(output, muted),
            Strip::TurnMute | Strip::Travel(_) => {}
        }
        self.view.patch = std::sync::Arc::new(patch);
        self.ask(Request::Engine(ToEngine::Strip(output, change)));
    }
}
