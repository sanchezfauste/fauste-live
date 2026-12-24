//! Controlling another computer, and being controlled (R66 to R70).

use egui::{DragValue, RichText, Ui};
use egui_phosphor::regular as icon;
use fl_link::ToEngine;
use fl_link::remote::{Computer, RemoteError};

use super::screen::{Page, Request, Screen};
use super::settings::row;
use super::{theme, widgets};

/// What was typed to reach another computer.
#[derive(Default)]
pub(super) struct Other {
    address: String,
    code: String,
    /// It is being reached.
    waits: bool,
    /// Why it was not reached the last time.
    error: Option<RemoteError>,
}

impl Screen {
    /// The one that was controlled the last time.
    pub fn remember(&mut self, place: &Computer) {
        self.other.address.clone_from(&place.address);
        self.other.code = place.code.to_string();
    }

    /// The other computer was reached, or not and why.
    pub fn set_reached(&mut self, error: Option<RemoteError>) {
        self.other.waits = false;
        self.page = match error {
            Some(_) => Page::Remote,
            None => Page::List,
        };
        self.other.error = error;
    }

    /// Where the operator chooses the other computer.
    pub(super) fn remote_page(&mut self, ui: &mut Ui) {
        self.page_title(ui, &self.tr.t("remote-title"));
        widgets::note(ui, &self.tr.t("remote-how"));
        ui.add_space(8.0);
        for (key, is_code) in [("remote-address", false), ("remote-code", true)] {
            let label = ui.label(self.tr.t(key)).id;
            let text = match is_code {
                true => &mut self.other.code,
                false => &mut self.other.address,
            };
            let edit = egui::TextEdit::singleline(text)
                .id(egui::Id::unique(key))
                .desired_width(280.0);
            ui.add(edit).labelled_by(label);
        }
        ui.add_space(8.0);
        // The device plays one show or controls another one (R70).
        let sounds = !self.view.state.voices.is_empty() || !self.view.state.timers.is_empty();
        let typed = !self.other.address.trim().is_empty() && !self.other.code.trim().is_empty();
        let ready = typed && !sounds && !self.other.waits;
        let button = egui::Button::new(self.tr.t("remote-connect"));
        if ui.add_enabled(ready, button).clicked() {
            self.other.waits = true;
            self.other.error = None;
            let (address, code) = (self.other.address.clone(), self.other.code.clone());
            self.ask(Request::Control(address, code));
        }
        if sounds {
            widgets::note(ui, &self.tr.t("remote-sounds"));
        }
        if self.other.waits {
            widgets::note(ui, &self.tr.t("remote-waits"));
        }
        if let Some(error) = self.other.error.clone() {
            let text = match &error {
                RemoteError::Address => self.tr.t("remote-bad-address"),
                RemoteError::NoAnswer => self.tr.t("remote-no-answer"),
                RemoteError::Code => self.tr.t("remote-bad-code"),
                RemoteError::Full => self.tr.t("remote-full"),
                RemoteError::Version(version) => {
                    self.tr.ta("remote-version", &[("version", version)])
                }
            };
            self.warning(ui, &text);
        }
    }

    /// Lets other devices control this one.
    pub(super) fn remote_settings(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("settings-remote"));
        let mut remote = self.view.config.remote.clone();
        ui.checkbox(&mut remote.on, self.tr.t("remote-on"));
        if remote.on {
            let status = self.view.remote.clone();
            if let Some(code) = &status.code {
                widgets::note(ui, &self.tr.t("remote-on-more"));
                let mut addresses = status.addresses.iter();
                let first = addresses.next().cloned();
                let address = first.unwrap_or_else(|| self.tr.t("remote-no-network"));
                row(ui, &self.tr.t("remote-address"), |ui, _| {
                    ui.label(RichText::new(address).font(theme::semibold(16.0)));
                });
                let others: Vec<&str> = addresses.map(String::as_str).collect();
                if !others.is_empty() {
                    let others = others.join(", ");
                    let others = self.tr.ta("remote-others", &[("addresses", &others)]);
                    widgets::note(ui, &others);
                }
                row(ui, &self.tr.t("remote-code"), |ui, _| {
                    if ui.button(self.tr.t("remote-renew")).clicked() {
                        self.ask(Request::Engine(ToEngine::RenewCode));
                    }
                    let code = RichText::new(code.to_string()).font(theme::semibold(16.0));
                    ui.add(egui::Label::new(code).selectable(true));
                });
                let devices = match status.devices.is_empty() {
                    true => self.tr.t("remote-nobody"),
                    false => {
                        let names = status.devices.join(", ");
                        self.tr.ta("remote-devices", &[("names", &names)])
                    }
                };
                widgets::note(ui, &devices);
            }
            if let Some(error) = &status.error {
                self.warning(ui, &format!("{} {error}", self.tr.t("remote-refused")));
            }
            row(ui, &self.tr.t("remote-port"), |ui, label| {
                let port = DragValue::new(&mut remote.port)
                    .range(1024..=65_535)
                    .update_while_editing(false);
                ui.add(port).labelled_by(label);
            });
        }
        self.change_config(|config| config.remote = remote);
    }

    /// Whose show this is, in the bar.
    pub(super) fn controlled(&mut self, ui: &mut Ui, name: &str) {
        let text = self.tr.ta("remote-controls", &[("name", name)]);
        let text = format!("{} {text}", icon::DEVICE_MOBILE);
        ui.label(RichText::new(text).color(theme::ACCENT_300));
        self.play_here_button(ui);
    }

    pub(super) fn play_here_button(&mut self, ui: &mut Ui) {
        if ui.button(self.tr.t("remote-play-here")).clicked() {
            self.ask(Request::PlayHere);
        }
    }

    /// What there is to do with the show of another computer.
    pub(super) fn remote_menu(&mut self, ui: &mut Ui) {
        if let Some(name) = &self.view.controls {
            widgets::note(ui, &self.tr.ta("remote-controls", &[("name", name)]));
            ui.separator();
        }
        if ui.button(self.tr.t("menu-fold")).clicked() {
            self.folded = self.view.show.scenes.iter().map(|s| s.id).collect();
        }
        if ui.button(self.tr.t("menu-unfold")).clicked() {
            self.folded.clear();
        }
        ui.separator();
        self.play_here_button(ui);
        if ui.button(self.tr.t("menu-about")).clicked() {
            self.toggle(Page::About);
        }
        if ui.button(self.tr.t("menu-close")).clicked() {
            self.ask(Request::Close);
        }
    }
}
