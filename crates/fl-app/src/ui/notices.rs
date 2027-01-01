//! The notices, in a place of their own that is always there (U6).

use egui::{Align2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use egui_phosphor::regular as icon;
use fl_engine::director::EngineNotice;
use fl_engine::listen::ListenNotice;
use fl_link::{Device, LinkNotice, ToEngine};
use fl_model::{Command, CueId, DeviceRef, Notice, Unsent};
use fl_store::OpenError;

use super::compact::Size;
use super::screen::{Request, Screen};
use super::view::{Link, News};
use super::{theme, widgets};

/// In order: the gravest one first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Gravity {
    /// The show is not as it should sound.
    Danger,
    Warning,
    /// An answer to what the operator just did.
    Answer,
    Later,
}

#[derive(Debug, Clone, PartialEq)]
enum Action {
    /// Puts the next cue on standby.
    Skip,
    FindFile(CueId),
    SendElsewhere(DeviceRef),
    Retry,
    SaveAs,
    /// What would fail in the show.
    Check,
    StopMeasuring,
    /// Everything that is paused goes on.
    Resume,
    /// The times of the day of this show are active (R103).
    AcceptTimes,
}

/// What the button that closes a notice does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Close {
    News(u64),
    Check,
    PauseKey,
}

enum Asked {
    Request(Box<Request>),
    Check,
}

impl Asked {
    fn request(request: Request) -> Self {
        Self::Request(Box::new(request))
    }
}

struct Shown {
    gravity: Gravity,
    title: String,
    detail: String,
    actions: Vec<Action>,
    /// `None`: it lasts as long as its cause.
    id: Option<Close>,
}

impl Screen {
    fn all_notices(&self) -> Vec<Shown> {
        let mut all = Vec::new();
        let mut add = |gravity, title: String, detail: String, actions: Vec<Action>, id| {
            all.push(Shown {
                gravity,
                title,
                detail,
                actions,
                id,
            });
        };
        match &self.view.link {
            Link::Lost if self.view.controls.is_some() => add(
                Gravity::Danger,
                self.tr.t("remote-lost"),
                self.tr.t("remote-lost-more"),
                Vec::new(),
                None,
            ),
            Link::Lost => add(
                Gravity::Danger,
                self.tr.t("link-lost"),
                self.tr.t("link-lost-more"),
                Vec::new(),
                None,
            ),
            Link::Failed(error) => add(
                Gravity::Danger,
                self.tr.t("link-failed"),
                error.clone(),
                vec![Action::Retry],
                None,
            ),
            Link::Starting | Link::Ready => {}
        }
        for (device, name, outputs) in self.lost_devices() {
            add(
                Gravity::Danger,
                self.tr.ta("device-lost", &[("device", &name)]),
                self.tr.ta("device-lost-more", &[("outputs", &outputs)]),
                vec![Action::SendElsewhere(device)],
                None,
            );
        }
        if let Some(cue) = self.view.standby()
            && let Some(why) = self.view.broken(cue.id)
        {
            let name = self.view.short_name(cue.id).unwrap_or_default();
            let mut actions = vec![Action::Skip];
            if cue.source().is_some() && !self.view.is_locked() {
                actions.insert(0, Action::FindFile(cue.id));
            }
            add(
                Gravity::Danger,
                self.tr.ta("standby-is-broken", &[("cue", &name)]),
                format!("{} {why}", self.tr.t("standby-is-broken-more")),
                actions,
                None,
            );
        }
        let projection = &self.view.projection;
        for (is, key, more) in [
            (
                projection.fallen,
                "projection-fallen",
                "projection-fallen-more",
            ),
            (projection.lost, "projection-lost", "projection-lost-more"),
        ] {
            if is && projection.on {
                let (title, more) = (self.tr.t(key), self.tr.t(more));
                add(Gravity::Danger, title, more, Vec::new(), None);
            }
        }
        let paused = self.view.paused();
        if !paused.is_empty() {
            let names = paused.iter().filter_map(|cue| self.view.short_name(*cue));
            let names: Vec<String> = names.collect();
            add(
                Gravity::Warning,
                self.tr.ta("paused", &[("cues", &names.join(", "))]),
                self.tr.t("paused-more"),
                vec![Action::Resume],
                None,
            );
        }
        if self.view.state.times_wait {
            add(
                Gravity::Warning,
                self.tr.t("times-wait"),
                self.tr.t("times-wait-more"),
                vec![Action::AcceptTimes],
                None,
            );
        }
        if self.key_is_taken(super::keys::Action::Pause) && !self.pause_key_closed {
            let key = self.key_name(&self.view.config.interface.keys.pause);
            add(
                Gravity::Later,
                self.tr.ta("pause-key-taken", &[("key", &key)]),
                self.tr.t("pause-key-taken-more"),
                Vec::new(),
                Some(Close::PauseKey),
            );
        }
        if let Some((path, error, copy)) = &self.view.save_failed {
            let copy = copy.as_ref().map(|copy| copy.display().to_string());
            let more = match &copy {
                Some(copy) => self.tr.ta("save-failed-copy", &[("copy", copy)]),
                None => error.clone(),
            };
            let path = path.display().to_string();
            add(
                Gravity::Warning,
                self.tr.ta("save-failed", &[("path", &path)]),
                more,
                vec![Action::SaveAs],
                None,
            );
        }
        if let Some(cue) = self.view.state.waiting {
            let name = self.view.short_name(cue).unwrap_or_default();
            let title = self.tr.ta("cue-loading", &[("cue", &name)]);
            let more = self.tr.t("cue-loading-more");
            add(Gravity::Warning, title, more, Vec::new(), None);
        }
        for news in &self.view.news {
            if let Some((gravity, title, detail)) = self.news(news) {
                add(
                    gravity,
                    title,
                    detail,
                    Vec::new(),
                    Some(Close::News(news.id)),
                );
            }
        }
        if let Some(text) = self.proposing_notice() {
            let going = self.proposing.is_going();
            let actions = going.then_some(Action::StopMeasuring);
            let actions = actions.into_iter().collect();
            add(Gravity::Answer, text, String::new(), actions, None);
        }
        let fails = self.view.fails();
        if self.view.is_locked() && fails > 0 && !self.check_closed {
            add(
                Gravity::Warning,
                self.tr.tn("check-fails", fails),
                self.tr.t("check-fails-more"),
                vec![Action::Check],
                Some(Close::Check),
            );
        }
        let cues = self.view.show.all_cues().map(|cue| cue.id);
        let broken = cues
            .filter(|cue| Some(*cue) != self.view.state.standby)
            .filter(|cue| self.view.broken(*cue).is_some());
        let names: Vec<String> = broken.filter_map(|cue| self.view.short_name(cue)).collect();
        if !names.is_empty() {
            let title = self.tr.tn("cues-broken", names.len());
            let first: Vec<&str> = names.iter().take(8).map(String::as_str).collect();
            let more = if names.len() > first.len() { "…" } else { "" };
            let detail = format!("{}{more}", first.join(", "));
            add(Gravity::Later, title, detail, Vec::new(), None);
        }
        all.sort_by_key(|shown| shown.gravity);
        all
    }

