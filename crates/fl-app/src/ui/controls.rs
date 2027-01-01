//! The bar of the show, and its controls: GO, the standby cue and the stops
//! (U3).

use egui::{Align, Align2, Color32, Layout, Rect, Response, RichText, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_link::ToEngine;
use fl_model::{Command, Edit, Mode};

use super::compact::Size;
use super::screen::{Page, Request, Screen};
use super::shape::Colours;
use super::sheet::Form;
use super::signs::Sign;
use super::theme;
use super::view::{Link, name_of};
use super::widgets::{self, Look, Says};

/// Where the standby cue starts, from the left of the controls.
const CARD: f32 = 292.0;

/// As wide as any time of day.
const CLOCK: f32 = 84.0;

const READY: Colours = Colours {
    played: [theme::STANDBY_TEXT; 2],
    left: [theme::STANDBY, theme::STANDBY_TEXT],
};

impl Screen {
    pub(super) fn bar(&mut self, ui: &mut Ui) {
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let name = match self.view.show.name.as_str() {
                "" => self.tr.t("show-unnamed"),
                name => name.to_owned(),
            };
            let title =
                RichText::new(format!("{}  {name}", icon::LIST)).font(theme::semibold(15.0));
            let button = ui.button(title);
            named(&button, &self.tr.ta("menu-show", &[("name", &name)]));
            bar_menu(ui, &button, |ui| self.show_menu(ui));
            if let Some(name) = self.view.controls.clone() {
                self.controlled(ui, &name);
            } else {
                let button = ui.button(format!("{} {}", icon::PLUS, self.tr.t("bar-add")));
                named(&button, &self.tr.t("bar-add"));
                bar_menu(ui, &button, |ui| self.when_open(ui, Self::add_menu));
                let (saved, colour) = self.saved();
                ui.label(RichText::new(saved).color(colour));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let clock = widgets::clock();
                let clock = RichText::new(clock.as_str()).font(theme::semibold(18.0));
                // The digits are not all as wide, and nothing must move.
                ui.add_sized([CLOCK, 22.0], egui::Label::new(clock));
                ui.add_space(6.0);
                let own = self.view.controls.is_none();
                if own && ui.button(self.tr.t("bar-settings")).clicked() {
                    self.toggle(Page::Settings);
                }
                let panel = ui.button(self.tr.t("bar-panel"));
                named(&panel, &self.tr.t("panel-toggle"));
                if panel.clicked() {
                    // From another page it is brought into view.
                    let seen = self.acts_on_list() && self.panel_is_open();
                    self.panel = Some(!seen);
                    self.page = Page::List;
                    self.capturing = None;
                }
                if own && ui.button(self.tr.t("bar-outputs")).clicked() {
                    self.toggle(Page::Outputs);
                }
                if own && ui.button(self.tr.t("bar-mixer")).clicked() {
                    self.toggle(Page::Mixer);
                }
                if own {
                    self.check_button(ui);
                    ui.add_space(14.0);
                    ui.spacing_mut().item_spacing.x = 0.0;
                    self.modes(ui);
                }
            });
        });
        // The clock goes on when nothing else changes.
        let wait = 1.0 - jiff::Timestamp::now().subsec_millisecond() as f32 / 1000.0;
        let wait = std::time::Duration::from_secs_f32(wait.clamp(0.01, 1.0));
        ui.ctx().request_repaint_after(wait);
    }

    fn check_button(&mut self, ui: &mut Ui) {
        let (text, fails) = (self.tr.t("bar-check"), self.view.fails());
        let (shown, name) = match fails {
            0 => (RichText::new(&text), text.clone()),
            fails => (
                RichText::new(format!("{text}  {} {fails}", icon::WARNING))
                    .color(theme::AMBER_TEXT),
                format!("{text}. {}", self.tr.tn("check-fails", fails)),
            ),
        };
        let button = ui.button(shown);
        named(&button, &name);
        if button.clicked() {
            if self.page == Page::Check {
                self.page = Page::List;
            } else {
                self.open_check();
            }
        }
    }

    /// What changes the show, switched off while it is locked (R51).
    pub(super) fn when_open(&mut self, ui: &mut Ui, content: impl FnOnce(&mut Self, &mut Ui)) {
        let open = !self.view.is_locked();
        if !open {
            super::widgets::note(ui, &self.tr.t("locked"));
        }
        ui.add_enabled_ui(open, |ui| content(self, ui));
    }

    /// One side of the switch between the two modes (U11).
    pub(super) fn mode(&mut self, ui: &mut Ui, mode: Mode, keys: [&str; 3]) {
        let [text, name, hint] = keys.map(|key| self.tr.t(key));
        let chosen = self.view.state.mode == mode;
        let colour = if chosen {
            theme::TEXT
        } else {
            theme::NEUTRAL_400
        };
        let text = RichText::new(text).color(colour);
        let fill = if chosen {
            theme::ACCENT_900
        } else {
            theme::PANEL
        };
        let response = ui.add(egui::Button::new(text).fill(fill));
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::RadioButton, true, chosen, &name)
        });
        let response = response.on_hover_text(hint);
        if response.clicked() && !chosen {
            // What is being typed is kept, before the show is locked.
            self.finish();
            self.command(Command::SetMode(mode));
        }
    }

    fn saved(&self) -> (String, egui::Color32) {
        if self.view.save_failed.is_some() {
            return (self.tr.t("saved-failed"), theme::AMBER_TEXT);
        }
        let text = match &self.view.saved {
            Some(at) => self.tr.ta("saved-at", &[("time", at)]),
            None => String::new(),
        };
        (text, theme::NEUTRAL_500)
    }

    pub(super) fn toggle(&mut self, page: Page) {
        if self.page == page {
            self.capturing = None;
            self.page = Page::List;
        } else {
            self.open(page);
        }
    }

    pub(super) fn open(&mut self, page: Page) {
        self.capturing = None;
        self.page = page;
        self.in_section = false;
        if page == Page::Outputs {
            self.ask(Request::Engine(ToEngine::Devices));
        }
    }

    pub(super) fn show_menu(&mut self, ui: &mut Ui) {
        if self.view.controls.is_some() {
            self.remote_menu(ui);
            return;
        }
        self.when_open(ui, |s, ui| {
            if ui.button(s.tr.t("menu-new")).clicked() {
                s.new_show();
            }
            if ui.button(s.tr.t("menu-open")).clicked() {
                s.open_show();
            }
        });
        if !self.keeps_shows && ui.button(self.tr.t("menu-save-as")).clicked() {
            self.ask(Request::SaveShowAs);
        }
        let portable = egui::Button::new(self.tr.t("menu-save-portable"));
        if ui.add_enabled(!self.view.is_locked(), portable).clicked() {
            self.save_portable();
        }
        // It opens another program over the window, so not in Show (R138).
        if !self.keeps_shows {
            ui.add_enabled_ui(!self.view.is_locked(), |ui| {
                ui.menu_button(self.tr.t("menu-sheet"), |ui| {
                    for (key, form) in [("sheet-page", Form::Page), ("sheet-table", Form::Table)] {
                        if ui.button(self.tr.t(key)).clicked() {
                            self.save_sheet(form);
                        }
                    }
                });
            });
        }
        if !self.keeps_shows && ui.button(self.tr.t("menu-reports")).clicked() {
            self.ask(Request::OpenReports);
        }
        ui.separator();
        ui.add_enabled_ui(!self.view.is_locked(), |ui| {
            if ui.button(self.tr.t("menu-undo")).clicked() {
                self.command(Command::Undo);
            }
            if ui.button(self.tr.t("menu-redo")).clicked() {
                self.command(Command::Redo);
            }
            if ui.button(self.tr.t("menu-renumber")).clicked() {
                self.edit(Edit::Renumber(None));
            }
            let cues: Vec<_> = self.view.show.all_cues().map(|cue| cue.id).collect();
            if ui.button(self.tr.t("menu-trim")).clicked() {
                self.trim(&cues);
            }
            if ui.button(self.tr.t("menu-match")).clicked() {
                self.match_levels(&cues);
            }
        });
        ui.separator();
        self.find_item(ui);
        if ui.button(self.tr.t("menu-fold")).clicked() {
            self.fold_all(true);
        }
        if ui.button(self.tr.t("menu-unfold")).clicked() {
            self.fold_all(false);
        }
        ui.separator();
        // On a small screen it is with the pages, at the top.
        let wide = self.size == Size::Wide;
        if wide && ui.button(self.tr.t("menu-remote")).clicked() {
            self.toggle(Page::Remote);
        }
        if ui.button(self.tr.t("menu-about")).clicked() {
            self.toggle(Page::About);
        }
        if ui.button(self.tr.t("menu-close")).clicked() {
            self.ask(Request::Close);
        }
    }

    pub(super) fn controls(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let part = |left: f32, width: f32| {
            Rect::from_min_size(pos2(left, area.top()), vec2(width, area.height()))
        };
        let panic = part(area.right() - 150.0, 150.0);
        let stop = part(panic.left() - 10.0 - 170.0, 170.0);
        let pause = part(stop.left() - 10.0 - 104.0, 104.0);
        let go = part(area.left(), 260.0);
        let left = area.left() + CARD;
        let standby = part(left, (pause.left() - 20.0 - left).max(0.0));

        self.standby_card(ui, standby);
        self.show_controls(ui, go, [pause, stop, panic]);
    }

    /// `stops`: **Pause all**, **Fade and stop all** and the panic.
    pub(super) fn show_controls(&mut self, ui: &mut Ui, go: Rect, stops: [Rect; 3]) {
        let [pause, stop, panic] = stops;
        if self.go_button(ui, go) {
            self.command(Command::Go { repeat: false });
        }
        if self.pause_button(ui, pause) {
            self.command(self.pause_or_resume());
        }
        let keys = &self.view.config.interface.keys;
        let key = match self.touch {
            true => String::new(),
            false => self.key_name(&keys.stop),
        };
        let left = self.view.state.stop_all_left;
        let look = Look {
            fill: theme::AMBER_BG,
            hover: theme::AMBER_HOVER,
            text: theme::AMBER_TEXT,
            border: theme::AMBER,
            // Pressed again, it cuts (R11).
            sign: Some(Sign::of_stop(self.view.config.stop.fade_ms, left.is_some())),
            left,
        };
        let title = self.tr.t("fade-stop");
        let response = widgets::big_button(ui, stop, &says(&title, &key), &look);
        if widgets::pressed(ui, &response) {
            self.command(Command::FadeStopAll);
        }
        let look = Look {
            fill: theme::ON_AIR,
            hover: theme::ON_AIR_HOVER,
            text: egui::Color32::WHITE,
            border: theme::ON_AIR,
            sign: Some(Sign::Stop),
            left: None,
        };
        let title = self.tr.t("panic");
        let twice = match self.touch {
            true => String::new(),
            false => self.tr.ta("panic-key", &[("key", &key)]),
        };
        let response = widgets::big_button(ui, panic, &says(&title, &twice), &look);
        if widgets::pressed(ui, &response) {
            self.command(Command::Panic);
        }
    }

    fn pause_button(&self, ui: &Ui, rect: Rect) -> bool {
        let resumes = self.pause_or_resume() == Command::ResumeAll;
        let lit = resumes && widgets::blink(ui);
        let look = Look {
            fill: if resumes && lit {
                theme::AMBER_BG
            } else {
                theme::SURFACE
            },
            hover: if resumes {
                theme::AMBER_HOVER
            } else {
                theme::NEUTRAL_800
            },
            text: match (resumes, self.view.can_pause()) {
                (true, _) if lit => theme::AMBER_TEXT,
                (true, _) => theme::AMBER,
                (false, true) => theme::TEXT,
                (false, false) => theme::NEUTRAL_500,
            },
            border: if resumes {
                theme::AMBER
            } else {
                theme::NEUTRAL_700
            },
            sign: Some(if resumes { Sign::Play } else { Sign::Pause }),
            left: None,
        };
        let title = self.tr.t(if resumes { "resume-all" } else { "pause-all" });
        let key = match self.touch || self.key_is_taken(super::keys::Action::Pause) {
            true => String::new(),
            false => self.key_name(&self.view.config.interface.keys.pause),
        };
        // On a small screen there is only room for its sign.
        let says = Says {
            sign_alone: self.size != Size::Wide,
            ..says(&title, &key)
        };
        let response = widgets::big_button(ui, rect, &says, &look);
        widgets::pressed(ui, &response)
    }

    fn go_button(&self, ui: &Ui, rect: Rect) -> bool {
        let waiting = self.view.state.waiting.is_some();
        let caption = if self.view.too_soon.is_some() {
            self.tr.t("go-too-soon")
        } else if waiting {
            self.tr.t("go-loading")
        } else if self.view.state.entering.is_some() {
            self.tr.t("go-enters-now")
        } else if self.view.state.holding.is_some() {
            self.tr.t("go-ends-pass")
        } else if self.touch {
            String::new()
        } else {
            self.key_name(&self.view.config.interface.keys.go)
        };
        let look = if self.view.go_is_off() {
            Look {
                fill: theme::STANDBY_OFF,
                hover: theme::STANDBY_OFF,
                text: theme::NEUTRAL_500,
                border: theme::NEUTRAL_800,
                sign: None,
                left: None,
            }
        } else {
            Look {
                fill: theme::STANDBY,
                hover: theme::STANDBY_HOVER,
                text: egui::Color32::WHITE,
                border: theme::STANDBY,
                sign: None,
                left: None,
            }
        };
        let size = (rect.height() * 0.42).min(64.0);
        let response = {
            let says = Says {
                font: theme::semibold(size),
                ..says("GO", &caption)
            };
            widgets::big_button(ui, rect, &says, &look)
        };
        // It goes to the engine even if it looks off: the engine decides.
        widgets::pressed(ui, &response)
    }

    fn standby_state(&self, is_broken: bool) -> (String, Color32) {
        if is_broken {
            return (self.tr.t("standby-broken"), theme::AMBER);
        }
        match self.view.enters_in() {
            Some(left) => {
                let left = widgets::time(left.ceil());
                let enters = self.tr.ta("standby-enters", &[("time", &left)]);
                (enters, theme::STANDBY_LIGHT)
            }
            None => (self.tr.t("standby"), theme::STANDBY_TEXT),
        }
    }

    /// What GO fires and how much sounds, over what is open on a phone (U58).
    pub(super) fn standby_line(&mut self, ui: &mut Ui, rect: Rect) {
        let show = self.view.show.clone();
        let cue = self.view.state.standby.and_then(|id| show.cue(id));
        let is_broken = cue.is_some_and(|cue| self.view.broken(cue.id).is_some());
        let (label, colour) = self.standby_state(is_broken);
        let (mut left, mut right) = (rect, rect);
        if !self.view.state.voices.is_empty() {
            right.min.x = rect.right() - rect.width() * 0.45;
            left.max.x = right.left() - 8.0;
            // The one that ends first (U62).
            if let Some(voice) = self.ends_first() {
                let time = right.with_min_x(right.right() - 72.0);
                self.time_left(ui, time, &voice);
                right.max.x = time.left() - 10.0;
            }
            self.sounding_title(ui, right);
        }
        let painter = ui.painter_at(left);
        let (align, font) = (Align2::LEFT_CENTER, theme::semibold(12.0));
        left.min.x += widgets::line(&painter, left, align, &label, font, colour) + 8.0;
        let name = cue.map(super::view::full_name).unwrap_or_default();
        let font = theme::semibold(15.0);
        widgets::line(&painter, left, align, &name, font, theme::TEXT);
        widgets::say(ui, left, "standby", &format!("{label}: {name}"));
    }

    pub(super) fn standby_card(&mut self, ui: &mut Ui, rect: Rect) {
        let show = self.view.show.clone();
        let cue = self.view.state.standby.and_then(|id| show.cue(id));
        let broken = cue.and_then(|cue| self.view.broken(cue.id));
        let (label, colour) = self.standby_state(broken.is_some());
        let mut spoken = label.clone();
        let painter = ui.painter_at(rect);
        let mut top = rect.top();
        let mut row = |height: f32| {
            let line = Rect::from_min_size(pos2(rect.left(), top), vec2(rect.width(), height));
            top += height;
            line
        };
        let left = Align2::LEFT_CENTER;
        let small = theme::semibold(13.0);
        // On a small screen: the title, the cue, and one line more.
        let is_wide = self.size == Size::Wide;
        let (title, name_row, large) = match is_wide {
            true => (24.0, 48.0, 38.0),
            false => (18.0, 30.0, 23.0),
        };
        widgets::line(&painter, row(title), left, &label, small, colour);
        if let Some(cue) = cue {
            let mut line = row(name_row);
            let number = theme::semibold(large);
            let colour = match broken {
                Some(_) => theme::AMBER_TEXT,
                None => theme::STANDBY_LIGHT,
            };
            if !cue.number.is_empty() {
                let width = widgets::line(&painter, line, left, &cue.number, number, colour);
                line.min.x = (line.min.x + width + large / 2.0).min(line.max.x);
            }
            let name = name_of(cue);
            let font = theme::semibold(large);
            widgets::line(&painter, line, left, &name, font, theme::TEXT);
            let notes = cue.notes.lines().next().unwrap_or_default();
            if is_wide || !notes.is_empty() {
                let (height, size) = if is_wide { (32.0, 18.0) } else { (22.0, 14.0) };
                let font = theme::font(size);
                widgets::line(&painter, row(height), left, notes, font, theme::NEUTRAL_200);
            }
            let mut parts = vec![self.kind_name(&cue.kind), self.time_text(cue)];
            parts.push(self.target_text(cue).0);
            parts.retain(|part| !part.is_empty());
            let detail = parts.join(" · ");
            if is_wide || notes.is_empty() {
                let (height, size) = if is_wide { (28.0, 15.0) } else { (22.0, 14.0) };
                let font = theme::font(size);
                widgets::line(
                    &painter,
                    row(height),
                    left,
                    &detail,
                    font,
                    theme::NEUTRAL_500,
                );
            }
            // What is left of the card, on a large screen.
            if is_wide {
                let shape = Rect::from_min_max(pos2(rect.left(), top + 2.0), rect.max);
                self.draw_shape(&painter, shape, cue.id, 0.0, &READY);
            }
            for part in [&cue.number, &name, &cue.notes, &detail] {
                if !part.is_empty() {
                    spoken = format!("{spoken}, {part}");
                }
            }
        } else {
            let text = match &self.view.link {
                Link::Ready if self.view.show.cues.is_empty() => self.tr.t("standby-empty"),
                Link::Ready => self.tr.t("standby-end"),
                Link::Starting => self.tr.t("link-starting"),
                Link::Lost | Link::Failed(_) => String::new(),
            };
            let font = theme::semibold(if is_wide { 28.0 } else { 18.0 });
            widgets::line(
                &painter,
                row(name_row),
                left,
                &text,
                font,
                theme::NEUTRAL_500,
            );
            spoken = format!("{spoken}, {text}");
        }
        widgets::say(ui, rect, "standby", &spoken);
    }
}

/// A menu of the bar. It opens over the text of the standby cue, because
/// nothing may cover GO or the stops (U3).
fn bar_menu(ui: &Ui, button: &Response, content: impl FnOnce(&mut Ui)) {
    let bar = ui.max_rect();
    let place = pos2(bar.left() + CARD - 8.0, bar.bottom() + 2.0);
    egui::Popup::menu(button).at_position(place).show(content);
}

/// The name of a control whose text has an icon.
fn says<'a>(title: &'a str, caption: &'a str) -> Says<'a> {
    Says {
        title,
        font: theme::semibold(18.0),
        caption,
        sign_alone: false,
    }
}

pub(super) fn named(response: &Response, name: &str) {
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
}
