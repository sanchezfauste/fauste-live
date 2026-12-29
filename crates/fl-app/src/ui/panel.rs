//! The panel: cues that are fired freely, in any order (U16).

use egui::{Align2, Popup, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::Looping;
use fl_model::{Again, Button, Command, CueId, Edit};

use super::screen::{Capturing, Place, Screen, Selected};
use super::shape::Colours;
use super::view::name_of;
use super::{theme, widgets};

const HEIGHT: f32 = 66.0;
/// The narrowest button.
const WIDTH: f32 = 160.0;
const GAP: f32 = 8.0;
/// The side of the control that opens the details, and the same for a finger.
const EDIT: f32 = 28.0;
const TOUCH_EDIT: f32 = 44.0;

/// The least width of the list and of the panel, side by side.
const LIST: f32 = 560.0;
const PANEL: f32 = 330.0;

const BEHIND: Colours = Colours {
    played: [theme::wash(0x50), theme::wash(0x50)],
    left: [theme::wash(0x16), theme::wash(0x16)],
};

/// How the list and the panel share the middle of the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Middle {
    List,
    Panel,
    /// Side by side, with the width of the panel.
    Both(f32),
}

impl Screen {
    /// Open unless it was closed, once there is something in it.
    pub(super) fn panel_is_open(&self) -> bool {
        self.panel
            .unwrap_or_else(|| !self.view.show.panel.is_empty())
    }

    pub(super) fn middle(&self, width: f32) -> Middle {
        if !self.panel_is_open() {
            return Middle::List;
        }
        if width >= LIST + PANEL {
            return Middle::Both((width * 0.42).clamp(PANEL, width - LIST));
        }
        // With no room for both, the one with what is being edited.
        match self.selected {
            Some(Selected::Cue(cue)) if self.view.show.button(cue).is_some() => Middle::Panel,
            Some(_) => Middle::List,
            None => Middle::Panel,
        }
    }

