//! The screen of a phone: the same parts, with GO and the stops under the
//! thumb and one thing at a time in the middle (U17 to U19).

use egui::{Align, Layout, Margin, Panel, Popup, Rect, Response, RichText, Stroke, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_model::{Command, Mode};

use super::cards::SMALL_CARD;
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
/// On a low screen: without the line that says what it is.
const STANDBY_LOW: f32 = 56.0;
/// The standby in one line, over what is open.
const LINE: f32 = 26.0;
/// From this height on, nothing of the show is covered by what is open.
const TABLET: f32 = 1000.0;
/// From this width on, the sections of the settings are at its left.
const TWO: f32 = 640.0;

/// What sounds, with two cards and their title. It is as tall with one or
/// none, so that no button moves when a sound begins.
const SOUNDING_LOW: f32 = 2.0 * SMALL_CARD + 36.0;
/// The levels of the outputs under it.
const LEVELS: f32 = 32.0;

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
        self.menu_room = screen;
        match self.size {
            Size::Sideways => self.sideways(ui, screen),
            _ => self.upright(ui, screen),
        }
    }

    /// Something is open over the list.
    fn has_sheet(&self) -> bool {
        match self.page {
            Page::List => self.details && self.selected.is_some(),
            // It is a question, and not a place to be in.
            Page::Closing => false,
            _ => true,
        }
    }

    fn upright(&mut self, ui: &mut Ui, screen: Rect) {
        // A tablet has room for all. On a phone what is open takes the place
        // of everything but the controls (U58).
        let covers = self.has_sheet() && screen.height() < TABLET;
        let is_low = screen.height() < 700.0;
        let go = (screen.height() * 0.17).clamp(122.0, 150.0);
        self.menu_room.max.y = screen.bottom() - go;
        if !covers {
            self.bar_panel(ui);
            Panel::top("standby")
                .exact_size(if is_low { STANDBY_LOW } else { STANDBY })
                .show_separator_line(false)
                .frame(plain(10, 4))
                .show(ui, |ui| self.standby_card(ui, ui.max_rect()));
        }
        Panel::bottom("controls")
            .exact_size(go)
            .show_separator_line(false)
            .frame(plain(8, 8))
            .show(ui, |ui| self.compact_controls(ui));
        if covers {
            self.sheet(ui, true);
            return;
        }
        // Two cards, with the levels beside its title or under it (U62).
        let sounding = if is_low {
            SOUNDING_LOW
        } else if screen.width() < TWO {
            SOUNDING_LOW + LEVELS
        } else {
            // Two also, in one line each.
            SOUNDING_LOW + LEVELS + 8.0
        };
        self.sounding_panel(ui, sounding);
        self.compact_middle(ui);
    }

    fn sideways(&mut self, ui: &mut Ui, screen: Rect) {
        let covers = self.has_sheet();
        let width = (screen.width() * 0.42).clamp(260.0, 420.0);
        self.menu_room.min.x = screen.left() + width;
        if !covers {
            self.bar_panel(ui);
        }
        Panel::left("controls")
            .exact_size(width)
            .resizable(false)
            .show_separator_line(false)
            .frame(plain(0, 0))
            .show(ui, |ui| {
                // The bar stays over the controls, which do not move.
                if covers {
                    self.bar_panel(ui);
                }
                let all = ui.available_rect_before_wrap().shrink2(vec2(8.0, 6.0));
                let standby = all.with_max_y(all.top() + STANDBY);
                self.standby_card(ui, standby);
                let rest = all.with_min_y(standby.bottom() + GAP);
                let place = egui::UiBuilder::new().max_rect(rest);
                ui.scope_builder(place, |ui| self.compact_controls(ui));
            });
        if covers {
            self.sheet(ui, false);
            return;
        }
        self.sounding_panel(ui, SOUNDING_LOW);
        self.compact_middle(ui);
    }

    fn bar_panel(&mut self, ui: &mut Ui) {
        Panel::top("bar")
            .exact_size(BAR)
            .frame(plain(6, 0).fill(theme::SURFACE))
            .show(ui, |ui| self.compact_bar(ui));
    }

    fn sounding_panel(&mut self, ui: &mut Ui, height: f32) {
        Panel::bottom("sounding")
            .exact_size(height)
            .show_separator_line(false)
            .frame(plain(8, 4))
            .show(ui, |ui| self.sounding(ui));
    }

    /// The list, the panel, or on a tablet what is open.
    fn compact_middle(&mut self, ui: &mut Ui) {
        if self.has_sheet() {
            self.sheet(ui, false);
            return;
        }
        self.selected_bar(ui);
        self.notices_panel(ui);
        let frame = egui::Frame::new().fill(theme::PANEL).outer_margin(Margin {
            left: 8,
            right: 8,
            top: 6,
            bottom: 0,
        });
        egui::CentralPanel::default()
            .frame(match self.page {
                Page::List => frame,
                _ => frame.inner_margin(10),
            })
            .show(ui, |ui| match self.page {
                Page::List if self.panel == Some(true) => {
                    self.find_bar(ui);
                    self.panel(ui);
                }
                _ => self.in_middle(ui),
            });
    }

    /// What is open, over the list. `alone`: nothing else says what GO fires.
    fn sheet(&mut self, ui: &mut Ui, alone: bool) {
        if alone {
            Panel::top("sheet-standby")
                .exact_size(LINE)
                .show_separator_line(false)
                .frame(plain(10, 0))
                .show(ui, |ui| self.standby_line(ui, ui.max_rect()));
        }
        self.notices_panel(ui);
        let frame = egui::Frame::new()
            .fill(theme::SURFACE)
            .stroke(Stroke::new(1.0, theme::ACCENT_300))
            .inner_margin(Margin {
                left: 10,
                right: 6,
                top: 6,
                bottom: 6,
            })
            .outer_margin(Margin {
                left: 6,
                right: 6,
                top: if alone { 0 } else { 6 },
                bottom: if alone { 0 } else { 4 },
            });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            if self.page == Page::List {
                self.editor(ui);
                return;
            }
            self.sheet_title(ui);
            match self.page {
                Page::Settings | Page::Outputs if ui.available_width() >= TWO => self.sections(ui),
                _ => self.page(ui),
            }
        });
    }

    fn sheet_title(&mut self, ui: &mut Ui) {
        let is_roomy = ui.available_width() >= TWO;
        let section = self.open_section_name().filter(|_| !is_roomy);
        let title = section.clone().unwrap_or_else(|| self.open_name());
        ui.horizontal(|ui| {
            if section.is_some() {
                let back = ui.add(widgets::sign(ui, icon::ARROW_LEFT));
                named(&back, &self.tr.t("settings-title"));
                if back.clicked() {
                    self.in_section = false;
                    self.capturing = None;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let close = ui.add(widgets::sign(ui, icon::X));
                named(&close, &self.tr.t("page-back"));
                if close.clicked() {
                    self.page = Page::List;
                    self.capturing = None;
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let title = RichText::new(title).font(theme::semibold(18.0));
                    ui.add(egui::Label::new(title).truncate());
                });
            });
        });
        ui.add_space(4.0);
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
            // What the check found is seen without opening it (U62).
            let fails = self.view.fails();
            let (colour, says) = match fails {
                _ if self.view.controls.is_some() => (theme::TEXT, String::new()),
                0 => (theme::TEXT, String::new()),
                fails => (theme::AMBER_TEXT, self.tr.tn("check-fails", fails)),
            };
            let menu = ui.button(RichText::new(icon::LIST).color(colour));
            named(&menu, &self.tr.t("bar-menu"));
            let menu = match says.is_empty() {
                true => menu,
                false => menu.on_hover_text(says),
            };
            let top = ui.max_rect().bottom() + 2.0;
            self.compact_menu(&menu, top, Self::whole_menu);
            let own = self.view.controls.is_none();
            if own {
                let add = ui.button(icon::PLUS);
                named(&add, &self.tr.t("bar-add"));
                self.compact_menu(&add, top, |s, ui| s.when_open(ui, Self::add_menu));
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
        button: &Response,
        top: f32,
        content: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let (left, bottom) = (self.menu_room.left(), self.menu_room.bottom());
        Popup::menu(button).at_position(pos2(left, top)).show(|ui| {
            let height = (bottom - top - 24.0).max(120.0);
            // A menu is not as tall as it could be, unless it is told.
            ui.set_max_height(height);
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
            let mut text = RichText::new(self.tr.t(key));
            let fails = self.view.fails();
            if matches!(page, Page::Check) && fails > 0 {
                let what = format!("{}  {} {fails}", text.text(), icon::WARNING);
                text = RichText::new(what).color(theme::AMBER_TEXT);
            }
            if ui.button(text).clicked() {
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
                        && ui.button(self.tr.t("cue-to-standby")).clicked()
                    {
                        self.command(Command::Standby(cue));
                    }
                    let more = ui.button(icon::DOTS_THREE);
                    named(&more, &self.tr.t("row-more"));
                    let top = self.menu_room.top() + BAR + 2.0;
                    self.compact_menu(&more, top, |s, ui| s.more_menu(ui, selected));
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
        if self.page == Page::Settings && self.in_section && self.size != Size::Wide {
            self.in_section = false;
        } else if self.page != Page::List {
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