    /// The devices without sound, with their name and that of their outputs.
    fn lost_devices(&self) -> Vec<(DeviceRef, String, String)> {
        let mut lost: Vec<(DeviceRef, String, Vec<&str>)> = Vec::new();
        for state in self.view.state.outputs.iter().filter(|o| o.lost) {
            let output = self.view.show.outputs.iter();
            let output = output.clone().find(|output| output.id == state.output);
            let Some(output) = output else { continue };
            match lost.iter_mut().find(|(device, ..)| *device == state.device) {
                Some((_, _, outputs)) => outputs.push(&output.name),
                None => {
                    let name = self.device_name(&state.device, &state.device_name);
                    lost.push((state.device.clone(), name, vec![&output.name]));
                }
            }
        }
        let joined = lost.into_iter();
        joined
            .map(|(device, name, outputs)| (device, name, outputs.join(", ")))
            .collect()
    }

    pub(super) fn device_name(&self, device: &DeviceRef, known: &str) -> String {
        if !known.is_empty() {
            return known.to_owned();
        }
        let listed = self.view.devices.iter().find(|d| d.device == *device);
        listed.map_or_else(|| device.device.clone(), |device| self.listed_name(device))
    }

    pub(super) fn listed_name(&self, device: &Device) -> String {
        if device.name.is_empty() {
            return self.tr.t("device-system");
        }
        device.name.clone()
    }

