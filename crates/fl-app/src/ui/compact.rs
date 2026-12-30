//! The screen of a phone: the same parts, with GO and the stops under the
//! thumb and one thing at a time in the middle (U17 to U19).

use egui::{Align, Layout, Margin, Panel, Popup, Rect, Response, RichText, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_model::{Command, Mode};

use super::controls::named;
use super::screen::{Page, Screen, Selected, plain};
use super::view::full_name;
use super::{theme, widgets};

/// The least size of the screen of a computer.
const WIDE: f32 = 900.0;
const TALL: f32 = 560.0;

const GAP: f32 = 8.0;
const BAR: f32 = 48.0;
/// The width of **Pause all**.
const PAUSE: f32 = 48.0;
const STANDBY: f32 = 78.0;
const NOTICES: f32 = 52.0;

/// How the parts are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Size {
    Wide,
    /// A phone, or a narrow tablet.
    Upright,
    Sideways,
}

impl Size {
    pub fn of(size: egui::Vec2) -> Self {
        if size.x >= WIDE && size.y >= TALL {
            Self::Wide
        } else if size.y >= size.x {
            Self::Upright
        } else {
            Self::Sideways
        }
    }
}

impl Screen {
    /// GO and the stops are always in the same place (U3).
    pub(super) fn compact(&mut self, ui: &mut Ui) {
        let screen = ui.max_rect();
        let bar = theme::SURFACE;
        Panel::top("bar")
            .exact_size(BAR)
            .frame(plain(6, 0).fill(bar))
            .show(ui, |ui| self.compact_bar(ui));
        let sounding = if screen.height() < 700.0 { 84.0 } else { 122.0 };
        let sounding = |s: &mut Self, ui: &mut Ui| {
            Panel::bottom("sounding")
                .exact_size(sounding)
                .show_separator_line(false)
                .frame(plain(8, 4))
                .show(ui, |ui| s.sounding(ui));
        };
        if self.size == Size::Upright {
            Panel::top("standby")
                .exact_size(STANDBY)
                .show_separator_line(false)
                .frame(plain(10, 4))
                .show(ui, |ui| self.standby_card(ui, ui.max_rect()));
            Panel::top("notices")
                .exact_size(NOTICES)
                .show_separator_line(false)
                .frame(plain(8, 0))
                .show(ui, |ui| self.notices(ui));
            let go = (screen.height() * 0.17).clamp(122.0, 150.0);
            Panel::bottom("controls")
                .exact_size(go)
                .show_separator_line(false)
                .frame(plain(8, 8))
                .show(ui, |ui| self.compact_controls(ui));
            sounding(self, ui);
        } else {
            let width = (screen.width() * 0.42).clamp(260.0, 420.0);
            Panel::left("controls")
                .exact_size(width)
                .resizable(false)
                .show_separator_line(false)
                .frame(plain(8, 6))
                .show(ui, |ui| {
                    let all = ui.max_rect();
                    let standby = all.with_max_y(all.top() + STANDBY);
                    let notices = Rect::from_min_size(
                        standby.left_bottom() + vec2(0.0, 4.0),
                        vec2(all.width(), NOTICES),
                    );
                    self.standby_card(ui, standby);
                    let place = egui::UiBuilder::new().max_rect(notices);
                    ui.scope_builder(place, |ui| self.notices(ui));
                    let rest = all.with_min_y(notices.bottom() + GAP);
                    let place = egui::UiBuilder::new().max_rect(rest);
                    ui.scope_builder(place, |ui| self.compact_controls(ui));
                });
            sounding(self, ui);
        }
        self.selected_bar(ui);
        let frame = egui::Frame::new().fill(theme::PANEL).outer_margin(Margin {
            left: 8,
            right: 8,
            top: 6,
            bottom: 0,
        });
        egui::CentralPanel::default()
            .frame(match self.page {
                Page::List if !self.details => frame,
                _ => frame.inner_margin(10),
            })
            .show(ui, |ui| match self.page {
                Page::List if self.details && self.selected.is_some() => self.editor(ui),
                Page::List if self.panel == Some(true) => {
                    self.find_bar(ui);
                    self.panel(ui);
                }
                _ => self.in_middle(ui),
            });
    }

    /// GO takes the most; the stops are one over the other.
    fn compact_controls(&mut self, ui: &mut Ui) {
        let all = ui.max_rect();
        let stops = (all.width() * 0.36).min(260.0);
        let pause = all.with_max_x(all.right() - stops - GAP);
        let pause = pause.with_min_x(pause.right() - PAUSE);
        let go = all.with_max_x(pause.left() - GAP);
        let right = all.with_min_x(all.right() - stops);
        let half = (right.height() - GAP) / 2.0;
        let stop = right.with_max_y(right.top() + half);
        let panic = right.with_min_y(right.bottom() - half);
        self.show_controls(ui, go, [pause, stop, panic]);
    }

