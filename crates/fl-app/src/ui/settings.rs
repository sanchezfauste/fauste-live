//! The settings of this computer.

use egui::{ComboBox, DragValue, Ui};
use egui_phosphor::regular as icon;
use fl_model::{Config, ControlAction, ControlConfig, Place, ScreenRef, Trigger};

use super::compact::Size;
use super::i18n::LOCALES;
use super::keys::Action;
use super::screen::{Capturing, Page, Screen};
use super::view::name_of;
use super::{theme, widgets};

/// A number: its text, its place, its range and its unit. `Config::clamp`
/// has the last word on the range.
type Number = (
    &'static str,
    fn(&mut Config) -> &mut u32,
    std::ops::RangeInclusive<u32>,
    &'static str,
);

const SHOW: [Number; 7] = [
    (
        "set-go-interval",
        |c| &mut c.go.min_interval_ms,
        0..=2000,
        " ms",
    ),
    ("set-stop-fade", |c| &mut c.stop.fade_ms, 0..=60_000, " ms"),
    (
        "set-pause-fade",
        |c| &mut c.pause.fade_ms,
        0..=10_000,
        " ms",
    ),
    (
        "set-early-fade",
        |c| &mut c.go.early_fade_ms,
        0..=60_000,
        " ms",
    ),
    (
        "set-clock-guard",
        |c| &mut c.clock.guard_ms,
        0..=10_000,
        " ms",
    ),
    (
        "set-clock-late",
        |c| &mut c.clock.late_ms,
        500..=60_000,
        " ms",
    ),
    ("set-undo", |c| &mut c.edit.undo_levels, 1..=10_000, ""),
];
/// What is taken when a device is opened.
const SOUND: [Number; 2] = [
    (
        "set-rate",
        |c| &mut c.output.sample_rate,
        8000..=384_000,
        " Hz",
    ),
    ("set-buffer", |c| &mut c.output.buffer_frames, 16..=8192, ""),
];
/// What the screen shows, and the tone that tries an output.
const SCREEN: [Number; 4] = [
    (
        "set-end-warning",
        |c| &mut c.interface.end_warning_secs,
        0..=300,
        " s",
    ),
    (
        "set-peak-hold",
        |c| &mut c.interface.peak_hold_ms,
        0..=60_000,
        " ms",
    ),
    ("set-tone-level", |c| &mut c.output.tone_db, 0..=60, " dB"),
    (
        "set-tone-length",
        |c| &mut c.output.tone_ms,
        100..=10_000,
        " ms",
    ),
];
const FILES: [Number; 4] = [
    ("set-preload", |c| &mut c.preload.cues, 1..=100, ""),
    ("set-panel", |c| &mut c.panel.ready, 0..=1000, ""),
    (
        "set-memory",
        |c| &mut c.preload.memory_mb,
        64..=65_536,
        " MB",
    ),
    ("set-backups", |c| &mut c.store.backups, 0..=100, ""),
];

const SEEN: [Number; 1] = [(
    "set-seen-height",
    |c| &mut c.projection.max_height,
    240..=4320,
    "",
)];

const ANALYSIS: [Number; 4] = [
    (
        "set-loudness",
        |c| &mut c.analysis.loudness_db,
        6..=36,
        " dB",
    ),
    ("set-peak", |c| &mut c.analysis.peak_db, 0..=12, " dB"),
    (
        "set-silence",
        |c| &mut c.analysis.silence_db,
        20..=100,
        " dB",
    ),
    ("set-margin", |c| &mut c.analysis.margin_ms, 0..=1000, " ms"),
];

/// What the settings are about, as they are chosen at the left of their window.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    #[default]
    General,
    Show,
    Sound,
    Levels,
    Analysis,
    Projection,
    Keys,
    /// MIDI, OSC and where the messages go.
    Control,
    Remote,
    Files,
}