    fn news(&self, news: &News) -> Option<(Gravity, String, String)> {
        let cue = |id: &CueId| self.view.short_name(*id).unwrap_or_default();
        let answer = |title| Some((Gravity::Answer, title, String::new()));
        match &news.what {
            LinkNotice::Engine(EngineNotice::Show(notice)) => match notice {
                Notice::EndOfList => answer(self.tr.t("end-of-list")),
                Notice::NothingSounding(id) => {
                    answer(self.tr.ta("nothing-sounding", &[("cue", &cue(id))]))
                }
                Notice::TooManyVoices(id) => {
                    answer(self.tr.ta("too-many-voices", &[("cue", &cue(id))]))
                }
                Notice::CueSounding(id) => answer(self.tr.ta("cue-sounding", &[("cue", &cue(id))])),
                Notice::Locked => answer(self.tr.t("locked")),
                Notice::LastOutput => answer(self.tr.t("last-output")),
                Notice::Broken(id) => answer(self.tr.ta("left-out", &[("cue", &cue(id))])),
                Notice::AtItsTime(id) => answer(self.tr.ta("at-its-time", &[("cue", &cue(id))])),
                Notice::JustFired(id) => answer(self.tr.ta("just-fired", &[("cue", &cue(id))])),
                Notice::Missed(id) => Some((
                    Gravity::Warning,
                    self.tr.ta("time-missed", &[("cue", &cue(id))]),
                    self.tr.t("time-missed-more"),
                )),
                Notice::TooSoon | Notice::Loading(_) => None,
            },
            LinkNotice::Engine(EngineNotice::DeviceBack { device }) => {
                let name = self.device_name(device, "");
                answer(self.tr.ta("device-back", &[("device", &name)]))
            }
            LinkNotice::Engine(EngineNotice::Listen(why)) => answer(match why {
                ListenNotice::NoHeadphones => self.tr.t("listen-none"),
                ListenNotice::Shared => self.tr.t("listen-shared"),
                ListenNotice::Lost => self.tr.t("listen-lost"),
            }),
            LinkNotice::Engine(EngineNotice::NoRealtime { .. }) => Some((
                Gravity::Later,
                self.tr.t("no-realtime"),
                self.tr.t("no-realtime-more"),
            )),
            LinkNotice::Engine(
                EngineNotice::DeviceLost { .. } | EngineNotice::FileFailed { .. },
            )
            | LinkNotice::Save(_) => None,
            LinkNotice::NotOpened { path, error } => {
                let path = path.display().to_string();
                let title = self.tr.ta("not-opened", &[("path", &path)]);
                let why = match error {
                    OpenError::TooNew(_) => self.tr.t("not-opened-newer"),
                    error => error.to_string(),
                };
                Some((Gravity::Warning, title, why))
            }
            LinkNotice::FromBackup(_) => Some((
                Gravity::Warning,
                self.tr.t("from-backup"),
                self.tr.t("from-backup-more"),
            )),
            LinkNotice::Refused(why) => Some((Gravity::Warning, self.tr.t("refused"), why.clone())),
            LinkNotice::Input { name, lost: false } => {
                answer(self.tr.ta("input-back", &[("name", name)]))
            }
            LinkNotice::Input { name, lost: true } => Some((
                Gravity::Warning,
                self.tr.ta("input-lost", &[("name", name)]),
                self.tr.t("input-lost-more"),
            )),
            LinkNotice::Engine(EngineNotice::NotSent { cue: id, to, why }) => {
                let title = self.tr.ta("not-sent", &[("cue", &cue(id)), ("to", to)]);
                let why = match why {
                    Unsent::Fault(fault) => self.fault_text(*fault),
                    Unsent::Late => self.tr.t("not-sent-late"),
                    Unsent::Failed(error) => error.clone(),
                };
                Some((Gravity::Warning, title, why))
            }
            LinkNotice::Destination { name, lost: false } => {
                answer(self.tr.ta("destination-back", &[("name", name)]))
            }
            LinkNotice::Destination { name, lost: true } => Some((
                Gravity::Warning,
                self.tr.ta("destination-lost", &[("name", name)]),
                self.tr.t("destination-lost-more"),
            )),
            LinkNotice::OscRefused(why) => {
                Some((Gravity::Warning, self.tr.t("osc-refused"), why.clone()))
            }
            LinkNotice::NotSeen { file, why } => {
                let mut cues = self.view.show.all_cues();
                let is_it = |cue: &&std::sync::Arc<fl_model::Cue>| {
                    cue.is_seen() && cue.source() == Some(file)
                };
                let name = match cues.find(is_it) {
                    Some(cue) => super::view::full_name(cue),
                    None => file.display().to_string(),
                };
                let title = self.tr.ta("not-seen", &[("cue", &name)]);
                Some((Gravity::Warning, title, why.clone()))
            }
            LinkNotice::Device { name, lost } => {
                let key = if *lost {
                    "device-left"
                } else {
                    "device-entered"
                };
                answer(self.tr.ta(key, &[("name", name)]))
            }
            LinkNotice::TooLate => Some((
                Gravity::Warning,
                self.tr.t("too-late"),
                self.tr.t("too-late-more"),
            )),
            LinkNotice::SoundTaken => Some((
                Gravity::Warning,
                self.tr.t("sound-taken"),
                self.tr.t("sound-taken-more"),
            )),
            LinkNotice::AnotherEngine => Some((
                Gravity::Warning,
                self.tr.t("link-back"),
                self.tr.t("link-lost-more"),
            )),
            LinkNotice::MaySleep => Some((
                Gravity::Later,
                self.tr.t("may-sleep"),
                self.tr.t("may-sleep-more"),
            )),
            LinkNotice::Repaired(values) => {
                let title = self.tr.t("repaired");
                Some((Gravity::Later, title, values.join("; ")))
            }
            LinkNotice::StillSounding => answer(self.tr.t("still-sounding")),
        }
    }

