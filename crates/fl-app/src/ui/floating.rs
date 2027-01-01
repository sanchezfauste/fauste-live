//! What opens over the list: a window that is moved and resized, and that never
//! covers the controls, the notices or what sounds (U42, U48).

use egui::{RichText, Stroke, Ui, Vec2, vec2};
use egui_phosphor::regular as icon;

use super::controls::named;
use super::mixer::STRIP;
use super::screen::{DETAILS, Page, Screen, Selected};
use super::theme;
use super::view::full_name;

const USUAL: Vec2 = vec2(760.0, 560.0);
const SETTINGS: Vec2 = vec2(900.0, 640.0);
const LEAST: Vec2 = vec2(420.0, 200.0);

/// Where a window opens, and how large it is.
pub(super) struct Room {
    /// The place that the windows have. It has no controls of the show.
    pub free: egui::Rect,
    pub size: Vec2,
    pub least: Vec2,
    pub is_centred: bool,
}

impl Screen {
    /// It is not modal: GO, the stops and the keys go on.
    pub(super) fn floating(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        title: &str,
        room: &Room,
        content: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let free = room.free.shrink2(vec2(12.0, 10.0));
        let frame = egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::ACCENT_300))
            .inner_margin(14.0);
        let around = frame.total_margin().sum();
        let size = room.size.min(free.size());
        let place = match room.is_centred {
            true => egui::Rect::from_center_size(free.center(), size).min,
            false => free.min,
        };
        egui::Window::new(name)
            .title_bar(false)
            .collapsible(false)
            .frame(frame)
            .default_pos(place)
            .default_size(size - around)
            .min_size(room.least.min(free.size()) - around)
            .max_size(free.size() - around)
            .constrain_to(free)
            .show(ctx, |ui| {
                self.window_title(ui, title);
                content(self, ui);
            });
    }

    fn window_title(&mut self, ui: &mut Ui, title: &str) {
        ui.horizontal(|ui| {
            let right = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(right, |ui| {
                let close = ui.button(icon::X);
                named(&close, &self.tr.t("window-close"));
                if close.clicked() {
                    self.page = Page::List;
                    self.capturing = None;
                }
                let left = egui::Layout::left_to_right(egui::Align::Center);
                ui.with_layout(left, |ui| {
                    let title = RichText::new(title).font(theme::semibold(16.0));
                    ui.add(egui::Label::new(title).truncate());
                });
            });
        });
        ui.add_space(4.0);
    }

    /// The details of a cue where there is no room for them at the side
    /// (U55). They cover the panel if the cue is of the list, and the list if
    /// it is of the panel.
    pub(super) fn details_window(&mut self, ctx: &egui::Context, free: egui::Rect) {
        let free = free.shrink2(vec2(12.0, 10.0));
        let size = vec2(DETAILS, free.height());
        let in_panel = matches!(self.selected, Some(Selected::Cue(cue)) if self.view.show.button(cue).is_some());
        let left = if in_panel {
            free.left()
        } else {
            free.right() - size.x
        };
        let frame = egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::ACCENT_300))
            .inner_margin(14.0);
        let around = frame.total_margin().sum();
        let name = if in_panel {
            "details-of-button"
        } else {
            "details-of-cue"
        };
        egui::Window::new(name)
            .title_bar(false)
            .collapsible(false)
            .frame(frame)
            .default_pos(egui::pos2(left, free.top()))
            .default_size(size - around)
            .min_size(vec2(300.0, 200.0) - around)
            .max_size(free.size() - around)
            .constrain_to(free)
            .show(ctx, |ui| self.editor(ui));
    }

    /// What is open, in words.
    pub(super) fn open_name(&self) -> String {
        match self.page {
            Page::List | Page::Closing => String::new(),
            Page::Part(id) => {
                let name = self.view.show.cue(id).map(full_name).unwrap_or_default();
                self.tr.ta("part-title", &[("cue", &name)])
            }
            Page::Outputs => self.tr.t("outputs-title"),
            Page::Settings => self.tr.t("settings-title"),
            Page::Mixer => self.tr.t("bar-mixer"),
            Page::Check => self.tr.t("check-title"),
            Page::Portable => self.tr.t("portable-title"),
            Page::Shows => self.tr.t("shows-title"),
            Page::Remote => self.tr.t("remote-title"),
            Page::About => "Fauste Live".to_owned(),
        }
    }

    /// The window of what is open, if it is not the list.
    pub(super) fn page_window(&mut self, ctx: &egui::Context, free: egui::Rect) {
        let mut room = Room {
            free,
            size: USUAL,
            least: LEAST,
            is_centred: true,
        };
        let name = match self.page {
            Page::List | Page::Closing => return,
            Page::Part(_) => return self.part_window(ctx, free),
            // They are one window, with its sections at the left.
            Page::Outputs | Page::Settings => {
                room.size = SETTINGS;
                room.least.x = 560.0;
                let title = self.tr.t("settings-title");
                self.floating(ctx, "settings-window", &title, &room, Self::sections);
                return;
            }
            Page::Mixer => {
                let strips = self.view.show.outputs.len() as f32;
                room.size = vec2(strips * (STRIP + 8.0) + 40.0, 520.0).max(vec2(440.0, 0.0));
                room.least.y = 330.0;
                "mixer-window"
            }
            Page::Check => "check-window",
            Page::Portable => "portable-window",
            Page::Shows => "shows-window",
            Page::Remote => "remote-window",
            Page::About => "about-window",
        };
        let title = self.open_name();
        self.floating(ctx, name, &title, &room, Self::page);
    }
}