impl Section {
    const ALL: [(Self, &str, &str); 10] = [
        (Self::General, icon::GEAR_SIX, "settings-general"),
        (Self::Show, icon::PLAY, "settings-show"),
        (Self::Sound, icon::WAVEFORM, "settings-sound"),
        (Self::Levels, icon::GAUGE, "settings-meters"),
        (Self::Analysis, icon::SCISSORS, "settings-analysis"),
        (
            Self::Projection,
            icon::PROJECTOR_SCREEN,
            "settings-projection",
        ),
        (Self::Keys, icon::KEYBOARD, "settings-keys"),
        (Self::Control, icon::PIANO_KEYS, "settings-control"),
        (Self::Remote, icon::BROADCAST, "settings-remote"),
        (Self::Files, icon::FOLDER, "settings-files"),
    ];
}

const SECTIONS: f32 = 216.0;

impl Screen {
    pub(super) fn open_section(&mut self, section: Section) {
        self.section = section;
        self.open(Page::Settings);
        self.in_section = true;
    }

    fn has_section(&self, section: Section) -> bool {
        match section {
            // A phone is not controlled from outside.
            Section::Control => !self.touch,
            Section::Projection => !self.touch && self.view.controls.is_none(),
            _ => true,
        }
    }

    /// The window of the settings: its sections, and the one that is chosen.
    /// The outputs are the first of them.
    pub(super) fn sections(&mut self, ui: &mut Ui) {
        // There is nothing to go back from: both are seen.
        self.in_section = false;
        let line = egui::Stroke::new(1.0, theme::NEUTRAL_800);
        egui::Panel::left("sections")
            .exact_size(SECTIONS)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::new().inner_margin(egui::Margin {
                right: 12,
                ..egui::Margin::ZERO
            }))
            .show(ui, |ui| {
                ui.painter()
                    .vline(ui.max_rect().right() + 6.0, ui.max_rect().y_range(), line);
                egui::ScrollArea::vertical()
                    .id_salt("sections")
                    .auto_shrink(false)
                    .show(ui, |ui| self.section_list(ui, true));
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().inner_margin(egui::Margin {
                left: 6,
                ..egui::Margin::ZERO
            }))
            .show(ui, |ui| match self.page {
                Page::Outputs => self.page(ui),
                _ => {
                    // Each one is seen from its beginning.
                    egui::ScrollArea::vertical()
                        .id_salt(("section", self.section as u8))
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            ui.set_max_width(ui.available_width().min(560.0));
                            self.section(ui, self.section);
                        });
                }
            });
    }

    /// `marks`: the one that is seen beside them.
    fn section_list(&mut self, ui: &mut Ui, marks: bool) {
        let tall = match self.size {
            Size::Wide if self.touch => 40.0,
            Size::Wide => 27.0,
            _ => 48.0,
        };
        let one = |ui: &mut Ui, is_seen: bool, sign: &str, text: &str| {
            let button = egui::Button::selectable(is_seen, format!("{sign}  {text}"))
                .truncate()
                .min_size(egui::vec2(ui.available_width(), tall));
            let button = ui.add(button);
            super::controls::named(&button, text);
            button.clicked()
        };
        ui.spacing_mut().item_spacing.y = 2.0;
        let is_outputs = self.page == Page::Outputs;
        let outputs = self.tr.t("outputs-title");
        if one(ui, is_outputs, icon::SPEAKER_HIGH, &outputs) {
            self.open(Page::Outputs);
        }
        for (section, sign, text) in Section::ALL {
            let is_seen = marks && !is_outputs && self.section == section;
            if self.has_section(section) && one(ui, is_seen, sign, &self.tr.t(text)) {
                self.open_section(section);
            }
        }
    }

    /// On a phone: the list of them, and then the one that is chosen (U58).
    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let id = match self.in_section {
            true => ("section", self.section as u8),
            false => ("sections", 0),
        };
        egui::ScrollArea::vertical()
            .id_salt(id)
            .auto_shrink(false)
            .show(ui, |ui| {
                self.leave_bar(ui);
                match self.in_section {
                    true => self.section(ui, self.section),
                    false => self.section_list(ui, false),
                }
            });
    }

    /// Its name, if one is open on a phone.
    pub(super) fn open_section_name(&self) -> Option<String> {
        let mut all = Section::ALL.iter();
        let (_, _, name) = all.find(|(section, _, _)| *section == self.section)?;
        (self.page == Page::Settings && self.in_section).then(|| self.tr.t(name))
    }

    fn section(&mut self, ui: &mut Ui, section: Section) {
        match section {
            Section::General => self.general(ui),
            Section::Show => {
                widgets::subheading(ui, &self.tr.t("settings-show"));
                self.numbers(ui, &SHOW);
            }
            Section::Sound => {
                widgets::subheading(ui, &self.tr.t("settings-sound"));
                widgets::note(ui, &self.tr.t("settings-sound-more"));
                self.numbers(ui, &SOUND);
            }
            Section::Levels => {
                widgets::subheading(ui, &self.tr.t("settings-meters"));
                self.numbers(ui, &SCREEN);
            }
            Section::Analysis => {
                widgets::subheading(ui, &self.tr.t("settings-analysis"));
                let mut match_new = self.view.config.analysis.match_new;
                let says = self.tr.t("set-match-new");
                if ui.checkbox(&mut match_new, says).changed() {
                    self.change_config(|config| config.analysis.match_new = match_new);
                }
                self.numbers(ui, &ANALYSIS);
            }
            Section::Projection => self.projection(ui),
            Section::Keys => {
                widgets::subheading(ui, &self.tr.t("settings-keys"));
                widgets::note(ui, &self.tr.t("settings-keys-more"));
                for action in Action::ALL {
                    self.key(ui, action);
                }
            }
            Section::Control => {
                self.control(ui);
                self.destinations(ui);
            }
            Section::Remote => self.remote_settings(ui),
            Section::Files => {
                widgets::subheading(ui, &self.tr.t("settings-files"));
                self.numbers(ui, &FILES);
            }
        }
    }

    fn general(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("settings-general"));
        let label = widgets::field_label(ui, &self.tr.t("set-language"));
        let mut language = self.view.config.interface.language.clone();
        let system = self.tr.t("language-system");
        let chosen = LOCALES.iter().find(|locale| locale.tag == language);
        let shown = chosen.map_or(system.as_str(), |locale| locale.name);
        let choice = ComboBox::from_id_salt("language").selected_text(shown);
        let choice = choice.show_ui(ui, |ui| {
            ui.selectable_value(&mut language, String::new(), &system);
            for locale in LOCALES {
                ui.selectable_value(&mut language, locale.tag.to_owned(), locale.name);
            }
        });
        let _ = choice.response.labelled_by(label);
        self.change_config(|config| config.interface.language = language);
    }

    fn key(&mut self, ui: &mut Ui, action: Action) {
        let name = self.tr.t(match action {
            Action::Go => "key-go",
            Action::Stop => "key-stop",
            Action::Next => "key-next",
            Action::Previous => "key-previous",
            Action::Pause => "key-pause",
            Action::PageNext => "key-page-next",
            Action::PagePrevious => "key-page-previous",
        });
        let now = self.key_name(action.name(&self.view.config.interface.keys));
        let waiting = self.capturing == Some(Capturing::Show(action));
        let text = if waiting {
            self.tr.t("key-press")
        } else {
            now.clone()
        };
        row(ui, &name, |ui, _| {
            let button = ui.button(&text);
            super::controls::named(&button, &format!("{name}: {now}"));
            if button.clicked() {
                self.capturing = (!waiting).then_some(Capturing::Show(action));
            }
        });
    }

    /// Where the pictures are seen (R122).
    fn projection(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("settings-projection"));
        let old = self.view.config.projection.place.clone();
        let mut places = vec![
            (Place::None, self.tr.t("place-none")),
            (Place::Window, self.tr.t("place-window")),
        ];
        let mut is_there = !matches!(old, Place::Screen(_));
        for (monitor, at) in self.monitors.iter().zip(1..) {
            let screen = &monitor.screen;
            let name = match screen.name.is_empty() {
                true => at.to_string(),
                false => screen.name.clone(),
            };
            let mut text = format!("{name} ({}×{})", screen.width, screen.height);
            if monitor.is_own {
                text = format!("{text} · {}", self.tr.t("place-this"));
            }
            let same =
                |old: &ScreenRef| old.name == screen.name && (old.x, old.y) == (screen.x, screen.y);
            // It is the same one with another size, too.
            let is_it = matches!(&old, Place::Screen(old) if same(old));
            is_there |= is_it;
            let place = if is_it {
                old.clone()
            } else {
                Place::Screen(screen.clone())
            };
            places.push((place, text));
        }
        if let (Place::Screen(screen), false) = (&old, is_there) {
            let text = format!("{} · {}", screen.name, self.tr.t("place-gone"));
            places.push((old.clone(), text));
        }
        let label = widgets::field_label(ui, &self.tr.t("set-projection"));
        let now = places.iter().find(|(place, _)| *place == old);
        let mut new = old.clone();
        let choice = ComboBox::from_id_salt("projection")
            .selected_text(now.map(|(_, text)| text.clone()).unwrap_or_default())
            .width(ui.available_width().min(360.0))
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            for (place, text) in places {
                ui.selectable_value(&mut new, place, text);
            }
        });
        let _ = choice.response.labelled_by(label);
        if new != old {
            self.change_config(|config| config.projection.place = new);
        }
        self.numbers(ui, &SEEN);
        if !self.view.projection.video {
            widgets::note(ui, &self.tr.t("projection-no-video"));
        }
    }

    /// MIDI and OSC (R61 to R63).
    fn control(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("settings-control"));
        let mut control = self.view.config.control.clone();
        ui.checkbox(&mut control.midi, self.tr.t("control-midi"));
        if control.midi {
            let inputs = &self.view.control.inputs;
            let text = match inputs.is_empty() {
                true => self.tr.t("control-no-input"),
                false => self
                    .tr
                    .ta("control-inputs", &[("names", &inputs.join(", "))]),
            };
            widgets::note(ui, &text);
            for (action, name) in self.control_actions() {
                self.binding(ui, &mut control, action, &name);
            }
        }
        ui.checkbox(&mut control.osc, self.tr.t("control-osc"));
        if control.osc {
            widgets::note(ui, &self.tr.t("control-osc-more"));
            row(ui, &self.tr.t("control-port"), |ui, label| {
                let port = DragValue::new(&mut control.osc_port)
                    .range(1024..=65_535)
                    .update_while_editing(false);
                widgets::number(ui, port).labelled_by(label);
            });
            ui.checkbox(&mut control.osc_network, self.tr.t("control-network"));
            if control.osc_network {
                self.warning(ui, &self.tr.t("control-network-more"));
            }
            if let Some(error) = self.view.control.osc_error.clone() {
                self.warning(ui, &format!("{} {error}", self.tr.t("osc-refused")));
            }
        }
        self.change_config(|config| config.control = control);
    }

    pub(super) fn warning(&self, ui: &mut Ui, text: &str) {
        let text = format!("{} {text}", icon::WARNING);
        let text = egui::RichText::new(text).color(theme::AMBER_TEXT);
        ui.add(egui::Label::new(text).wrap());
    }

    /// Those of the show, those of each output, and one for each button of the
    /// panel.
    fn control_actions(&self) -> Vec<(ControlAction, String)> {
        let mut actions = vec![
            (ControlAction::Go, self.tr.t("key-go")),
            (ControlAction::FadeStopAll, self.tr.t("fade-stop")),
            (ControlAction::Panic, self.tr.t("panic")),
            (ControlAction::Pause, self.tr.t("pause-all")),
            (ControlAction::Resume, self.tr.t("resume-all")),
            (ControlAction::Black, self.tr.t("screen-black")),
            (ControlAction::Next, self.tr.t("key-next")),
            (ControlAction::Previous, self.tr.t("key-previous")),
        ];
        let bound: Vec<_> = self.view.config.control.bindings.iter().collect();
        // One that was taught for a longer list can still be removed.
        let places = |count: usize, of: fn(ControlAction) -> Option<u32>| {
            let bound = bound.iter().filter_map(|binding| of(binding.action));
            let mut places: Vec<u32> = (1..).take(count).chain(bound).collect();
            places.sort_unstable();
            places.dedup();
            places
        };
        let index = |place: u32| usize::try_from(place).unwrap_or(usize::MAX).wrapping_sub(1);
        let mut add = |key: &str, place: u32, name: String, action| {
            let place = place.to_string();
            let texts = [("place", place.as_str()), ("name", name.as_str())];
            let text = self.tr.ta(key, &texts);
            actions.push((action, text.trim_end().to_owned()));
        };
        let outputs = &self.view.show.outputs;
        for place in places(outputs.len(), |action| match action {
            ControlAction::Level(place) | ControlAction::Mute(place) => Some(place),
            _ => None,
        }) {
            let name = outputs.get(index(place)).map(|output| output.name.clone());
            let name = name.unwrap_or_default();
            let action = ControlAction::Level(place);
            add("control-level", place, name.clone(), action);
            add("control-mute", place, name, ControlAction::Mute(place));
        }
        let panel = &self.view.show.panel;
        for place in places(panel.len(), |action| match action {
            ControlAction::Panel(place) => Some(place),
            _ => None,
        }) {
            let name = panel.get(index(place)).map(|button| name_of(&button.cue));
            let name = name.unwrap_or_default();
            add("control-panel", place, name, ControlAction::Panel(place));
        }
        actions
    }

    fn binding(
        &mut self,
        ui: &mut Ui,
        control: &mut ControlConfig,
        action: ControlAction,
        name: &str,
    ) {
        let trigger = control.trigger_of(action);
        let waiting = self.capturing == Some(Capturing::Control(action));
        let now = trigger.map_or_else(|| self.tr.t("control-nothing"), |t| self.trigger(t));
        let text = match waiting {
            true if matches!(action, ControlAction::Level(_)) => self.tr.t("control-move"),
            true => self.tr.t("control-press"),
            false => now,
        };
        row(ui, name, |ui, _| {
            if trigger.is_some() {
                let forget = ui.button(icon::X);
                let says = self.tr.ta("control-forget", &[("name", name)]);
                super::controls::named(&forget, &says);
                if forget.clicked() {
                    control.bind(action, None);
                }
            }
            let learn = ui.button(&text);
            super::controls::named(&learn, &format!("{name}: {text}"));
            if learn.clicked() {
                self.capturing = (!waiting).then_some(Capturing::Control(action));
            }
        });
    }

    /// As controllers write it: channels count from 1.
    fn trigger(&self, trigger: Trigger) -> String {
        let (key, channel, number) = match trigger {
            Trigger::Note { channel, note } => ("trigger-note", channel, note),
            Trigger::Controller {
                channel,
                controller,
            } => ("trigger-controller", channel, controller),
            Trigger::Program { channel, program } => ("trigger-program", channel, program),
        };
        let (number, channel) = (number.to_string(), (u32::from(channel) + 1).to_string());
        self.tr
            .ta(key, &[("number", &number), ("channel", &channel)])
    }

    fn numbers(&mut self, ui: &mut Ui, numbers: &[Number]) {
        for (text, place, range, unit) in numbers {
            let mut config = self.view.config.clone();
            let value = place(&mut config);
            row_with(ui, &self.tr.t(text), 120.0, |ui, label| {
                let number = DragValue::new(value)
                    .range(range.clone())
                    .suffix(*unit)
                    .update_while_editing(false);
                widgets::number(ui, number).labelled_by(label);
            });
            let value = *place(&mut config);
            self.change_config(|config| *place(config) = value);
        }
    }
}

/// A text, and its control at the right.
pub(super) fn row(ui: &mut Ui, text: &str, control: impl FnOnce(&mut Ui, egui::Id)) {
    let room = ui.available_width() * 0.45;
    row_with(ui, text, room, control);
}

/// `room`: what the control keeps for itself. A longer text takes more lines.
fn row_with(ui: &mut Ui, text: &str, room: f32, control: impl FnOnce(&mut Ui, egui::Id)) {
    ui.horizontal(|ui| {
        let wide = (ui.available_width() - room).max(0.0);
        let label = ui.scope(|ui| {
            ui.set_max_width(wide);
            ui.add(egui::Label::new(text).wrap()).id
        });
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, |ui| control(ui, label.inner));
    });
}