    pub(super) fn has_notices(&self) -> bool {
        !self.all_notices().is_empty()
    }

    pub(super) fn notices(&mut self, ui: &mut Ui) {
        let rect = ui.max_rect();
        let all = self.all_notices();
        let Some(first) = all.first() else {
            self.quiet(ui, rect);
            return;
        };
        let (fill, border, sign) = match first.gravity {
            Gravity::Danger => (theme::ON_AIR, theme::ON_AIR_TEXT, icon::WARNING_OCTAGON),
            Gravity::Warning => (theme::AMBER_BG, theme::AMBER, icon::WARNING),
            Gravity::Answer | Gravity::Later => (theme::SURFACE, theme::NEUTRAL_700, icon::INFO),
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        let stroke = Stroke::new(1.0, border);
        let painter = ui.painter();
        painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
        let place =
            Rect::from_center_size(pos2(rect.left() + 26.0, rect.center().y), vec2(28.0, 28.0));
        let center = Align2::CENTER_CENTER;
        widgets::line(painter, place, center, sign, theme::font(24.0), theme::TEXT);

        // The buttons first, from the right: the text takes what is left.
        let mut asked = None;
        let mut closed = None;
        let inner = rect.shrink2(vec2(12.0, 0.0));
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let builder = egui::UiBuilder::new().max_rect(inner).layout(layout);
        let left = ui
            .scope_builder(builder, |ui| {
                if let Some(id) = first.id {
                    let button = ui.button(icon::X);
                    super::controls::named(&button, &self.tr.t("notice-close"));
                    if button.clicked() {
                        closed = Some(id);
                    }
                }
                // On a small screen the text would have no room: all goes in
                // the menu.
                let is_wide = self.size == Size::Wide;
                if is_wide {
                    for action in first.actions.iter().rev() {
                        self.action(ui, action, &mut asked);
                    }
                }
                let rest = if is_wide { all.get(1..) } else { Some(&*all) };
                if let Some(more) = rest.filter(|more| !more.is_empty()) {
                    let text = match is_wide {
                        true => self.tr.tn("notices-more", more.len()),
                        false => self.tr.tn("notices-all", more.len()),
                    };
                    ui.menu_button(text, |ui| {
                        let screen = ui.ctx().content_rect().width();
                        ui.set_max_width(520.0_f32.min(screen - 40.0));
                        for (n, notice) in more.iter().enumerate() {
                            if n > 0 {
                                ui.separator();
                            }
                            let title = RichText::new(&notice.title).font(theme::semibold(14.0));
                            ui.add(egui::Label::new(title).wrap());
                            if !notice.detail.is_empty() {
                                widgets::note(ui, &notice.detail);
                            }
                            ui.horizontal_wrapped(|ui| {
                                for action in &notice.actions {
                                    self.action(ui, action, &mut asked);
                                }
                            });
                        }
                    });
                }
                ui.min_rect().left()
            })
            .inner;

        let text = Rect::from_min_max(
            pos2(rect.left() + 50.0, rect.top()),
            pos2(left - 12.0, rect.bottom()),
        );
        let (top, bottom) = text.split_top_bottom_at_fraction(0.5);
        let painter = ui.painter();
        let (title, font) = (&first.title, theme::semibold(16.0));
        if first.detail.is_empty() {
            widgets::line(painter, text, Align2::LEFT_CENTER, title, font, theme::TEXT);
        } else {
            let top = top.translate(vec2(0.0, -2.0));
            widgets::line(painter, top, Align2::LEFT_BOTTOM, title, font, theme::TEXT);
            let (detail, font) = (&first.detail, theme::font(14.0));
            widgets::line(
                painter,
                bottom,
                Align2::LEFT_TOP,
                detail,
                font,
                theme::NEUTRAL_100,
            );
        }
        let spoken = format!("{}. {}", first.title, first.detail);
        let response = ui.interact(text, ui.scope_id().with("notice"), Sense::hover());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Alert, true, &spoken));
        response.on_hover_text(&spoken);

