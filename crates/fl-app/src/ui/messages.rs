//! Messages to other devices: their details, and where they go (U34, U35).

use egui::{ComboBox, DragValue, Ui};
use egui_phosphor::regular as icon;
use fl_link::ToEngine;
use fl_model::{
    Address, ControlConfig, Cue, CueId, CueKind, Destination, Edit, Fault, Message, MessageCue,
    MidiMessage,
};

use super::controls::named;
use super::screen::{Field, Place, Request, Screen};
use super::settings::Section;
use super::settings::row;
use super::widgets;

/// The kinds of message, each as it begins.
fn kinds() -> [(&'static str, Message); 6] {
    let channel = 0;
    let osc = Message::Osc {
        address: "/".into(),
        arguments: String::new(),
    };
    let midi = [
        (
            "message-note-on",
            MidiMessage::NoteOn {
                channel,
                note: 60,
                velocity: 127,
            },
        ),
        (
            "message-note-off",
            MidiMessage::NoteOff { channel, note: 60 },
        ),
        (
            "message-controller",
            MidiMessage::Controller {
                channel,
                controller: 0,
                value: 127,
            },
        ),
        (
            "message-program",
            MidiMessage::Program {
                channel,
                program: 0,
            },
        ),
        ("message-bytes", MidiMessage::Bytes(String::new())),
    ];
    let [a, b, c, d, e] = midi.map(|(key, message)| (key, Message::Midi(message)));
    [("message-osc", osc), a, b, c, d, e]
}

fn is_alike(a: &Message, b: &Message) -> bool {
    match (a, b) {
        (Message::Midi(a), Message::Midi(b)) => {
            std::mem::discriminant(a) == std::mem::discriminant(b)
        }
        (Message::Osc { .. }, Message::Osc { .. }) => true,
        _ => false,
    }
}

/// The first destination that takes it, or no name.
fn first_for(control: &ControlConfig, message: &Message) -> String {
    let mut all = control.destinations.iter();
    let first = all.find(|destination| destination.address.takes(message));
    first.map_or_else(String::new, |destination| destination.name.clone())
}

impl Screen {
    pub(super) fn add_message(&mut self, ui: &mut Ui, place: Place) {
        // A phone sends nothing.
        if self.touch || !ui.button(self.tr.t("add-message")).clicked() {
            return;
        }
        let control = &self.view.config.control;
        let first = control.destinations.first();
        let speaks = |message: &Message| first.is_none_or(|first| first.address.takes(message));
        let mut kinds = kinds().into_iter().map(|(_, message)| message);
        if let Some(message) = kinds.find(speaks) {
            let to = first_for(control, &message);
            let name = self.tr.t("message-named");
            self.add_cue(&name, CueKind::Message(MessageCue { to, message }), place);
        }
    }

    pub(super) fn fault_text(&self, fault: Fault) -> String {
        self.tr.t(crate::report::fault_key(fault))
    }

    pub(super) fn message_editor(&mut self, ui: &mut Ui, id: CueId, cue: &MessageCue) {
        let mut new = cue.clone();
        let label = widgets::field_label(ui, &self.tr.t("field-message"));
        let kinds = kinds();
        let now = kinds.iter().find(|(_, one)| is_alike(one, &cue.message));
        let choice = ComboBox::from_id_salt("message")
            .selected_text(now.map(|(key, _)| self.tr.t(key)).unwrap_or_default())
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for (key, one) in &kinds {
                let is_it = is_alike(one, &cue.message);
                if ui.selectable_label(is_it, self.tr.t(key)).clicked() && !is_it {
                    new.message = one.clone();
                }
            }
        });
        let _ = choice.response.labelled_by(label);
        let control = &self.view.config.control;
        let mut takers = control.destinations.iter();
        if new.message != cue.message
            && !takers.any(|d| d.name == new.to && d.address.takes(&new.message))
        {
            let first = first_for(control, &new.message);
            if !first.is_empty() {
                new.to = first;
            }
        }
        match &mut new.message {
            Message::Midi(message) => self.midi_fields(ui, id, message),
            Message::Osc { address, arguments } => {
                let label = self.tr.t("field-address");
                self.text_field(ui, Field::MessageAddress(id), &label, address, 1);
                let label = self.tr.t("field-arguments");
                self.text_field(ui, Field::MessageArguments(id), &label, arguments, 1);
                widgets::note(ui, &self.tr.t("field-arguments-more"));
            }
        }
        self.destination(ui, &mut new);
        if new != *cue {
            self.change_cue(id, |cue| cue.kind = CueKind::Message(new));
        }
        let control = &self.view.config.control;
        if let Err(fault) = cue.way(control, &self.view.midi_outputs) {
            self.warning(ui, &self.fault_text(fault));
        } else if !self.view.is_locked() {
            let now = ui.button(self.tr.t("message-now"));
            if now.on_hover_text(self.tr.t("message-now-more")).clicked() {
                self.send_now(id);
            }
        }
    }

    /// Without the list (U34).
    fn send_now(&mut self, cue: CueId) {
        // What is being typed is of it.
        self.finish_draft();
        let kind = self.view.show.cue(cue).map(|cue| cue.kind.clone());
        if let Some(CueKind::Message(message)) = kind {
            self.ask(Request::Engine(ToEngine::SendNow { cue, message }));
        }
    }

    fn midi_fields(&mut self, ui: &mut Ui, id: CueId, message: &mut MidiMessage) {
        let channel = match message {
            MidiMessage::Bytes(text) => {
                let label = self.tr.t("field-bytes");
                self.text_field(ui, Field::MessageBytes(id), &label, text, 1);
                return;
            }
            MidiMessage::NoteOn { channel, .. }
            | MidiMessage::NoteOff { channel, .. }
            | MidiMessage::Controller { channel, .. }
            | MidiMessage::Program { channel, .. } => channel,
        };
        // As devices write it: channels count from 1.
        let mut shown = channel.saturating_add(1);
        self.number(ui, "field-channel", &mut shown, 1..=16);
        *channel = shown.saturating_sub(1);
        match message {
            MidiMessage::NoteOn { note, velocity, .. } => {
                self.number(ui, "field-note", note, 0..=127);
                self.number(ui, "field-velocity", velocity, 0..=127);
            }
            MidiMessage::NoteOff { note, .. } => self.number(ui, "field-note", note, 0..=127),
            MidiMessage::Controller {
                controller, value, ..
            } => {
                self.number(ui, "field-controller", controller, 0..=127);
                self.number(ui, "field-value", value, 0..=127);
            }
            MidiMessage::Program { program, .. } => {
                self.number(ui, "field-program", program, 0..=127);
            }
            MidiMessage::Bytes(_) => {}
        }
    }

    fn number(&self, ui: &mut Ui, key: &str, value: &mut u8, range: std::ops::RangeInclusive<u8>) {
        row(ui, &self.tr.t(key), |ui, label| {
            let number = DragValue::new(value)
                .range(range)
                .update_while_editing(false);
            widgets::number(ui, number).labelled_by(label);
        });
    }

    fn destination(&mut self, ui: &mut Ui, cue: &mut MessageCue) {
        let label = widgets::field_label(ui, &self.tr.t("field-destination"));
        let shown = match cue.to.is_empty() {
            true => self.tr.t("destination-none"),
            false => cue.to.clone(),
        };
        let choice = ComboBox::from_id_salt("destination")
            .selected_text(shown)
            .width(ui.available_width())
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for destination in &self.view.config.control.destinations {
                if destination.address.takes(&cue.message) {
                    let name = destination.name.clone();
                    ui.selectable_value(&mut cue.to, name, &destination.name);
                }
            }
        });
        let _ = choice.response.labelled_by(label);
        // They are of the computer that sends.
        if !self.touch
            && self.view.controls.is_none()
            && ui.button(self.tr.t("destinations-open")).clicked()
        {
            self.open_section(Section::Control);
        }
    }

    /// Where the messages of the shows go in this computer (U35).
    pub(super) fn destinations(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("settings-destinations"));
        widgets::note(ui, &self.tr.t("settings-destinations-more"));
        let mut all = self.view.config.control.destinations.clone();
        let mut removed = None;
        for (index, destination) in all.iter_mut().enumerate() {
            ui.push_id(("destination", index), |ui| {
                ui.add_space(8.0);
                if self.one_destination(ui, index, destination) {
                    removed = Some(index);
                }
            });
        }
        if let Some(index) = removed {
            // Its place is of another one now.
            self.forget_draft();
            all.remove(index);
        }
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            let osc = Address::Osc {
                host: "127.0.0.1".to_owned(),
                port: 8000,
            };
            let outputs = &self.view.midi_outputs;
            let port = outputs.first().cloned().unwrap_or_default();
            let ways = [
                ("destination-add-osc", osc),
                ("destination-add-midi", Address::Midi { port }),
            ];
            for (key, address) in ways {
                if ui.button(self.tr.t(key)).clicked() {
                    let name = self.free_name(&all);
                    all.push(Destination { name, address });
                }
            }
        });
        self.change_config(|config| config.control.destinations = all);
    }

    /// Returns whether it is removed.
    fn one_destination(
        &mut self,
        ui: &mut Ui,
        index: usize,
        destination: &mut Destination,
    ) -> bool {
        let label = self.tr.t("destination-name");
        let name = destination.name.clone();
        self.text_field(ui, Field::DestinationName(index), &label, &name, 1);
        match &mut destination.address {
            Address::Osc { host, port } => {
                let label = self.tr.t("destination-host");
                self.text_field(ui, Field::DestinationHost(index), &label, host, 1);
                row(ui, &self.tr.t("control-port"), |ui, label| {
                    let port = DragValue::new(port)
                        .range(1..=65_535)
                        .update_while_editing(false);
                    widgets::number(ui, port).labelled_by(label);
                });
            }
            Address::Midi { port } => {
                let label = widgets::field_label(ui, &self.tr.t("destination-port"));
                let shown = match port.is_empty() {
                    true => self.tr.t("destination-none"),
                    false => port.clone(),
                };
                let choice = ComboBox::from_id_salt("port")
                    .selected_text(shown)
                    .width(ui.available_width())
                    .truncate();
                let choice = choice.show_ui(ui, |ui| {
                    for name in &self.view.midi_outputs {
                        ui.selectable_value(port, name.clone(), name);
                    }
                });
                let _ = choice.response.labelled_by(label);
            }
        }
        let fault = match &destination.address {
            Address::Osc { .. } if destination.address.socket().is_none() => {
                Some("destination-bad-host")
            }
            Address::Midi { port } if !self.view.midi_outputs.contains(port) => {
                Some("fault-unreachable")
            }
            _ => None,
        };
        if let Some(key) = fault {
            self.warning(ui, &self.tr.t(key));
        }
        let remove = ui.button(format!("{} {}", icon::X, self.tr.t("destination-remove")));
        let says = self.tr.ta("destination-remove-named", &[("name", &name)]);
        named(&remove, &says);
        remove.clicked()
    }

    fn free_name(&self, all: &[Destination]) -> String {
        let name = |n: usize| {
            self.tr
                .ta("destination-named", &[("n", n.to_string().as_str())])
        };
        let is_free = |name: &String| !all.iter().any(|one| one.name == *name);
        let mut names = (1..=all.len() + 1).map(name);
        names.find(is_free).unwrap_or_default()
    }

    /// The cues of the show that is open follow it, if it can be changed.
    pub(super) fn rename_destination(&mut self, index: usize, was: &str, name: &str) {
        let name = name.trim();
        let all = &self.view.config.control.destinations;
        let is_it = all.get(index).is_some_and(|one| one.name == was);
        if !is_it || name.is_empty() || all.iter().any(|one| one.name == name) {
            return;
        }
        self.change_config(|config| {
            if let Some(one) = config.control.destinations.get_mut(index) {
                one.name = name.to_owned();
            }
        });
        if self.view.is_locked() {
            return;
        }
        let renamed = self.view.show.all_cues().filter_map(|cue| {
            let mut cue = Cue::clone(cue);
            match &mut cue.kind {
                CueKind::Message(message) if message.to == was => {
                    name.clone_into(&mut message.to);
                    Some(cue)
                }
                _ => None,
            }
        });
        let renamed: Vec<_> = renamed.collect();
        if !renamed.is_empty() {
            self.edit(Edit::UpdateCues(renamed));
        }
    }

    pub(super) fn set_host(&mut self, index: usize, was: &str, text: &str) {
        self.change_config(|config| {
            let one = config.control.destinations.get_mut(index);
            if let Some(Address::Osc { host, .. }) = one.map(|one| &mut one.address)
                && host == was
            {
                text.trim().clone_into(host);
            }
        });
    }
}
