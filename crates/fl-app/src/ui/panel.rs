//! The panel: cues that are fired freely, in any order (U16).

use egui::{Align2, Color32, Popup, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::Looping;
use fl_model::{Again, Button, Command, Cue, CueId, CueKind, Edit};

use super::screen::{Capturing, Place, Screen, Selected};
use super::shape::Colours;
use super::view::name_of;
use super::{theme, widgets};

/// The least height of a button, and the most when there is room.
const HEIGHT: f32 = 66.0;
const TALLEST: f32 = 104.0;
/// The narrowest button.
const WIDTH: f32 = 160.0;
const GAP: f32 = 8.0;
/// The side of the control that opens the details, and the same for a finger.
const EDIT: f32 = 28.0;
const TOUCH_EDIT: f32 = 44.0;

/// The least width of the list and of the panel, side by side.
const LIST: f32 = 560.0;
const PANEL: f32 = 330.0;

/// How a button is painted: in the colour of its cue, or plain (U49).
struct Look {
    fill: Color32,
    line: Color32,
    /// What it played, from the left.
    played: Color32,
    wave: Color32,
}

fn look(cue: &Cue, sounds: bool, is_broken: bool, hovers: bool) -> Look {
    let ground = if hovers {
        theme::NEUTRAL_800
    } else {
        theme::NEUTRAL_900
    };
    let wave = if sounds { 0.30 } else { 0.18 };
    if is_broken && !sounds {
        return Look {
            fill: if hovers {
                theme::AMBER_HOVER
            } else {
                theme::AMBER_BG
            },
            line: theme::AMBER,
            played: theme::AMBER_BG,
            wave: theme::NEUTRAL_300.gamma_multiply(wave),
        };
    }
    let Some(colour) = cue.colour.map(theme::colour) else {
        return Look {
            fill: ground,
            line: if sounds {
                theme::ON_AIR_TEXT
            } else {
                theme::NEUTRAL_700
            },
            played: theme::ON_AIR,
            wave: theme::NEUTRAL_300.gamma_multiply(wave),
        };
    };
    if cue.off && !sounds {
        return Look {
            fill: ground,
            line: colour.gamma_multiply(0.4),
            played: ground,
            wave: theme::NEUTRAL_300.gamma_multiply(wave),
        };
    }
    Look {
        fill: ground.lerp_to_gamma(colour, if sounds { 0.18 } else { 0.10 }),
        line: colour,
        played: colour.gamma_multiply(0.42),
        wave: colour.gamma_multiply(wave),
    }
}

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
            let chosen = self.view.config.interface.panel_width;
            let chosen = (chosen > 0).then_some(chosen as f32);
            let chosen = self.panel_width.or(chosen).unwrap_or(width * 0.42);
            return Middle::Both(chosen.clamp(PANEL, width - LIST));
        }
        // With no room for both, the one with what is being edited.
        match self.selected {
            Some(Selected::Cue(cue)) if self.view.show.button(cue).is_some() => Middle::Panel,
            Some(_) => Middle::List,
            None => Middle::Panel,
        }
    }

    /// The border between the list and the panel, which can be moved (U24).
    /// `rect`: that of the panel.
    pub(super) fn panel_border(&mut self, ui: &Ui, rect: Rect) {
        let place = Rect::from_min_max(pos2(rect.left() - 11.0, rect.top() + 10.0), rect.max);
        let place = place.with_max_x(rect.left() - 1.0);
        let id = ui.scope_id().with("panel-border");
        let border = ui.interact(place, id, Sense::click_and_drag());
        let border = border.on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        let says = self.tr.t("panel-border");
        border.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Splitter, true, &says));
        if border.hovered() || border.dragged() {
            let line = Stroke::new(2.0, theme::ACCENT_300);
            ui.painter().vline(place.center().x, place.y_range(), line);
        }
        if let Some(at) = border.interact_pointer_pos().filter(|_| border.dragged()) {
            let middle = rect.left() - place.center().x;
            self.panel_width = Some(rect.right() - at.x - middle);
        }
        // Two clicks bring back the one that suits the window.
        let chosen = if border.double_clicked() {
            Some(0)
        } else {
            // As it is seen, not as far as the hand went.
            border.drag_stopped().then(|| rect.width().round() as u32)
        };
        if let Some(width) = chosen {
            self.panel_width = None;
            self.change_config(|config| config.interface.panel_width = width);
        }
    }

    pub(super) fn panel(&mut self, ui: &mut Ui) {
        let place = ui.max_rect();
        self.panel_seen = Some(place);
        self.drop_hint(ui, place);
        egui::Frame::new().inner_margin(12).show(ui, |ui| {
            ui.horizontal(|ui| {
                widgets::heading(ui, &self.tr.t("panel-title"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let close = ui.button(icon::X);
                    super::controls::named(&close, &self.tr.t("panel-close"));
                    if close.clicked() {
                        self.panel = Some(false);
                    }
                    let add = ui.button(icon::PLUS);
                    super::controls::named(&add, &self.tr.t("panel-add"));
                    Popup::menu(&add).show(|ui| {
                        self.when_open(ui, |s, ui| {
                            s.add_kinds(ui, Place::Panel);
                            ui.separator();
                            let one = !s.view.show.panel.is_empty();
                            let page = egui::Button::new(s.tr.t("page-new"));
                            if ui.add_enabled(one, page).clicked() {
                                s.new_page();
                            }
                        })
                    });
                    self.stop_panel(ui);
                });
            });
            ui.add_space(4.0);
            let show = self.view.show.clone();
            if show.panel.is_empty() {
                widgets::note(ui, &self.tr.t("panel-empty"));
                return;
            }
            self.page_tabs(ui);
            let buttons = show.panel.iter().filter(|b| self.is_on_page(b));
            let buttons: Vec<&Button> = buttons.collect();
            let area = ScrollArea::vertical().id_salt("panel").auto_shrink(false);
            area.show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                // The bar that scrolls is over the right edge.
                let width = ui.available_width() - 12.0;
                let columns = ((width + GAP) / (WIDTH + GAP)).floor().max(1.0);
                // They grow to fill the panel, up to where they look empty.
                let rows = buttons.len().div_ceil(columns as usize).max(1) as f32;
                let height = ((ui.available_height() + GAP) / rows - GAP).floor();
                let height = height.clamp(HEIGHT, TALLEST);
                let size = vec2((width + GAP) / columns - GAP, height);
                for row in buttons.chunks(columns as usize) {
                    ui.horizontal(|ui| {
                        for button in row {
                            self.panel_button(ui, size, button);
                        }
                    });
                }
            });
        });
    }

    /// What sounds or waits of the panel, on all its pages, and nothing of the
    /// list. It is there also when nothing does, so that nothing moves.
    fn stop_panel(&mut self, ui: &mut Ui) {
        let cues = self.view.show.panel.iter().map(|button| button.cue.id);
        let goes = |cue: &CueId| self.view.voice(*cue).is_some() || self.view.timer(*cue).is_some();
        let going: Vec<CueId> = cues.filter(goes).collect();
        let text = match going.len() {
            0 => icon::STOP.to_owned(),
            n => format!("{} {n}", icon::STOP),
        };
        let stop = ui.add_enabled(!going.is_empty(), egui::Button::new(text));
        let says = self.tr.t("panel-stop");
        let says = match going.len() {
            0 => says,
            n => format!("{says}: {n}"),
        };
        super::controls::named(&stop, &says);
        if self.used(ui, &stop) {
            for cue in going {
                self.command(Command::StopCue(cue));
            }
        }
    }

    fn panel_button(&mut self, ui: &mut Ui, size: egui::Vec2, button: &Button) {
        let cue = &button.cue;
        let id = cue.id;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        let voice = self.view.voice(id).cloned();
        let timer = self.view.timer(id).copied();
        let is_off = cue.off;
        let is_broken = self.view.broken(id).is_some() && !is_off;
        let painter = ui.painter_at(rect);
        let look = look(cue, voice.is_some(), is_broken, response.hovered());
        painter.rect_filled(rect, 0.0, look.fill);
        let span = self.view.span(id).filter(|(from, to)| to > from);
        let done = voice.as_ref().zip(span).map(|(voice, (from, to))| {
            ((voice.position_secs - from) / (to - from)).clamp(0.0, 1.0) as f32
        });
        let at = done.map(|done| rect.left() + rect.width() * done);
        if let Some(at) = at {
            painter.rect_filled(rect.with_max_x(at), 0.0, look.played);
        }
        // Faint, because the name is over it.
        let wave = [look.wave, look.wave];
        let colours = Colours {
            played: wave,
            left: wave,
        };
        let shape = rect.shrink2(vec2(0.0, 6.0));
        self.draw_shape(&painter, shape, id, done.unwrap_or(0.0), &colours);
        if let Some(at) = at {
            let line = Stroke::new(2.0, theme::NEUTRAL_100);
            painter.vline(at, rect.y_range(), line);
        }
        let is_chosen = self.selected == Some(Selected::Cue(id));
        let line = if is_chosen || response.has_focus() {
            Stroke::new(2.0, theme::NEUTRAL_100)
        } else {
            Stroke::new(if voice.is_some() { 2.0 } else { 1.0 }, look.line)
        };
        painter.rect_stroke(rect, 0.0, line, StrokeKind::Inside);

        let side = if self.touch { TOUCH_EDIT } else { EDIT };
        // The name and what is under it stay together in the middle.
        let inside =
            Rect::from_center_size(rect.center(), vec2(rect.width() - 24.0, HEIGHT - 16.0));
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
        let colour = match is_off && voice.is_none() {
            true => theme::NEUTRAL_500,
            false => theme::TEXT,
        };
        let dot = Rect::from_center_size(
            pos2(name_place.left() + 4.0, name_place.center().y),
            vec2(8.0, 8.0),
        );
        let tone = cue.colour.map_or(theme::NEUTRAL_500, theme::colour);
        painter.rect_filled(dot, 0.0, tone);
        let name_place = name_place.with_min_x(name_place.left() + 16.0);
        widgets::line(&painter, name_place, left, &name, font, colour);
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
            // Red alone would not be seen on some colours.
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
            _ if voice.as_ref().is_some_and(|voice| voice.paused) => icon::PAUSE,
            _ if is_off => icon::PROHIBIT,
            (true, _) => icon::WARNING,
            (_, true) => icon::TIMER,
            _ if voice.is_some() => icon::SPEAKER_HIGH,
            _ => "",
        };
        let audio = match &cue.kind {
            CueKind::Audio(audio) => Some(audio),
            _ => None,
        };
        let loops = audio.is_some_and(|audio| !audio.part.loops.is_empty());
        let alone = audio.is_some_and(|audio| audio.clears.is_some());
        let mut small = vec![sign, key.as_str()];
        small.extend(loops.then_some(icon::REPEAT));
        small.extend(alone.then_some(icon::HAND));
        small.retain(|part| !part.is_empty());
        let small = small.join(" ");
        widgets::line(&painter, below, left, small.trim(), font, theme::TEXT);

        let mut spoken = vec![self.tr.ta("panel-fire", &[("cue", &name)])];
        spoken.extend([key, time]);
        for (is, word) in [
            (voice.is_some(), "row-sounding"),
            (ending.is_some(), "voice-ending"),
            (is_broken, "row-broken"),
            (is_off, "row-off"),
            (
                voice.as_ref().is_some_and(|voice| voice.paused),
                "row-paused",
            ),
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
            // In both modes, as in the strip of what sounds.
            if voice.is_some() && ui.button(self.tr.t("voice-stop")).clicked() {
                self.command(Command::StopCue(id));
            }
            if ui.button(self.tr.t("panel-details")).clicked() {
                self.details = true;
                self.select(ui, Selected::Cue(id));
            }
            if self.view.is_locked() {
                return;
            }
            let own = self.view.controls.is_none();
            if own && audio.is_some() && ui.button(self.tr.t("part-open")).clicked() {
                self.details = true;
                self.select(ui, Selected::Cue(id));
                self.open_part(id);
            }
            if let Some(colour) = self.colours(ui, Some(cue.colour)) {
                self.change_cue(id, |cue| cue.colour = colour);
                ui.close();
            }
            ui.separator();
            if ui.button(self.tr.t("cue-duplicate")).clicked() {
                self.duplicate(id);
            }
            let turn = if is_off {
                "cue-turn-on"
            } else {
                "cue-turn-off"
            };
            if ui.button(self.tr.t(turn)).clicked() {
                self.change_cue(id, |cue| cue.off = !cue.off);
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
        let page = panel.get(at).map(|button| &button.page);
        // The next one on its page, over those of others.
        let mut same = panel.iter().enumerate();
        let same = same
            .by_ref()
            .filter(|(n, button)| Some(&button.page) == page && (up == (*n < at)) && *n != at)
            .map(|(n, _)| n);
        let to = if up { same.max() } else { same.min() };
        if let Some(to) = to {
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
        self.page_editor(ui, button);
        if key != button.key || again != button.again {
            self.edit(Edit::UpdateButton {
                cue: id,
                key,
                again,
                page: button.page.clone(),
            });
        }
    }
}
