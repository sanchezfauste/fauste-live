//! The details of the row that is selected (U2).

use egui::{ComboBox, DragValue, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use egui_phosphor::regular as icon;
use fl_model::{
    AtEnd, AudioCue, Button, Channels, Clears, Colour, Command, Cue, CueId, CueKind, Curve, Duck,
    Edit, FadeCue, Fit, GoToCue, GroupCue, InOrder, Layout, LeaveCue, Level, OutputId, Picture,
    Scene, ScreenText, Send, StillCue, StopCue, StopTarget, TextPlace, Then, WaitCue,
};

use super::compact::Size;
use super::controls::named;
use super::screen::{Field, Request, Screen, Selected};
use super::view::full_name;
use super::{fader, theme, widgets};

const COLOURS: [(Colour, &str); 9] = [
    (Colour::Red, "colour-red"),
    (Colour::Orange, "colour-orange"),
    (Colour::Yellow, "colour-yellow"),
    (Colour::Green, "colour-green"),
    (Colour::Teal, "colour-teal"),
    (Colour::Blue, "colour-blue"),
    (Colour::Violet, "colour-violet"),
    (Colour::Pink, "colour-pink"),
    (Colour::Grey, "colour-grey"),
];

impl Screen {
    pub(super) fn editor(&mut self, ui: &mut Ui) {
        let Some(selected) = self.selected else {
            return;
        };
        let several = self.several();
        ui.horizontal(|ui| {
            let title = match selected {
                _ if let Some(cues) = &several => self.tr.tn("scene-cues", cues.len()),
                Selected::Cue(_) => self.tr.t("editor-cue"),
                Selected::Scene(_) => self.tr.t("editor-scene"),
            };
            ui.label(RichText::new(title).font(theme::semibold(16.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let close = ui.add(widgets::sign(ui, icon::X));
                named(&close, &self.tr.t("editor-close"));
                if close.clicked() {
                    self.selected = None;
                }
                if let Selected::Cue(id) = selected
                    && several.is_none()
                {
                    self.play_button(ui, id);
                }
                // Also in Show (R58).
                if let Selected::Cue(id) = selected
                    && several.is_none()
                    && self
                        .view
                        .show
                        .cue(id)
                        .is_some_and(|cue| cue.file().is_some())
                {
                    self.listen_button(ui, id);
                }
            });
        });
        if let Some(cues) = several {
            let area = egui::ScrollArea::vertical().id_salt("several");
            area.auto_shrink(false).show(ui, |ui| {
                self.leave_bar(ui);
                self.when_open(ui, |s, ui| s.several_editor(ui, &cues));
            });
            return;
        }
        let area = egui::ScrollArea::vertical().id_salt(("editor", selected));
        area.auto_shrink(false).show(ui, |ui| {
            self.leave_bar(ui);
            match selected {
                Selected::Cue(id) => {
                    if let Some(cue) = self.view.show.cue(id).cloned() {
                        self.cue_editor(ui, &cue);
                    }
                }
                Selected::Scene(id) => {
                    if let Some(scene) = self.view.show.scene(id).cloned() {
                        self.when_open(ui, |s, ui| s.scene_editor(ui, &scene));
                    }
                }
            }
        });
    }

    fn cue_editor(&mut self, ui: &mut Ui, cue: &Cue) {
        let id = cue.id;
        let button = self.view.show.button(id).cloned();
        let in_panel = button.is_some();
        ui.horizontal_wrapped(|ui| {
            if self.size != Size::Wide {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.spacing_mut().button_padding.x = 8.0;
            }
            // Its file is in the other computer.
            let own = self.view.controls.is_none();
            if own && cue.file().is_some() {
                let open = format!("{} {}", icon::SLIDERS_HORIZONTAL, self.tr.t("part-open"));
                let open = ui.button(open);
                named(&open, &self.tr.t("part-open"));
                if open.clicked() {
                    self.open_part(id);
                }
            }
            if !in_panel && cue.rests() && ui.button(self.tr.t("cue-to-standby")).clicked() {
                self.command(Command::Standby(id));
            }
            if self.view.is_locked() {
                ui.disable();
            }
            self.move_buttons(ui, Selected::Cue(id));
            // A cue that sounds stays (R15).
            let silent = self.view.voice(id).is_none();
            let is_group = matches!(cue.kind, CueKind::Group(_));
            let says = if is_group && !in_panel {
                "group-undo"
            } else {
                "cue-remove"
            };
            let text = self.tr.t(says);
            // On a small screen all of them are in one row.
            let remove = match self.size == Size::Wide || is_group {
                true => egui::Button::new(&text),
                false => widgets::sign(ui, icon::TRASH),
            };
            let remove = ui.add_enabled(silent, remove);
            named(&remove, &text);
            if remove.clicked() {
                self.remove_cue(id);
            }
            if is_group && !in_panel {
                let all = self.view.show.with_blocks(&[id]);
                let silent = all.iter().all(|cue| self.view.voice(*cue).is_none());
                let remove = egui::Button::new(self.tr.t("group-remove-all"));
                if ui.add_enabled(silent, remove).clicked() {
                    self.edit(Edit::RemoveCues(all));
                }
            }
            if self.view.show.holder(id).is_some() && ui.button(self.tr.t("group-out")).clicked() {
                self.edit(Edit::TakeOut(vec![id]));
            }
        });
        self.when_open(ui, |s, ui| s.cue_fields(ui, cue, button.as_ref()));
    }

    fn cue_fields(&mut self, ui: &mut Ui, cue: &Cue, button: Option<&Button>) {
        let id = cue.id;
        ui.add_space(4.0);
        // On a small screen in two parts, each with little to scroll (U58).
        let all = self.size == Size::Wide;
        if !all {
            let parts = [(false, "editor-cue"), (true, "field-chain")];
            let parts = parts.map(|(part, key)| (part, self.tr.t(key)));
            let chosen = widgets::tabs(ui, self.in_chain, &parts);
            self.in_chain = chosen.unwrap_or(self.in_chain);
        }
        if all || !self.in_chain {
            self.own_fields(ui, cue, button);
        }
        if all || self.in_chain {
            if !matches!(cue.kind, CueKind::GoTo(_)) {
                self.chain_editor(ui, cue, button.is_some());
            }
            self.settings_editor(ui, Some(id), &[id]);
        }
    }

    fn own_fields(&mut self, ui: &mut Ui, cue: &Cue, button: Option<&Button>) {
        let id = cue.id;
        let number = (Field::CueNumber(id), &*cue.number);
        self.title_fields(ui, number, (Field::CueName(id), &cue.name));
        // The level is what is touched most.
        if let CueKind::Audio(audio) = &cue.kind {
            self.level_editor(ui, id, audio);
        }
        let label = self.tr.t("field-notes");
        self.text_field(ui, Field::CueNotes(id), &label, &cue.notes, 3);
        if let Some(colour) = self.colours(ui, Some(cue.colour)) {
            self.change_cue(id, |cue| cue.colour = colour);
        }
        match &cue.kind {
            CueKind::Audio(audio) => self.audio_editor(ui, id, audio),
            CueKind::Fade(fade) => self.fade_editor(ui, id, fade),
            CueKind::Stop(stop) => self.stop_editor(ui, id, *stop),
            CueKind::Leave(leave) => self.leave_editor(ui, id, *leave),
            CueKind::Wait(wait) => {
                let label = self.tr.t("field-duration");
                if let Some(duration_ms) = seconds(ui, &label, wait.duration_ms) {
                    let kind = CueKind::Wait(WaitCue { duration_ms });
                    self.change_cue(id, |cue| cue.kind = kind);
                }
            }
            CueKind::Group(group) => self.group_editor(ui, id, group),
            CueKind::Still(still) => self.still_editor(ui, id, still),
            CueKind::GoTo(jump) => self.jump_editor(ui, id, *jump),
            CueKind::Message(message) => self.message_editor(ui, id, message),
        }
        if let Some(button) = button {
            self.button_editor(ui, button);
        }
        ui.add_space(6.0);
        let mut off = cue.off;
        let turn = ui.checkbox(&mut off, self.tr.t("field-off"));
        if turn.on_hover_text(self.tr.t("field-off-more")).changed() {
            self.change_cue(id, |cue| cue.off = off);
        }
    }

    /// The number and the name, side by side.
    fn title_fields(&mut self, ui: &mut Ui, number: (Field, &str), name: (Field, &str)) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(76.0);
                let label = self.tr.t("field-number");
                self.text_field(ui, number.0, &label, number.1, 1);
            });
            ui.vertical(|ui| {
                let label = self.tr.t("field-name");
                self.text_field(ui, name.0, &label, name.1, 1);
            });
        });
    }

    fn move_buttons(&mut self, ui: &mut Ui, selected: Selected) {
        for (sign, key, up) in [
            (icon::ARROW_UP, "move-up", true),
            (icon::ARROW_DOWN, "move-down", false),
        ] {
            let button = ui.add(widgets::sign(ui, sign));
            named(&button, &self.tr.t(key));
            if button.clicked() {
                if let Selected::Cue(cue) = selected {
                    self.move_button(cue, up);
                }
                self.move_by_one(selected, up);
            }
        }
    }

    /// `now`: the one that is chosen, if there is only one. Returns the new
    /// one.
    pub(super) fn colours(
        &self,
        ui: &mut Ui,
        now: Option<Option<Colour>>,
    ) -> Option<Option<Colour>> {
        let mut new = None;
        widgets::field_label(ui, &self.tr.t("field-colour"));
        // For a finger, as large as all of them in one row can be.
        let side = match self.touch {
            true => ((ui.available_width() - 9.0 * 4.0) / 10.0).clamp(24.0, 40.0),
            false => 24.0,
        };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = if self.touch { 4.0 } else { 6.0 };
            let none = (None, "colour-none");
            let all = COLOURS.iter().map(|(colour, key)| (Some(*colour), *key));
            for (colour, key) in std::iter::once(none).chain(all) {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                let chosen = now == Some(colour);
                let name = self.tr.t(key);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, &name)
                });
                let painter = ui.painter();
                match colour {
                    Some(colour) => {
                        painter.rect_filled(rect.shrink(3.0), 0.0, theme::colour(colour));
                    }
                    None => {
                        let line = Stroke::new(1.0, theme::NEUTRAL_500);
                        painter.rect_stroke(rect.shrink(3.0), 0.0, line, StrokeKind::Inside);
                    }
                }
                if chosen || response.has_focus() {
                    let line = Stroke::new(2.0, theme::NEUTRAL_100);
                    painter.rect_stroke(rect, 0.0, line, StrokeKind::Inside);
                }
                if response.on_hover_text(name).clicked() {
                    new = Some(colour);
                }
            }
        });
        new
    }

    fn audio_editor(&mut self, ui: &mut Ui, id: CueId, audio: &AudioCue) {
        self.file_name(ui, id, &audio.file);
        // The file of a cue that sounds stays (R15).
        let silent = self.view.voice(id).is_none();
        let change = egui::Button::new(self.tr.t("file-change"));
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(silent, change).clicked() {
                self.ask(Request::PickFileFor(id));
            }
        });
        self.propose_buttons(ui, &[id]);
    }

    fn level_editor(&mut self, ui: &mut Ui, id: CueId, audio: &AudioCue) {
        let label = self.tr.t("field-level");
        if let Some(level) = fader::level(ui, &label, audio.level) {
            self.change_audio(id, |audio| audio.level = level);
        }
    }

    /// Where it sounds.
    pub(super) fn outputs_editor(&mut self, ui: &mut Ui, id: CueId, audio: &AudioCue) {
        self.level_editor(ui, id, audio);
        widgets::subheading(ui, &self.tr.t("field-sends"));
        // One output needs no level of its own.
        let levels = self.view.show.outputs.len() > 1;
        if let Some(sends) = self.sends(ui, &audio.sends, Send::to, levels) {
            self.change_audio(id, |audio| audio.sends = sends);
        }
        self.channels_editor(ui, id, audio.channels.as_deref());
    }

    /// What it does to the others.
    pub(super) fn others_editor(&mut self, ui: &mut Ui, id: CueId, audio: &AudioCue) {
        self.duck_editor(ui, id, audio.duck);
        self.clears_editor(ui, id, audio.clears);
    }

    /// The outputs, each with its level and its balance when it is chosen.
    /// `new`: what one starts with.
    fn sends(
        &self,
        ui: &mut Ui,
        sends: &[Send],
        new: impl Fn(OutputId) -> Send,
        levels: bool,
    ) -> Option<Vec<Send>> {
        let mut all = sends.to_vec();
        for output in &self.view.show.outputs {
            let of_it = |send: &Send| send.output == output.id;
            let mut on = all.iter().any(of_it);
            if ui.checkbox(&mut on, &output.name).changed() {
                all.retain(|send| !of_it(send));
                if on {
                    all.push(new(output.id));
                }
            }
            let Some(send) = all.iter_mut().find(|send| of_it(send)) else {
                continue;
            };
            let named = [("output", output.name.as_str())];
            if levels {
                let label = self.tr.ta("send-level", &named);
                if let Some(level) = fader::level(ui, &label, send.level) {
                    send.level = level;
                }
            }
            if output.layout == Layout::Stereo {
                let label = self.tr.ta("send-balance", &named);
                if let Some(balance) = fader::balance(ui, &label, send.balance) {
                    send.balance = balance;
                }
            }
        }
        (all != sends).then_some(all)
    }

    fn file_name(&self, ui: &mut Ui, id: CueId, file: &std::path::Path) {
        widgets::field_label(ui, &self.tr.t("field-file"));
        let whole = file.display().to_string();
        let name = file.file_name().unwrap_or_default();
        let name = egui::Label::new(name.to_string_lossy().into_owned()).truncate();
        ui.add(name).on_hover_text(whole);
        if let Some(why) = self.view.broken(id) {
            let why = format!("{} {} {why}", icon::WARNING, self.tr.t("file-broken"));
            ui.add(egui::Label::new(RichText::new(why).color(theme::AMBER_TEXT)).wrap());
        }
    }

    /// A picture, a text or black (U33, U39).
    fn still_editor(&mut self, ui: &mut Ui, id: CueId, still: &StillCue) {
        let mut new = still.clone();
        if let Some(file) = &still.file {
            self.file_name(ui, id, file);
            if ui.button(self.tr.t("file-change")).clicked() {
                self.ask(Request::PickFileFor(id));
            }
            self.fit(ui, &mut new.fit);
        }
        if let Some(words) = still.words() {
            let label = self.tr.t("field-text");
            self.text_field(ui, Field::ScreenText(id), &label, &words.text, 3);
        }
        if let Some(words) = new.text.as_mut().filter(|_| still.file.is_none()) {
            let label = widgets::field_label(ui, &self.tr.t("text-size"));
            let size = DragValue::new(&mut words.size).range(ScreenText::SIZES);
            widgets::number(ui, size.suffix(" %").speed(0.1).update_while_editing(false))
                .labelled_by(label);
            let places = [
                (TextPlace::Top, "place-top"),
                (TextPlace::Middle, "place-middle"),
                (TextPlace::Bottom, "place-bottom"),
            ];
            self.one_of(ui, "text-place", &mut words.place, &places);
        }
        let label = self.tr.t("field-seen-fade");
        if let Some(fade_ms) = seconds(ui, &label, still.fade_ms) {
            new.fade_ms = fade_ms;
        }
        if still.words().is_some() {
            widgets::note(ui, &self.tr.t("text-note"));
        }
        if new != *still {
            self.change_cue(id, |cue| cue.kind = CueKind::Still(new));
        }
    }

    /// How a video is seen (U33).
    pub(super) fn picture_editor(&mut self, ui: &mut Ui, id: CueId, audio: &AudioCue) {
        if audio.picture.is_none() && !fl_video::is_video(&audio.file) {
            return;
        }
        ui.add_space(8.0);
        let mut on = audio.picture.is_some();
        let mut new = audio.picture;
        if ui.checkbox(&mut on, self.tr.t("field-picture")).changed() {
            new = on.then(Picture::default);
        }
        if let Some(picture) = &mut new {
            self.fit(ui, &mut picture.fit);
            let label = self.tr.t("field-seen-fade");
            if let Some(fade_ms) = seconds(ui, &label, picture.fade_ms) {
                picture.fade_ms = fade_ms;
            }
            let ends = [(AtEnd::Black, "end-black"), (AtEnd::Stay, "end-stay")];
            self.one_of(ui, "field-at-end", &mut picture.at_end, &ends);
        }
        if new != audio.picture {
            self.change_audio(id, |audio| audio.picture = new);
        }
    }

    fn fit(&self, ui: &mut Ui, fit: &mut Fit) {
        let ways = [(Fit::Whole, "fit-whole"), (Fit::Fill, "fit-fill")];
        self.one_of(ui, "field-fit", fit, &ways);
    }

    fn one_of<T: Copy + PartialEq>(
        &self,
        ui: &mut Ui,
        key: &str,
        value: &mut T,
        all: &[(T, &str)],
    ) {
        let label = widgets::field_label(ui, &self.tr.t(key));
        let now = all.iter().find(|(one, _)| one == value);
        let choice = ComboBox::from_id_salt(key)
            .selected_text(now.map(|(_, key)| self.tr.t(key)).unwrap_or_default())
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for (one, key) in all {
                ui.selectable_value(value, *one, self.tr.t(key));
            }
        });
        let _ = choice.response.labelled_by(label);
    }

    /// Which channels of its file go to each side (R50).
    fn channels_editor(&mut self, ui: &mut Ui, id: CueId, chosen: Option<&Channels>) {
        let count = self.view.channels(id);
        // Stereo and mono have nothing to choose, but a choice can be taken away.
        if chosen.is_none() && count.is_none_or(|count| count <= 2) {
            return;
        }
        ui.add_space(8.0);
        let mut on = chosen.is_some();
        let mut new = chosen.cloned();
        if ui.checkbox(&mut on, self.tr.t("field-channels")).changed() {
            new = on.then(Channels::default);
        }
        if let Some(new) = &mut new {
            let sides = [
                ("channel-left", &mut new.left),
                ("channel-right", &mut new.right),
            ];
            for (side, places) in sides {
                let side = self.tr.t(side);
                widgets::field_label(ui, &side);
                let last = places.iter().max().map_or(0, |last| last.saturating_add(1));
                ui.horizontal_wrapped(|ui| {
                    for place in 0..count.unwrap_or(last) {
                        let mut plays = places.contains(&place);
                        let number = (u32::from(place) + 1).to_string();
                        let name = format!("{side} {number}");
                        let response = ui.checkbox(&mut plays, number);
                        response.widget_info(|| {
                            egui::WidgetInfo::selected(egui::Role::CheckBox, true, plays, &name)
                        });
                        if response.changed() {
                            places.retain(|one| *one != place);
                            if plays {
                                places.push(place);
                                places.sort_unstable();
                            }
                        }
                    }
                });
            }
            if new.valid(count).as_ref() != Some(new) {
                widgets::note(ui, &self.tr.t("channels-ignored"));
            }
        }
        if new.as_ref() != chosen {
            self.change_audio(id, |audio| audio.channels = new.map(Box::new));
        }
    }

    /// What it does to the others while it sounds (R55).
    fn duck_editor(&mut self, ui: &mut Ui, id: CueId, duck: Option<Duck>) {
        ui.add_space(8.0);
        let mut on = duck.is_some();
        let mut new = duck;
        if ui.checkbox(&mut on, self.tr.t("field-duck")).changed() {
            new = on.then(Duck::default);
        }
        if let Some(duck) = &mut new {
            let label = self.tr.t("duck-level");
            if let Some(level) = fader::level_up_to(ui, &label, duck.level, 0.0) {
                duck.level = level;
            }
            if let Some(ms) = seconds(ui, &self.tr.t("duck-down"), duck.down_ms) {
                duck.down_ms = ms;
            }
            if let Some(ms) = seconds(ui, &self.tr.t("duck-up"), duck.up_ms) {
                duck.up_ms = ms;
            }
        }
        if new != duck {
            self.change_audio(id, |audio| audio.duck = new);
        }
    }

    /// What it stops when it starts (R92).
    fn clears_editor(&mut self, ui: &mut Ui, id: CueId, clears: Option<Clears>) {
        ui.add_space(8.0);
        let mut on = clears.is_some();
        let mut new = clears;
        if ui.checkbox(&mut on, self.tr.t("field-clears")).changed() {
            new = on.then(Clears::default);
        }
        if let Some(clears) = &mut new {
            if let Some(ms) = seconds(ui, &self.tr.t("field-fade"), clears.fade_ms) {
                clears.fade_ms = ms;
            }
            ui.checkbox(&mut clears.panel, self.tr.t("clears-panel"));
        }
        if new != clears {
            self.change_audio(id, |audio| audio.clears = new);
        }
    }

    pub(super) fn change_audio(&mut self, id: CueId, change: impl FnOnce(&mut AudioCue)) {
        self.change_cue(id, |cue| {
            if let CueKind::Audio(audio) = &mut cue.kind {
                change(audio);
            }
        });
    }

    fn fade_editor(&mut self, ui: &mut Ui, id: CueId, fade: &FadeCue) {
        let mut new = fade.clone();
        let label = self.tr.t("field-target");
        if let Some(Some(target)) = self.target_choice(ui, &label, Some(fade.target), false) {
            new.target = target;
        }
        let names = [fade.target, new.target].map(|id| self.acting_name("fade-named", id));
        let mut on = fade.level.is_some();
        if ui.checkbox(&mut on, self.tr.t("fade-level")).changed() {
            new.level = on.then_some(Level::OFF);
        }
        if let Some(level) = fade.level {
            let label = self.tr.t("field-to-level");
            if let Some(level) = fader::level(ui, &label, level) {
                new.level = Some(level);
            }
        }
        widgets::field_label(ui, &self.tr.t("fade-sends"));
        // From what the target has there, which the operator then changes.
        let target = self.view.show.cue(new.target).cloned();
        let there = |output| {
            let sends = match target.as_ref().map(|cue| &cue.kind) {
                Some(CueKind::Audio(audio)) => audio.sends.as_slice(),
                _ => &[],
            };
            let own = sends.iter().find(|send| send.output == output);
            own.copied().unwrap_or(Send::to(output))
        };
        if let Some(sends) = self.sends(ui, &fade.sends, there, true) {
            new.sends = sends;
        }
        if new.level.is_none() && new.sends.is_empty() && !new.stop_target {
            widgets::note(ui, &self.tr.t("fade-nothing"));
        }
        let label = self.tr.t("field-duration");
        if let Some(ms) = seconds(ui, &label, fade.duration_ms) {
            new.duration_ms = ms;
        }
        let label = widgets::field_label(ui, &self.tr.t("field-curve"));
        let name = |curve| match curve {
            Curve::Linear => self.tr.t("curve-linear"),
            Curve::EqualPower => self.tr.t("curve-equal-power"),
        };
        let choice = ComboBox::from_id_salt("curve").selected_text(name(fade.curve));
        let choice = choice.show_ui(ui, |ui| {
            for curve in [Curve::EqualPower, Curve::Linear] {
                ui.selectable_value(&mut new.curve, curve, name(curve));
            }
        });
        let _ = choice.response.labelled_by(label);
        ui.checkbox(&mut new.stop_target, self.tr.t("field-stop-target"));
        if new != *fade {
            self.change_acting(id, CueKind::Fade(new), names);
        }
    }

    /// What it acts on may be another one, and a name that said on which, as it
    /// was given when it was added, follows it.
    fn change_acting(&mut self, id: CueId, kind: CueKind, [old, new]: [String; 2]) {
        self.change_cue(id, |cue| {
            cue.kind = kind;
            if cue.name == old {
                cue.name = new;
            }
        });
    }

    fn stop_editor(&mut self, ui: &mut Ui, id: CueId, stop: StopCue) {
        let mut new = stop;
        let target = match stop.target {
            StopTarget::Cue(cue) => Some(cue),
            StopTarget::All => None,
        };
        let label = self.tr.t("field-target");
        if let Some(target) = self.target_choice(ui, &label, target, true) {
            new.target = target.map_or(StopTarget::All, StopTarget::Cue);
        }
        let label = self.tr.t("field-fade");
        if let Some(ms) = seconds(ui, &label, stop.fade_ms) {
            new.fade_ms = ms;
        }
        if new != stop {
            let names = [stop.target, new.target].map(|target| self.stop_name(target));
            self.change_acting(id, CueKind::Stop(new), names);
        }
    }

    fn leave_editor(&mut self, ui: &mut Ui, id: CueId, leave: LeaveCue) {
        let label = self.tr.t("field-target");
        if let Some(Some(target)) = self.target_choice(ui, &label, Some(leave.target), false) {
            let names = [leave.target, target].map(|id| self.acting_name("leave-named", id));
            self.change_acting(id, CueKind::Leave(LeaveCue { target }), names);
        }
        if self.view.show.cue(leave.target).is_some() && !self.has_loop(leave.target) {
            self.warning(ui, &self.tr.t("leave-no-loop"));
        }
        widgets::note(ui, &self.tr.t("leave-note"));
    }

    fn jump_editor(&mut self, ui: &mut Ui, id: CueId, jump: GoToCue) {
        let label = self.tr.t("field-go-to");
        let cues = self.landings();
        if let Some(Some(target)) = self.choice_of(ui, &label, &cues, Some(jump.target), false) {
            let names = [jump.target, target].map(|id| self.jump_name(id));
            self.change_acting(id, CueKind::GoTo(GoToCue { target }), names);
        }
        widgets::note(ui, &self.tr.t("go-to-note"));
    }

    /// What it waits, and what comes after it (R41, R42).
    fn chain_editor(&mut self, ui: &mut Ui, cue: &Cue, in_panel: bool) {
        // On a small screen it is the name of its part.
        if self.size == Size::Wide {
            widgets::subheading(ui, &self.tr.t("field-chain"));
        }
        let label = self.tr.t("field-wait");
        if let Some(ms) = seconds(ui, &label, cue.wait_ms) {
            self.change_cue(cue.id, |cue| cue.wait_ms = ms);
        }
        // Nothing comes after a cue of the panel.
        if in_panel {
            return;
        }
        self.time_editor(ui, cue);
        let label = widgets::field_label(ui, &self.tr.t("field-then"));
        let after_ms = match cue.then {
            Then::Nothing | Then::AtGo => 0,
            Then::Continue { after_ms } | Then::Follow { after_ms } => after_ms,
        };
        let choices = [
            (Then::Nothing, "then-nothing"),
            (Then::Continue { after_ms }, "then-continue"),
            (Then::Follow { after_ms }, "then-follow"),
            (Then::AtGo, "then-at-go"),
        ];
        let now = choices.iter().find(|(then, _)| *then == cue.then);
        let shown = now.map(|(_, key)| self.tr.t(key)).unwrap_or_default();
        let mut new = cue.then;
        let choice = ComboBox::from_id_salt("then")
            .selected_text(shown)
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for (then, key) in choices
                .into_iter()
                .filter(|(then, _)| cue.kind.takes(*then))
            {
                ui.selectable_value(&mut new, then, self.tr.t(key));
            }
        });
        let _ = choice.response.labelled_by(label);
        if let Then::Continue { after_ms } | Then::Follow { after_ms } = &mut new {
            let label = self.tr.t("field-after");
            if let Some(ms) = seconds(ui, &label, *after_ms) {
                *after_ms = ms;
            }
        }
        if new != Then::Nothing && self.view.show.holder(cue.id).is_some() {
            widgets::note(ui, &self.tr.t("then-in-group"));
        } else if matches!(new, Then::Continue { .. } | Then::Follow { .. }) {
            let next = self.view.show.following(cue.id);
            let next = next.and_then(|id| self.view.show.cue(id)).map(full_name);
            let says = match next {
                Some(next) => self.tr.ta("then-next", &[("cue", &next)]),
                None => self.tr.t("then-none"),
            };
            widgets::note(ui, &says);
        }
        if new == Then::AtGo {
            widgets::note(ui, &self.tr.t("at-go-note"));
        }
        if new != cue.then {
            self.change_cue(cue.id, |cue| cue.then = new);
        }
    }

    /// The time of the day at which it is fired (R101).
    fn time_editor(&mut self, ui: &mut Ui, cue: &Cue) {
        let mut on = cue.at.is_some();
        let mut new = cue.at;
        if ui.checkbox(&mut on, self.tr.t("field-at")).changed() {
            new = on.then_some(21 * 3600);
        }
        if let Some(at) = &mut new {
            let (mut hours, mut minutes, mut secs) = (*at / 3600, *at / 60 % 60, *at % 60);
            ui.horizontal(|ui| {
                let parts = [
                    ("at-hours", &mut hours, 23),
                    ("at-minutes", &mut minutes, 59),
                    ("at-seconds", &mut secs, 59),
                ];
                for (key, value, most) in parts {
                    let field = DragValue::new(value)
                        .range(0..=most)
                        .speed(0.1)
                        .custom_formatter(|value, _| format!("{value:02}"))
                        .update_while_editing(false);
                    named(&widgets::number(ui, field), &self.tr.t(key));
                }
            });
            *at = hours * 3600 + minutes * 60 + secs;
            widgets::note(ui, &self.tr.t("at-note"));
        }
        if new != cue.at {
            self.change_cue(cue.id, |cue| cue.at = new);
        }
    }

    /// How it fires its cues, and which ones (U43).
    fn group_editor(&mut self, ui: &mut Ui, id: CueId, group: &GroupCue) {
        widgets::subheading(ui, &self.tr.t("group-how"));
        let mut new = group.clone();
        let nests = |cue: &CueId| self.view.show.order(*cue).is_some();
        // One in order holds no other (R97).
        let can_order = !group.cues.iter().any(nests);
        for (ordered, key, sign) in [
            (false, "group-at-once", icon::STACK),
            (true, "group-in-order", icon::LIST_NUMBERS),
        ] {
            let text = format!("{sign}  {}", self.tr.t(key));
            let now = group.order.is_some() == ordered;
            let choice = ui.add_enabled(!ordered || can_order, egui::RadioButton::new(now, text));
            let name = self.tr.t(key);
            choice.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::RadioButton, true, now, &name)
            });
            if choice.clicked() && !now {
                new.order = ordered.then(InOrder::default);
            }
        }
        if let Some(order) = &mut new.order {
            self.order_editor(ui, order);
        }
        let says = match group.order {
            Some(_) => "group-note-order",
            None => "group-note",
        };
        widgets::note(ui, &self.tr.t(says));
        widgets::subheading(ui, &self.tr.t("field-group"));
        if group.cues.is_empty() {
            widgets::note(ui, &self.tr.t("group-empty"));
        }
        let mut edit = None;
        let show = self.view.show.clone();
        if !show.elsewhere(id).is_empty() {
            self.warning(ui, &self.tr.t("group-elsewhere"));
            if ui.button(self.tr.t("group-bring")).clicked() {
                let cues = show.to_bring(id);
                edit = Some(Edit::PutInto { group: id, cues });
            }
        }
        let is_seen = |cue: CueId| show.holder(cue) == Some(id);
        for (place, cue) in group.cues.iter().enumerate() {
            ui.horizontal(|ui| {
                let found = show.cue(*cue).map(full_name);
                let name = found.unwrap_or_else(|| self.tr.t("target-missing"));
                let remove = ui.button(icon::X);
                named(&remove, &self.tr.ta("group-remove", &[("cue", &name)]));
                if remove.clicked() {
                    if is_seen(*cue) {
                        edit = Some(Edit::TakeOut(vec![*cue]));
                    } else {
                        new.cues.remove(place);
                    }
                }
                let before = place.checked_sub(1);
                let up = egui::Button::new(icon::ARROW_UP);
                let up = ui.add_enabled(before.is_some(), up);
                named(&up, &self.tr.ta("group-earlier", &[("cue", &name)]));
                if let Some(before) = before.filter(|_| up.clicked()) {
                    let other = group.cues.get(before).copied();
                    let row = other.filter(|other| is_seen(*other) && is_seen(*cue));
                    match row.and_then(|other| show.cue_row(other)) {
                        // Where it is seen, it moves there too.
                        Some(to) => edit = Some(Edit::MoveCue { cue: *cue, to }),
                        None => new.cues.swap(before, place),
                    }
                }
                let go_to = egui::Button::new(name).truncate().frame(false);
                if ui.add(go_to).clicked() {
                    self.bring(ui, Selected::Cue(*cue));
                }
            });
        }
        let label = widgets::field_label(ui, &self.tr.t("group-add"));
        let choice = ComboBox::from_id_salt("group").width(ui.available_width());
        let own = show.cue_row(id).is_some();
        let choice = choice.show_ui(ui, |ui| {
            for cue in show.all_cues() {
                let jumps = matches!(cue.kind, CueKind::GoTo(_));
                let nests = group.order.is_some() && show.order(cue.id).is_some();
                // Nor one that holds this one.
                let holds = show.with_blocks(&[cue.id]).contains(&id);
                let is_free = !jumps && !nests && !holds && !group.cues.contains(&cue.id);
                if is_free && ui.selectable_label(false, full_name(cue)).clicked() {
                    if own && show.cue_row(cue.id).is_some() {
                        let cues = vec![cue.id];
                        edit = Some(Edit::PutInto { group: id, cues });
                    } else {
                        new.cues.push(cue.id);
                    }
                }
            }
        });
        let _ = choice.response.labelled_by(label);
        if let Some(edit) = edit {
            self.edit(edit);
        } else if new != *group {
            self.change_cue(id, |cue| cue.kind = CueKind::Group(new));
        }
    }

    /// How a group fires its cues one after another (R97).
    fn order_editor(&self, ui: &mut Ui, order: &mut InOrder) {
        if let Some(ms) = seconds(ui, &self.tr.t("group-crossfade"), order.crossfade_ms) {
            order.crossfade_ms = ms;
        }
        let mut forever = order.times == 0;
        let says = self.tr.t("group-forever");
        if ui.checkbox(&mut forever, says).changed() {
            order.times = u32::from(!forever);
        }
        if order.times > 0 {
            let name = widgets::field_label(ui, &self.tr.t("group-times"));
            let times = DragValue::new(&mut order.times);
            widgets::number(ui, times.range(1..=9999).speed(0.05)).labelled_by(name);
        }
    }

    /// Chooses a cue that sounds, or all of them. Returns the new choice.
    fn target_choice(
        &self,
        ui: &mut Ui,
        label: &str,
        now: Option<CueId>,
        all: bool,
    ) -> Option<Option<CueId>> {
        // A stop also takes away what is only seen.
        self.choice_of(ui, label, &self.targets(all), now, all)
    }

    fn choice_of(
        &self,
        ui: &mut Ui,
        label: &str,
        cues: &[(CueId, String)],
        now: Option<CueId>,
        all: bool,
    ) -> Option<Option<CueId>> {
        let label = widgets::field_label(ui, label);
        let shown = match now {
            None => self.tr.t("target-all"),
            Some(id) => {
                let cue = cues.iter().find(|(cue, _)| *cue == id);
                cue.map_or_else(|| self.tr.t("target-missing"), |(_, name)| name.clone())
            }
        };
        let mut chosen = None;
        let choice = ComboBox::from_id_salt("target")
            .selected_text(shown)
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            if all
                && ui
                    .selectable_label(now.is_none(), self.tr.t("target-all"))
                    .clicked()
            {
                chosen = Some(None);
            }
            for (id, name) in cues {
                if ui.selectable_label(now == Some(*id), name).clicked() {
                    chosen = Some(Some(*id));
                }
            }
        });
        let _ = choice.response.labelled_by(label);
        chosen
    }

    fn scene_editor(&mut self, ui: &mut Ui, scene: &Scene) {
        let id = scene.id;
        let number = (Field::SceneNumber(id), &*scene.number);
        self.title_fields(ui, number, (Field::SceneName(id), &scene.name));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let mut depth = scene.depth;
            let out = egui::Button::new(self.tr.t("scene-out"));
            if ui.add_enabled(depth > 0, out).clicked() {
                depth -= 1;
            }
            let first = self.view.show.scenes.first().is_some_and(|s| s.id == id);
            let inside = egui::Button::new(self.tr.t("scene-in"));
            if ui.add_enabled(!first, inside).clicked() {
                depth = depth.saturating_add(1);
            }
            if depth != scene.depth {
                let mut scene = scene.clone();
                scene.depth = depth;
                self.edit(Edit::UpdateScene(scene));
            }
            self.move_buttons(ui, Selected::Scene(id));
        });
        ui.add_space(4.0);
        if ui.button(self.tr.t("scene-renumber")).clicked() {
            self.edit(Edit::Renumber(Some(id)));
        }
        let cues = self.cues_of_scene(id);
        if !cues.is_empty() {
            widgets::subheading(ui, &self.tr.t("scene-sound"));
            self.propose_buttons(ui, &cues);
        }
        let all = self.all_of_scene(id);
        self.settings_editor(ui, None, &all);
        ui.add_space(12.0);
        if ui.button(self.tr.t("scene-remove")).clicked() {
            self.remove_scene(id, false);
        }
        if ui.button(self.tr.t("scene-remove-all")).clicked() {
            self.remove_scene(id, true);
        }
    }
}

/// Returns the new time, in milliseconds, when it changes.
fn seconds(ui: &mut Ui, label: &str, ms: u32) -> Option<u32> {
    seconds_up_to(ui, label, ms, 3600.0, 2)
}

/// A moment of a file, or a stretch of it.
pub(super) fn time_field(ui: &mut Ui, label: &str, ms: u32) -> Option<u32> {
    seconds_up_to(ui, label, ms, 360_000.0, 3)
}

fn seconds_up_to(ui: &mut Ui, label: &str, ms: u32, most: f64, decimals: usize) -> Option<u32> {
    let label = widgets::field_label(ui, label);
    let mut secs = f64::from(ms) / 1000.0;
    let value = DragValue::new(&mut secs)
        .range(0.0..=most)
        .speed(0.05)
        .max_decimals(decimals)
        .suffix(" s")
        .update_while_editing(false);
    let response = widgets::number(ui, value).labelled_by(label);
    // It is in range, and has no fraction of a millisecond that matters.
    response.changed().then(|| (secs * 1000.0).round() as u32)
}