    fn compact_bar(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let menu = ui.button(icon::LIST);
            named(&menu, &self.tr.t("bar-menu"));
            self.compact_menu(ui, &menu, Self::whole_menu);
            let own = self.view.controls.is_none();
            if own {
                let add = ui.button(icon::PLUS);
                named(&add, &self.tr.t("bar-add"));
                self.compact_menu(ui, &add, |s, ui| s.when_open(ui, Self::add_menu));
            }
            let panel = ui.button(icon::SQUARES_FOUR);
            named(&panel, &self.tr.t("panel-toggle"));
            if panel.clicked() {
                let seen = self.page == Page::List && self.panel == Some(true) && !self.details;
                self.panel = Some(!seen);
                self.details = false;
                self.page = Page::List;
                self.capturing = None;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                if own {
                    self.modes(ui);
                } else {
                    self.play_here_button(ui);
                }
                ui.add_space(6.0);
                let name = match self.view.show.name.as_str() {
                    "" => self.tr.t("show-unnamed"),
                    name => name.to_owned(),
                };
                let name = RichText::new(name).font(theme::semibold(15.0));
                let left = Layout::left_to_right(Align::Center);
                ui.with_layout(left, |ui| ui.add(egui::Label::new(name).truncate()));
            });
        });
    }

    /// A menu of the bar, over the middle, where it covers no control.
    fn compact_menu(
        &mut self,
        ui: &Ui,
        button: &Response,
        content: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let screen = ui.ctx().content_rect();
        let (left, bottom) = match self.size {
            Size::Sideways => (self.middle_seen.left(), screen.bottom()),
            _ => (screen.left(), self.middle_seen.bottom()),
        };
        let top = ui.max_rect().bottom() + 2.0;
        Popup::menu(button).at_position(pos2(left, top)).show(|ui| {
            let height = (bottom - top - 24.0).max(120.0);
            egui::ScrollArea::vertical()
                .max_height(height)
                .show(ui, |ui| content(self, ui));
        });
    }

    fn whole_menu(&mut self, ui: &mut Ui) {
        if self.view.controls.is_some() {
            self.show_menu(ui);
            return;
        }
        for (key, page) in [
            ("bar-check", Page::Check),
            ("bar-mixer", Page::Mixer),
            ("bar-outputs", Page::Outputs),
            ("bar-settings", Page::Settings),
            ("menu-remote", Page::Remote),
        ] {
            if ui.button(self.tr.t(key)).clicked() {
                match page {
                    Page::Check => self.open_check(),
                    page => self.open(page),
                }
            }
        }
        ui.separator();
        self.show_menu(ui);
    }

    /// What can be done with the row that is selected (U18).
    fn selected_bar(&mut self, ui: &mut Ui) {
        let Some(selected) = self
            .selected
            .filter(|_| self.page == Page::List && !self.details && self.panel != Some(true))
        else {
            return;
        };
        let marking = self.marked.adding || self.marked.cues.len() > 1;
        Panel::bottom("selected")
            .exact_size(BAR + 4.0)
            .show_separator_line(false)
            .frame(plain(8, 0))
            .show(ui, |ui| {
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    if ui.button(self.tr.t("row-edit")).clicked() {
                        self.details = true;
                    }
                    if let Selected::Cue(cue) = selected
                        && !marking
                    {
                        if ui.button(self.tr.t("cue-to-standby")).clicked() {
                            self.command(Command::Standby(cue));
                        }
                        let mark = ui.button(icon::CHECK_SQUARE);
                        named(&mark, &self.tr.t("cue-mark"));
                        if mark.clicked() {
                            self.start_marking(ui, cue);
                        }
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let close = ui.button(icon::X);
                        named(&close, &self.tr.t("row-leave"));
                        if close.clicked() {
                            self.selected = None;
                        }
                        let name = match selected {
                            _ if marking => {
                                let cues = self.marked.cues.len();
                                Some(self.tr.tn("scene-cues", cues))
                            }
                            Selected::Cue(cue) => self.view.show.cue(cue).map(full_name),
                            Selected::Scene(scene) => {
                                self.view.show.scene(scene).map(|s| s.name.clone())
                            }
                        };
                        let name = RichText::new(name.unwrap_or_default());
                        ui.add(egui::Label::new(name.color(theme::NEUTRAL_400)).truncate());
                    });
                });
            });
    }

    pub(super) fn modes(&mut self, ui: &mut Ui) {
        let keys = ["mode-show", "mode-show-name", "mode-show-hint"];
        self.mode(ui, Mode::Show, keys);
        let keys = [
            "mode-rehearsal",
            "mode-rehearsal-name",
            "mode-rehearsal-hint",
        ];
        self.mode(ui, Mode::Rehearsal, keys);
    }

    /// Whether a control inside what scrolls was used. A finger that scrolls
    /// starts on something, so there it acts when it is lifted (U19).
    pub(super) fn used(&self, ui: &Ui, response: &Response) -> bool {
        if self.touch {
            response.clicked()
        } else {
            widgets::pressed(ui, response)
        }
    }

    /// One step back (N8). Returns whether there was one.
    pub fn back(&mut self) -> bool {
        self.capturing = None;
        if self.page != Page::List {
            self.page = Page::List;
        } else if self.details {
            self.details = false;
        } else if self.size != Size::Wide && self.panel == Some(true) {
            self.panel = Some(false);
        } else if self.selected.is_some() {
            self.selected = None;
        } else {
            return false;
        }
        true
    }
}
