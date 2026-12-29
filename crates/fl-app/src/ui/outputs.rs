//! The outputs of the show, and where each one leaves on this computer.

use std::collections::HashSet;

use egui::{ComboBox, RichText, Ui};
use egui_phosphor::regular as icon;
use fl_link::ToEngine;
use fl_model::{DeviceRef, Edit, Layout, Output, Route};

use super::editor::level_slider;
use super::screen::{Field, Request, Screen};
use super::{theme, widgets};

impl Screen {
    pub(super) fn outputs(&mut self, ui: &mut Ui) {
        let title = self.tr.t("outputs-title");
        ui.set_max_width(ui.available_width().min(760.0));
        self.page_title(ui, &title);
        let (label, name) = (self.tr.t("field-show-name"), self.view.show.name.clone());
        self.text_field(ui, Field::ShowName, &label, &name, 1);
        let place = match &self.view.path {
            Some(path) => path.display().to_string(),
            None => self.tr.t("show-no-place"),
        };
        widgets::note(ui, &place);
        ui.add_space(10.0);
        widgets::note(ui, &self.tr.t("outputs-text"));

        let show = self.view.show.clone();
        for output in &show.outputs {
            ui.add_space(8.0);
            ui.separator();
            ui.push_id(output.id, |ui| {
                self.output(ui, output, show.outputs.len() > 1);
            });
        }
        ui.add_space(12.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let open = !self.view.is_locked();
            let add = egui::Button::new(self.tr.t("output-add"));
            if ui.add_enabled(open, add).clicked() {
                let n = (show.outputs.len() + 1).to_string();
                let name = self.tr.ta("output-named", &[("n", &n)]);
                let layout = Layout::Stereo;
                self.edit(Edit::AddOutput { name, layout });
            }
            if ui.button(self.tr.t("devices-refresh")).clicked() {
                self.ask(Request::Engine(ToEngine::Devices));
            }
        });
        let used = show.outputs.iter();
        let used: HashSet<&DeviceRef> = used
            .filter_map(|output| self.view.patch.route(output.id))
            .map(|route| &route.device)
            .collect();
        if used.len() > 1 {
            ui.add_space(8.0);
            let text = format!("{} {}", icon::WARNING, self.tr.t("devices-drift"));
            ui.add(egui::Label::new(RichText::new(text).color(theme::AMBER_TEXT)).wrap());
        }
        ui.add_space(12.0);
        ui.separator();
        ui.push_id("headphones", |ui| self.choose_headphones(ui));
    }

    fn output(&mut self, ui: &mut Ui, output: &Output, removable: bool) {
        let label = self.tr.t("field-output-name");
        let open = !self.view.is_locked();
        ui.add_enabled_ui(open, |ui| {
            self.text_field(ui, Field::OutputName(output.id), &label, &output.name, 1);
        });
        let route = self.view.patch.route(output.id).cloned();
        ui.horizontal_wrapped(|ui| {
            let mut layout = output.layout;
            let name = |layout| match layout {
                Layout::Mono => self.tr.t("layout-mono"),
                Layout::Stereo => self.tr.t("layout-stereo"),
            };
            ui.add_enabled_ui(open, |ui| {
                let choice = ComboBox::from_id_salt("layout")
                    .selected_text(name(layout))
                    .show_ui(ui, |ui| {
                        for each in [Layout::Stereo, Layout::Mono] {
                            ui.selectable_value(&mut layout, each, name(each));
                        }
                    });
                combo_name(&choice.response, &self.tr.t("field-layout"), &name(layout));
            });
            if layout != output.layout {
                self.edit(Edit::UpdateOutput(Output {
                    layout,
                    ..output.clone()
                }));
                // As many channels as it has now.
                if let Some(mut route) = route.clone() {
                    let first = route.channels.first().copied().unwrap_or(0);
                    let count = layout.matrix().len();
                    route.channels = (first..).take(count).collect();
                    self.change_patch(|patch| patch.set(output.id, Some(route)));
                }
            }
            let unassigned = self.tr.t("device-default");
            let count = output.layout.matrix().len();
            if let Some(new) = self.device_choice(ui, &unassigned, count, route.as_ref()) {
                self.change_patch(|patch| patch.set(output.id, new));
            }
            if let Some(route) = &route
                && let Some(new) = self.channels(ui, output.layout, route)
            {
                self.change_patch(|patch| patch.set(output.id, Some(new)));
            }
            let remove = egui::Button::new(self.tr.t("output-remove"));
            if ui.add_enabled(removable && open, remove).clicked() {
                self.edit(Edit::RemoveOutput(output.id));
            }
        });
        // Also in Show: a room with an audience asks for it (R76).
        let label = self.tr.t("output-level");
        if let Some(level) = level_slider(ui, &label, self.view.patch.level(output.id)) {
            self.change_patch(|patch| patch.set_level(output.id, level));
        }
        let mut states = self.view.state.outputs.iter();
        let Some(state) = states.find(|state| state.output == output.id).cloned() else {
            return;
        };
        let sounds = self.view.state.tone == Some(output.id);
        let (key, says) = match sounds {
            true => ("tone-stop", "tone-stop-output"),
            false => ("tone-try", "tone-try-output"),
        };
        let says = self.tr.ta(says, &[("output", &output.name)]);
        let button = egui::Button::new(self.tr.t(key));
        let button = ui.add_enabled(open && !state.lost, button);
        super::controls::named(&button, &says);
        let button = button.on_hover_text(self.tr.t("tone-more"));
        if button.clicked() {
            let tone = (!sounds).then_some(output.id);
            self.ask(Request::Engine(ToEngine::Tone(tone)));
        }
        let warning = |ui: &mut Ui, text: &str| {
            let text = format!("{} {text}", icon::WARNING);
            ui.add(egui::Label::new(RichText::new(text).color(theme::AMBER_TEXT)).wrap());
        };
        if state.lost {
            warning(ui, &self.tr.t("output-lost"));
        } else if let Some(ms) = state.delay_ms {
            let limit = self.view.config.output.warn_delay_ms;
            let text = self.tr.ta("output-delay", &[("ms", &ms.to_string())]);
            if limit > 0 && ms > limit {
                warning(ui, &format!("{text}. {}", self.tr.t("output-delay-much")));
            } else {
                widgets::note(ui, &text);
            }
        }
    }

    /// The headphones of the operator, which are of the computer (R59).
    fn choose_headphones(&mut self, ui: &mut Ui) {
        widgets::subheading(ui, &self.tr.t("listen-title"));
        widgets::note(ui, &self.tr.t("listen-text"));
        let route = self.view.config.listen.route.clone();
        ui.horizontal_wrapped(|ui| {
            let none = self.tr.t("listen-no-device");
            if let Some(new) = self.device_choice(ui, &none, 2, route.as_ref()) {
                self.change_config(|config| config.listen.route = new);
            }
            if let Some(route) = &route
                && let Some(new) = self.channels(ui, Layout::Stereo, route)
            {
                self.change_config(|config| config.listen.route = Some(new));
            }
        });
    }

    /// Returns the new route when it changes, with `count` channels. `None`
    /// in it: not assigned (R19).
    fn device_choice(
        &self,
        ui: &mut Ui,
        unassigned: &str,
        count: usize,
        route: Option<&Route>,
    ) -> Option<Option<Route>> {
        let now = route.map(|route| &route.device);
        let shown = now.map_or_else(|| unassigned.to_owned(), |d| self.device_name(d, ""));
        let mut chosen = None;
        let choice = ComboBox::from_id_salt("device")
            .selected_text(&shown)
            .width(280.0)
            .truncate();
        let choice = choice.show_ui(ui, |ui| {
            if ui.selectable_label(now.is_none(), unassigned).clicked() {
                chosen = Some(None);
            }
            for device in &self.view.devices {
                let text = match &device.detail {
                    Some(detail) => format!("{} ({detail})", self.listed_name(device)),
                    None => self.listed_name(device),
                };
                if ui
                    .selectable_label(now == Some(&device.device), text)
                    .clicked()
                {
                    let last = device.channels.saturating_sub(1);
                    let channels = (0..).take(count);
                    chosen = Some(Some(Route {
                        device: device.device.clone(),
                        channels: channels.map(|channel: u16| channel.min(last)).collect(),
                    }));
                }
            }
        });
        combo_name(&choice.response, &self.tr.t("field-device"), &shown);
        chosen
    }

    /// The channel of the device for each one of the output, counted from 1.
    fn channels(&self, ui: &mut Ui, layout: Layout, route: &Route) -> Option<Route> {
        let mut chosen = None;
        let devices = self.view.devices.iter();
        let device = devices.clone().find(|device| device.device == route.device);
        let used = route.channels.iter().max().map_or(0, |last| last + 1);
        let count = device.map_or(used, |device| device.channels.max(used));
        for (side, now) in route.channels.iter().enumerate() {
            let label = match (layout, side) {
                (Layout::Mono, _) => self.tr.t("channel"),
                (Layout::Stereo, 0) => self.tr.t("channel-left"),
                (Layout::Stereo, _) => self.tr.t("channel-right"),
            };
            ui.label(&label);
            let mut channel = *now;
            let shown = (now + 1).to_string();
            let choice = ComboBox::from_id_salt(("channel", side))
                .selected_text(&shown)
                .width(52.0)
                .show_ui(ui, |ui| {
                    for each in 0..count {
                        ui.selectable_value(&mut channel, each, (each + 1).to_string());
                    }
                });
            combo_name(&choice.response, &label, &shown);
            if channel != *now {
                let mut route = route.clone();
                if let Some(place) = route.channels.get_mut(side) {
                    *place = channel;
                }
                chosen = Some(route);
            }
        }
        chosen
    }
}

fn combo_name(response: &egui::Response, name: &str, value: &str) {
    let text = format!("{name}: {value}");
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &text));
}