    pub(super) fn panel(&mut self, ui: &mut Ui) {
        egui::Frame::new().inner_margin(12).show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::heading(ui, &self.tr.t("panel-title"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let close = ui.button(icon::X);
                    super::controls::named(&close, &self.tr.t("panel-close"));
                    if close.clicked() {
                        self.panel = Some(false);
                    }
                    let add = ui.button(icon::PLUS);
                    super::controls::named(&add, &self.tr.t("panel-add"));
                    Popup::menu(&add)
                        .show(|ui| self.when_open(ui, |s, ui| s.add_kinds(ui, Place::Panel)));
                });
            });
            ui.add_space(4.0);
            let show = self.view.show.clone();
            if show.panel.is_empty() {
                widgets::note(ui, &self.tr.t("panel-empty"));
                return;
            }
            let area = ScrollArea::vertical().id_salt("panel").auto_shrink(false);
            area.show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                // The bar that scrolls is over the right edge.
                let width = ui.available_width() - 12.0;
                let columns = ((width + GAP) / (WIDTH + GAP)).floor().max(1.0);
                let size = vec2((width + GAP) / columns - GAP, HEIGHT);
                for row in show.panel.chunks(columns as usize) {
                    ui.horizontal(|ui| {
                        for button in row {
                            self.panel_button(ui, size, button);
                        }
                    });
                }
            });
        });
    }

    fn panel_button(&mut self, ui: &mut Ui, size: egui::Vec2, button: &Button) {
        let cue = &button.cue;
        let id = cue.id;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let voice = self.view.voice(id).cloned();
        let timer = self.view.timer(id).copied();
        let is_broken = self.view.broken(id).is_some();
        let painter = ui.painter_at(rect);
        let (fill, hover) = if voice.is_some() {
            (theme::ON_AIR, theme::ON_AIR_HOVER)
        } else if is_broken {
            (theme::AMBER_BG, theme::AMBER_HOVER)
        } else {
            (theme::SURFACE, theme::NEUTRAL_800)
        };
        let fill = if response.hovered() { hover } else { fill };
        painter.rect_filled(rect, 0.0, fill);
        if let Some(colour) = cue.colour {
            let edge = rect.with_max_x(rect.left() + 6.0);
            painter.rect_filled(edge, 0.0, theme::colour(colour));
        }
        let span = self.view.span(id).filter(|(from, to)| to > from);
        let done = voice.as_ref().zip(span).map(|(voice, (from, to))| {
            ((voice.position_secs - from) / (to - from)).clamp(0.0, 1.0) as f32
        });
        // Faint, because the name is over it.
        let shape = rect.shrink2(vec2(8.0, 6.0));
        self.draw_shape(&painter, shape, id, done.unwrap_or(0.0), &BEHIND);
        if let Some(done) = done {
            let bar = rect.with_min_y(rect.bottom() - 4.0);
            let bar = bar.with_max_x(bar.left() + bar.width() * done);
            painter.rect_filled(bar, 0.0, theme::TEXT);
        }
        let is_chosen = self.selected == Some(Selected::Cue(id));
        let line = if is_chosen || response.has_focus() {
            Stroke::new(1.5, theme::ACCENT_300)
        } else {
            Stroke::new(1.0, theme::NEUTRAL_700)
        };
        painter.rect_stroke(rect, 0.0, line, StrokeKind::Inside);

        let side = if self.touch { TOUCH_EDIT } else { EDIT };
        let inside = rect.shrink2(vec2(14.0, 8.0));
        let above = inside.with_max_y(inside.center().y);
        let below = inside.with_min_y(inside.center().y);
        let edits = self.view.rehearses();
        let name_place = if edits {
            above.with_max_x(rect.right() - side - 6.0)
        } else {
            above
        };
        let name = name_of(cue);
        let (left, right) = (Align2::LEFT_CENTER, Align2::RIGHT_CENTER);
        let font = theme::semibold(15.0);
        widgets::line(&painter, name_place, left, &name, font, theme::TEXT);
        let time = match (&voice, &timer) {
            (Some(voice), _) if voice.looping == Looping::Yes => "∞".to_owned(),
            (None, Some(timer)) if timer.loading => icon::HOURGLASS.to_owned(),
            _ => self.time_text(cue),
        };
        let quiet = if voice.is_some() {
            theme::TEXT
        } else {
            theme::NEUTRAL_400
        };
        let font = theme::font(14.0);
        let ending = voice.as_ref().and_then(|voice| self.ending(voice));
        if ending == Some(true) {
            // The button is red already.
            let place = below.with_min_x(below.right() - 58.0);
            let place = place.expand2(vec2(5.0, -2.0));
            painter.rect_filled(place, 0.0, theme::TEXT);
            widgets::line(&painter, below, right, &time, font.clone(), theme::ON_AIR);
        } else {
            widgets::line(&painter, below, right, &time, font.clone(), quiet);
        }
        let key = match button.key.as_str() {
            "" => String::new(),
            key => self.key_name(key),
        };
        let sign = match (is_broken, timer.is_some()) {
            (true, _) => icon::WARNING,
            (_, true) => icon::TIMER,
            _ => "",
        };
        let small = [sign, key.as_str()].join(" ");
        widgets::line(&painter, below, left, small.trim(), font, theme::TEXT);

        let mut spoken = vec![self.tr.ta("panel-fire", &[("cue", &name)])];
        spoken.extend([key, time]);
        for (is, word) in [
            (voice.is_some(), "row-sounding"),
            (ending.is_some(), "voice-ending"),
            (is_broken, "row-broken"),
        ] {
            if is {
                spoken.push(self.tr.t(word));
            }
        }
        spoken.retain(|part| !part.is_empty());
        super::controls::named(&response, &spoken.join(", "));

        let corner = pos2(rect.right() - side, rect.top());
        let corner = Rect::from_min_size(corner, vec2(side, side));
        if edits {
            let place = ui.scope_id().with(("button-edit", id));
            let edit = ui.interact(corner, place, Sense::click());
            let says = self.tr.ta("panel-edit", &[("cue", &name)]);
            super::controls::named(&edit, &says);
            let colour = if edit.hovered() || edit.has_focus() {
                theme::TEXT
            } else {
                theme::NEUTRAL_400
            };
            let center = Align2::CENTER_CENTER;
            let font = theme::font(15.0);
            widgets::line(
                ui.painter(),
                corner,
                center,
                icon::PENCIL_SIMPLE,
                font,
                colour,
            );
            if edit.clicked() {
                self.details = true;
                self.select(ui, Selected::Cue(id));
            }
        }
        let on_edit = edits
            && response
                .interact_pointer_pos()
                .or(response.hover_pos())
                .is_some_and(|at| corner.contains(at));
        if self.used(ui, &response) && !on_edit {
            self.command(Command::Press(id));
        }
        Popup::context_menu(&response).show(|ui| {
            if ui.button(self.tr.t("panel-details")).clicked() {
                self.details = true;
                self.select(ui, Selected::Cue(id));
            }
            if self.view.is_locked() {
                return;
            }
            for (key, up) in [("panel-earlier", true), ("panel-later", false)] {
                if ui.button(self.tr.t(key)).clicked() {
                    self.move_button(id, up);
                }
            }
            let silent = self.view.voice(id).is_none();
            let remove = egui::Button::new(self.tr.t("cue-remove"));
            if ui.add_enabled(silent, remove).clicked() {
                self.remove_cue(id);
            }
        });
    }

    pub(super) fn move_button(&mut self, cue: CueId, up: bool) {
        let panel = &self.view.show.panel;
        let Some(at) = panel.iter().position(|button| button.cue.id == cue) else {
            return;
        };
        let to = if up { at.checked_sub(1) } else { Some(at + 1) };
        if let Some(to) = to.filter(|to| *to < panel.len()) {
            self.edit(Edit::MoveButton { cue, to });
        }
    }

    /// The key of a button, and what another press does (R47, R49).
    pub(super) fn button_editor(&mut self, ui: &mut Ui, button: &Button) {
        let id = button.cue.id;
        widgets::subheading(ui, &self.tr.t("field-button"));
        let label = widgets::field_label(ui, &self.tr.t("field-key"));
        let mut key = button.key.clone();
        ui.horizontal(|ui| {
            let waiting = self.capturing == Some(Capturing::Button(id));
            let text = match key.as_str() {
                _ if waiting => self.tr.t("key-press"),
                "" => self.tr.t("key-none"),
                key => self.key_name(key),
            };
            if ui.button(text).labelled_by(label).clicked() {
                self.capturing = (!waiting).then_some(Capturing::Button(id));
            }
            if !key.is_empty() {
                let remove = ui.button(icon::X);
                super::controls::named(&remove, &self.tr.t("key-remove"));
                if remove.clicked() {
                    key.clear();
                }
            }
        });
        let label = widgets::field_label(ui, &self.tr.t("field-again"));
        let name = |again| match again {
            Again::Restart => self.tr.t("again-restart"),
            Again::Stop => self.tr.t("again-stop"),
            Again::Over => self.tr.t("again-over"),
        };
        let mut again = button.again;
        let choice = egui::ComboBox::from_id_salt("again")
            .selected_text(name(again))
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for one in [Again::Restart, Again::Stop, Again::Over] {
                ui.selectable_value(&mut again, one, name(one));
            }
        });
        let _ = choice.response.labelled_by(label);
        if key != button.key || again != button.again {
            self.edit(Edit::UpdateButton {
                cue: id,
                key,
                again,
            });
        }
    }
}
