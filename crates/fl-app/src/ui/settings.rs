//! The settings of this computer.

use egui::{ComboBox, DragValue, Ui};
use fl_model::Config;

use super::i18n::LOCALES;
use super::keys::Action;
use super::screen::{Capturing, Screen};
use super::widgets;

/// A number: its text, its place, its range and its unit. `Config::clamp`
/// has the last word on the range.
type Number = (
    &'static str,
    fn(&mut Config) -> &mut u32,
    std::ops::RangeInclusive<u32>,
    &'static str,
);

const SHOW: [Number; 3] = [
    (
        "set-go-interval",
        |c| &mut c.go.min_interval_ms,
        0..=2000,
        " ms",
    ),
    ("set-stop-fade", |c| &mut c.stop.fade_ms, 0..=60_000, " ms"),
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

impl Screen {
    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let title = self.tr.t("settings-title");
        ui.set_max_width(ui.available_width().min(560.0));
        self.page_title(ui, &title);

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

        widgets::subheading(ui, &self.tr.t("settings-keys"));
        widgets::note(ui, &self.tr.t("settings-keys-more"));
        for action in Action::ALL {
            self.key(ui, action);
        }
        widgets::subheading(ui, &self.tr.t("settings-show"));
        self.numbers(ui, &SHOW);
        widgets::subheading(ui, &self.tr.t("settings-files"));
        self.numbers(ui, &FILES);
        widgets::subheading(ui, &self.tr.t("settings-sound"));
        widgets::note(ui, &self.tr.t("settings-sound-more"));
        self.numbers(ui, &SOUND);
    }

    fn key(&mut self, ui: &mut Ui, action: Action) {
        let name = self.tr.t(match action {
            Action::Go => "key-go",
            Action::Stop => "key-stop",
            Action::Next => "key-next",
            Action::Previous => "key-previous",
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

    fn numbers(&mut self, ui: &mut Ui, numbers: &[Number]) {
        for (text, place, range, unit) in numbers {
            let mut config = self.view.config.clone();
            let value = place(&mut config);
            row(ui, &self.tr.t(text), |ui, label| {
                let number = DragValue::new(value)
                    .range(range.clone())
                    .suffix(*unit)
                    .update_while_editing(false);
                ui.add(number).labelled_by(label);
            });
            let value = *place(&mut config);
            self.change_config(|config| *place(config) = value);
        }
    }
}

/// A text, and its control at the right.
fn row(ui: &mut Ui, text: &str, control: impl FnOnce(&mut Ui, egui::Id)) {
    ui.horizontal(|ui| {
        let label = ui.label(text).id;
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        ui.with_layout(layout, |ui| control(ui, label));
    });
}
