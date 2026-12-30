//! What opens over the list: a window that is moved and resized, and that never
//! covers the controls, the notices or what sounds (U42, U48).

use egui::{RichText, Stroke, Ui, Vec2, vec2};
use egui_phosphor::regular as icon;

use super::controls::named;
use super::screen::{Page, Screen};
use super::theme;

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

    /// The window of what is open, if it is not the list.
    pub(super) fn page_window(&mut self, ctx: &egui::Context, free: egui::Rect) {
        let mut room = Room {
            free,
            size: USUAL,
            least: LEAST,
            is_centred: true,
        };
        let (name, title) = match self.page {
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
            Page::Check => ("check-window", self.tr.t("check-title")),
            Page::Portable => ("portable-window", self.tr.t("portable-title")),
            Page::Shows => ("shows-window", self.tr.t("shows-title")),
            Page::Remote => ("remote-window", self.tr.t("remote-title")),
            Page::About => ("about-window", "Fauste Live".to_owned()),
        };
        self.floating(ctx, name, &title, &room, Self::page);
    }
}