        if let Some(id) = closed {
            match id {
                Close::News(id) => self.view.news.retain(|news| news.id != id),
                Close::Check => self.check_closed = true,
                Close::PauseKey => self.pause_key_closed = true,
            }
        }
        match asked {
            Some(Asked::Request(request)) => {
                if *request == Request::StopMeasuring {
                    self.proposing.stop();
                }
                self.ask(*request);
            }
            Some(Asked::Check) => {
                self.check_closed = true;
                self.open_check();
            }
            None => {}
        }
    }

    /// With nothing to say, where the sound goes.
    fn quiet(&self, ui: &Ui, rect: Rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, theme::PANEL);
        let stroke = Stroke::new(1.0, theme::NEUTRAL_800);
        painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Inside);
        let mut places: Vec<(String, Vec<String>)> = Vec::new();
        for state in &self.view.state.outputs {
            let mut outputs = self.view.show.outputs.iter();
            let Some(output) = outputs.find(|output| output.id == state.output) else {
                continue;
            };
            let name = if state.assigned {
                output.name.clone()
            } else {
                self.tr.ta("output-unassigned", &[("output", &output.name)])
            };
            let device = self.device_name(&state.device, &state.device_name);
            match places.iter_mut().find(|(known, _)| *known == device) {
                Some((_, names)) => names.push(name),
                None => places.push((device, vec![name])),
            }
        }
        let mut text = self.tr.t("no-notices");
        for (device, names) in places {
            let args = [("outputs", &*names.join(", ")), ("device", &*device)];
            text = format!("{text} · {}", self.tr.ta("outputs-on", &args));
        }
        let inside = rect.shrink2(vec2(15.0, 0.0));
        let left = Align2::LEFT_CENTER;
        widgets::line(
            painter,
            inside,
            left,
            &text,
            theme::font(15.0),
            theme::NEUTRAL_500,
        );
        widgets::say(ui, rect, "notice", &text);
    }

    fn action(&self, ui: &mut Ui, action: &Action, asked: &mut Option<Asked>) {
        match action {
            Action::Skip => {
                let key = self.key_name(&self.view.config.interface.keys.next);
                if ui
                    .button(self.tr.ta("action-skip", &[("key", &key)]))
                    .clicked()
                {
                    let skip = ToEngine::command(Command::StandbyNext, std::time::Instant::now());
                    *asked = Some(Asked::request(Request::Engine(skip)));
                }
            }
            Action::FindFile(cue) => {
                if ui.button(self.tr.t("action-find-file")).clicked() {
                    *asked = Some(Asked::request(Request::PickFileFor(*cue)));
                }
            }
            Action::Check => {
                if ui.button(self.tr.t("action-check")).clicked() {
                    *asked = Some(Asked::Check);
                }
            }
            Action::StopMeasuring => {
                if ui.button(self.tr.t("match-stop")).clicked() {
                    *asked = Some(Asked::request(Request::StopMeasuring));
                }
            }
            Action::Resume => {
                if ui.button(self.tr.t("resume-all")).clicked() {
                    let resume = ToEngine::command(Command::ResumeAll, std::time::Instant::now());
                    *asked = Some(Asked::request(Request::Engine(resume)));
                }
            }
            Action::AcceptTimes => {
                if ui.button(self.tr.t("times-accept")).clicked() {
                    let accept = ToEngine::command(Command::AcceptTimes, std::time::Instant::now());
                    *asked = Some(Asked::request(Request::Engine(accept)));
                }
            }
            Action::Retry => {
                if ui.button(self.tr.t("action-retry")).clicked() {
                    *asked = Some(Asked::request(Request::Retry));
                }
            }
            Action::SaveAs => {
                if !self.keeps_shows && ui.button(self.tr.t("menu-save-as")).clicked() {
                    *asked = Some(Asked::request(Request::SaveShowAs));
                }
            }
            Action::SendElsewhere(lost) => {
                ui.menu_button(self.tr.t("action-send-elsewhere"), |ui| {
                    let others = self.view.devices.iter().filter(|d| {
                        // The one of the system may go through another now (N7).
                        d.device != *lost || d.name.is_empty()
                    });
                    let mut none = true;
                    for device in others {
                        none = false;
                        if ui.button(self.listed_name(device)).clicked() {
                            *asked =
                                Some(Asked::request(Request::Engine(ToEngine::SendElsewhere {
                                    lost: lost.clone(),
                                    to: device.device.clone(),
                                    channels: device.channels,
                                })));
                        }
                    }
                    if none {
                        ui.label(self.tr.t("devices-none"));
                    }
                });
            }
        }
    }
}
