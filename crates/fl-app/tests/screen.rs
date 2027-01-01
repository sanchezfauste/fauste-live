//! The screen, driven as an operator does. A real `Live` answers it.
#![allow(clippy::unwrap_used, clippy::panic, clippy::indexing_slicing)]

use std::sync::Arc;
use std::time::Duration;

use egui::accesskit::Role;
use egui::{Key, Modifiers, PointerButton, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use fl_app::shapes::{Loud, Measure, Shape, Subject, Wanted};
use fl_app::ui::i18n::LOCALES;
use fl_app::ui::screen::{Monitor, Place, Request, Screen};
use fl_app::ui::theme;
use fl_app::ui::view::Link;
use fl_control::Status;
use fl_engine::director::{
    EngineNotice, Looping, OutputState, ScreenState, ShownState, State, TimerState, VoiceState,
};
use fl_engine::listen::{ListenNotice, ListenState};
use fl_engine::whole::Whole;
use fl_link::remote::{Code, RemoteError};
use fl_link::{
    Device, FileInfo, LinkNotice, ProjectionStatus, RemoteStatus, ShowView, ToEngine, ToInterface,
};
use fl_model::{
    Action, Address, Again, AtEnd, AudioCue, Channels, Command, Config, ControlAction, CueId,
    CueKind, Destination, DeviceRef, Duck, Edit, Event, Fault, Fit, GoToCue, GroupCue, Layout,
    Level, Live, Media, Message, MessageCue, Mode, NewCue, NewScene, Notice, OutputId, Patch,
    Picture, Place as FlPlace, Problem, Row, SceneId, ScreenRef, Send, Show, StillCue, StopCue,
    StopTarget, Strip, Then, Trigger, Unsent, VoiceId, Wall,
};
use fl_store::Portable;

struct Stage {
    h: Harness<'static, Screen>,
    live: Live,
    config: Config,
    patch: Patch,
    now: Duration,
    lost: bool,
    delay_ms: Option<u32>,
    looping: Looping,
    repeats: bool,
    /// Where each cue that sounds is.
    position: f64,
    /// Of each output.
    peaks: Vec<f32>,
    tone: Option<OutputId>,
    listening: Option<ListenState>,
    /// All that the screen asked for.
    asked: Vec<Request>,
}

fn device(name: &str) -> DeviceRef {
    DeviceRef {
        backend: "test".into(),
        device: name.into(),
    }
}

/// Two scenes, with two and `more` audio cues.
fn show(more: usize) -> Show {
    let mut show = Show::new("Winter");
    let scene = |number: &str, name: &str| NewScene {
        number: number.into(),
        name: name.into(),
        depth: 0,
    };
    let cue = |show: &mut Show, number: String, name: String| {
        let audio = AudioCue::new(format!("/{name}.wav").into(), show);
        let mut cue = NewCue::new(&name, CueKind::Audio(audio));
        cue.number = number;
        show.push(cue);
    };
    show.insert_scene(usize::MAX, scene("1", "Arrival"));
    cue(&mut show, "1.1".into(), "Overture".into());
    cue(&mut show, "1.2".into(), "Rain".into());
    show.insert_scene(usize::MAX, scene("2", "Storm"));
    for n in 1..=more {
        cue(&mut show, format!("2.{n}"), format!("Thunder{n}"));
    }
    show
}

impl Stage {
    fn new() -> Self {
        Self::with(show(2))
    }

    fn with(show: Show) -> Self {
        Self::on(show, vec2(1200.0, 820.0), false)
    }

    /// A phone, with fingers.
    fn phone(size: egui::Vec2) -> Self {
        Self::on(show(12), size, true)
    }

    fn on(show: Show, size: egui::Vec2, touch: bool) -> Self {
        let mut config = Config::default();
        config.interface.language = "en-US".into();
        let mut screen = Screen::new();
        screen.set_link(Link::Ready);
        screen.touch = touch;
        let h = Harness::builder()
            .with_size(size)
            .with_step_dt(0.1)
            .with_context_setup(move |ctx| {
                theme::apply(ctx);
                if touch {
                    theme::for_fingers(ctx);
                }
            })
            .build_ui_state(|ui, screen: &mut Screen| screen.ui(ui), screen);
        let mut stage = Self {
            h,
            live: Live::new(show, None),
            config,
            patch: Patch::default(),
            now: Duration::ZERO,
            lost: false,
            delay_ms: None,
            looping: Looping::No,
            repeats: false,
            position: 80.0,
            peaks: vec![0.0, 0.0],
            tone: None,
            listening: None,
            asked: Vec::new(),
        };
        for cue in stage.cues() {
            stage
                .live
                .on_event(Event::MediaReady(cue), stage.now, &stage.config);
        }
        stage.send(ToInterface::Config(Box::new(stage.config.clone())));
        let files = stage.cues().into_iter().map(|cue| FileInfo {
            cue,
            secs: Some(200.0),
            channels: Some(2),
            error: None,
            stamp: None,
        });
        stage.send(ToInterface::Files(files.collect()));
        stage.send(ToInterface::Devices(
            ["Desk", "Headphones"]
                .map(|name| Device {
                    device: device(name),
                    name: name.into(),
                    detail: None,
                    channels: 4,
                    default: name == "Desk",
                })
                .to_vec(),
        ));
        stage.tell();
        stage.settle();
        stage
    }

    fn cues(&self) -> Vec<CueId> {
        self.live.show().cues.iter().map(|cue| cue.id).collect()
    }

    fn scene(&self, n: usize) -> SceneId {
        self.live.show().scenes[n].id
    }

    fn names(&self) -> Vec<String> {
        let name = |row: Row<'_>| match row {
            Row::Scene(scene) => scene.name.clone(),
            Row::Cue(cue) => cue.name.clone(),
        };
        self.live.show().rows().map(name).collect()
    }

    fn send(&mut self, message: ToInterface) {
        let now = self.h.ctx.input(|i| i.time);
        self.h.state_mut().receive(message, now);
    }

    fn notice(&mut self, notice: LinkNotice) {
        self.send(ToInterface::Notice(notice));
        self.settle();
    }

    /// Sends the show and the state, as the engine does.
    fn tell(&mut self) {
        let show = Arc::new(self.live.show().clone());
        let state = State {
            standby: self.live.standby(),
            waiting: self.live.waiting(),
            mode: self.live.mode(),
            asked: self.live.asked(),
            listening: self.listening,
            entering: self.live.entering(),
            going: self.live.going(),
            times: self.live.times(),
            times_wait: self.live.times_wait(),
            holding: self.live.holding(),
            screen: {
                let screen = self.live.screen();
                ScreenState {
                    serial: screen.serial,
                    fade_ms: screen.fade_ms,
                    shown: screen.shown.map(|shown| ShownState {
                        cue: shown.cue,
                        video: None,
                    }),
                    next: Vec::new(),
                }
            },
            tone: self.tone,
            media: show
                .all_cues()
                .map(|c| (c.id, self.live.media(c.id)))
                .collect(),
            voices: self
                .live
                .voices()
                .iter()
                .map(|voice| VoiceState {
                    voice: voice.id,
                    cue: voice.cue,
                    position_secs: self.position,
                    stopping: voice.stops_at.is_some(),
                    stop_left: voice.stop_left(self.now),
                    paused: voice.paused,
                    looping: self.looping,
                    repeats: self.repeats,
                    peaks: [0.5, 0.25],
                })
                .collect(),
            timers: self
                .live
                .timers()
                .iter()
                .map(|timer| TimerState {
                    cue: timer.cue,
                    left_secs: timer.left(self.now).as_secs_f64(),
                    paused: timer.paused.is_some(),
                    loading: timer.loading,
                    after: timer.after,
                })
                .collect(),
            stop_all_left: self.live.stop_all_left(self.now),
            outputs: show
                .outputs
                .iter()
                .map(|output| OutputState {
                    output: output.id,
                    device: device("Desk"),
                    device_name: "Desk".into(),
                    assigned: self.patch.route(output.id).is_some(),
                    lost: self.lost,
                    delay_ms: self.delay_ms,
                    peaks: self.peaks.clone(),
                })
                .collect(),
            ..State::default()
        };
        self.send(ToInterface::Show(ShowView {
            id: "test".into(),
            show,
            patch: Arc::new(self.patch.clone()),
            path: None,
        }));
        self.send(ToInterface::State(Arc::new(state)));
    }

    /// Draws, and the engine attends to what the screen asks for.
    fn settle(&mut self) {
        for _ in 0..4 {
            self.h.step();
            let requests = self.h.state_mut().take_requests();
            let mut notices = Vec::new();
            for request in &requests {
                match request {
                    Request::Engine(ToEngine::Command { command, .. }) => {
                        let done = self.live.apply((**command).clone(), self.now, &self.config);
                        notices.extend(done.into_iter().filter_map(|action| match action {
                            Action::Notice(notice) => Some(notice),
                            _ => None,
                        }));
                    }
                    Request::Engine(ToEngine::Tone(output)) => self.tone = *output,
                    Request::Engine(ToEngine::Strip(output, change)) => match change {
                        Strip::Level(level) => self.patch.set_level(*output, *level),
                        Strip::Muted(muted) => self.patch.set_muted(*output, *muted),
                        _ => panic!("{change:?} is of the controllers"),
                    },
                    Request::Engine(ToEngine::SetPatch(patch)) => self.patch = patch.clone(),
                    Request::Engine(ToEngine::SetConfig(config)) => {
                        self.config = Config::clone(config);
                    }
                    _ => {}
                }
            }
            let answered = !requests.is_empty();
            self.asked.extend(requests);
            if answered {
                self.tell();
            }
            for notice in notices {
                let notice = LinkNotice::Engine(EngineNotice::Show(notice));
                self.send(ToInterface::Notice(notice));
            }
        }
    }

    fn commands(&mut self) -> Vec<Command> {
        let asked = std::mem::take(&mut self.asked).into_iter();
        let command = asked.filter_map(|request| match request {
            Request::Engine(ToEngine::Command { command, .. }) => Some(*command),
            _ => None,
        });
        command.collect()
    }

    fn key(&mut self, key: Key) {
        self.h.key_press(key);
        self.settle();
    }

    #[track_caller]
    fn click(&mut self, name: &str) {
        self.h.get_by_label(name).click();
        self.settle();
    }

    /// A click on what may be further down.
    fn reach(&mut self, name: &str) {
        self.see(name);
        self.click(name);
    }

    fn see(&mut self, name: &str) {
        self.h.get_by_label(name).scroll_to_me();
        for _ in 0..8 {
            self.h.step();
        }
    }

    /// Opens the settings on one of their sections.
    fn settings(&mut self, section: &str) {
        self.click("Settings");
        self.h
            .get_by_role_and_label(Role::Button, section)
            .scroll_to_me();
        self.settle();
        self.h.get_by_role_and_label(Role::Button, section).click();
        self.settle();
    }

    fn click_row(&mut self, starts: &str) {
        self.row(starts).click();
        self.settle();
    }

    /// A row of the list, by what it says first.
    fn row(&self, starts: &str) -> egui_kittest::Node<'_> {
        let mut rows = self.h.root().children_recursive().filter(|node| {
            let node = node.accesskit_node();
            node.role() == Role::Row && node.label().is_some_and(|l| l.starts_with(starts))
        });
        rows.next().unwrap_or_else(|| panic!("no row {starts}"))
    }

    fn sees(&self, text: &str) -> bool {
        let mut nodes = self.h.root().children_recursive();
        nodes.any(|node| {
            let node = node.accesskit_node();
            let says = |said: Option<String>| said.is_some_and(|said| said.contains(text));
            says(node.label()) || says(node.value())
        })
    }

    fn field(&self, name: &'static str) -> egui_kittest::Node<'_> {
        let role = match name {
            "Notes" | "What it says" => Role::MultilineTextInput,
            _ => Role::TextInput,
        };
        self.h.get_by_role_and_label(role, name)
    }
}

const GO: Command = Command::Go { repeat: false };

#[test]
fn u1_the_keys_of_the_show() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.key(Key::ArrowDown);
    s.key(Key::ArrowUp);
    s.key(Key::Escape);
    let expected = [
        GO,
        Command::StandbyNext,
        Command::StandbyPrevious,
        Command::FadeStopAll,
    ];
    assert_eq!(s.commands(), expected);
}

#[test]
fn u1_a_key_held_down_is_not_another_press() {
    let mut s = Stage::new();
    s.h.key_down(Key::Space);
    s.h.key_down(Key::Space);
    s.h.key_down(Key::Escape);
    s.h.key_down(Key::Escape);
    s.settle();
    let held = Command::Go { repeat: true };
    assert_eq!(s.commands(), [GO, held, Command::FadeStopAll]);
}

#[test]
fn u1_keys_with_ctrl_are_not_of_the_show() {
    let mut s = Stage::new();
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::Space);
    s.settle();
    assert_eq!(s.commands(), []);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    s.settle();
    assert_eq!(s.commands(), [Command::Undo]);
}

#[test]
fn u1_while_typing_the_keys_are_text_and_escape_leaves_the_field() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.field("Notes").click();
    s.settle();
    s.commands();
    s.key(Key::Space);
    s.key(Key::ArrowDown);
    s.key(Key::Escape);
    assert_eq!(s.commands(), [], "only the field sees them");
    s.key(Key::Escape);
    s.key(Key::Space);
    assert_eq!(s.commands(), [Command::FadeStopAll, GO]);
}

#[test]
fn u1_space_never_presses_the_button_that_has_the_focus() {
    let mut s = Stage::new();
    s.h.get_by_label("STOP NOW").focus();
    s.settle();
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO]);
    // Enter does, for who works with the keyboard alone.
    s.h.get_by_label("STOP NOW").focus();
    s.settle();
    s.key(Key::Enter);
    assert_eq!(s.commands(), [Command::Panic]);
}

#[test]
fn u1_the_keys_can_be_changed_and_none_does_two_things() {
    let mut s = Stage::new();
    s.settings("Keys");
    s.click("GO: Space");
    s.commands();
    s.key(Key::Escape);
    assert_eq!(s.commands(), [], "it is being chosen");
    let keys = &s.config.interface.keys;
    assert_eq!((keys.go.as_str(), keys.stop.as_str()), ("Escape", "Space"));
    s.key(Key::Escape);
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO, Command::FadeStopAll]);
}

#[test]
fn u1_a_key_is_chosen_only_while_the_settings_are_seen() {
    let mut s = Stage::new();
    s.settings("Keys");
    s.click("GO: Space");
    s.send(ToInterface::ConfirmClose);
    s.settle();
    s.commands();
    s.key(Key::Escape);
    assert_eq!(s.commands(), [Command::FadeStopAll]);
    assert_eq!(s.config.interface.keys.go, "Space");
}

#[test]
fn r62_a_controller_is_taught_and_forgotten() {
    let mut s = Stage::new();
    s.settings("Control from outside");
    assert!(!s.config.control.midi, "it is off");
    s.reach("Listen to MIDI controllers: pedals, pads, keyboards");
    assert!(s.config.control.midi);
    assert!(s.sees("No MIDI input is connected"));
    s.send(ToInterface::Control(Status {
        inputs: vec!["Pedal".into()],
        osc_error: None,
    }));
    s.settle();
    assert!(s.sees("Listening to Pedal"));
    s.reach("GO: Nothing");
    let learn = |on| Request::Engine(ToEngine::Learn(on));
    assert_eq!(s.asked.last(), Some(&learn(true)));
    // The keys are for the show.
    s.commands();
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO]);
    let trigger = Trigger::Controller {
        channel: 0,
        controller: 64,
    };
    s.send(ToInterface::Learnt(trigger));
    s.settle();
    let control = |s: &Stage| s.config.control.trigger_of(ControlAction::Go);
    assert_eq!(control(&s), Some(trigger));
    assert!(s.sees("GO: Controller 64, channel 1"));
    // The same one for another action leaves this one.
    s.reach("STOP NOW: Nothing");
    s.send(ToInterface::Learnt(trigger));
    s.settle();
    assert_eq!(control(&s), None);
    s.reach("Forget the control of STOP NOW");
    assert!(s.config.control.bindings.is_empty());
}

#[test]
fn r62_what_nobody_presses_is_no_longer_waited_for() {
    let mut s = Stage::new();
    s.config.control.midi = true;
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    s.settings("Control from outside");
    let learn = |on| Request::Engine(ToEngine::Learn(on));
    // Another page.
    s.reach("GO: Nothing");
    s.click("Close the window");
    assert_eq!(s.asked.last(), Some(&learn(false)));
    s.settings("Control from outside");
    // Time.
    s.reach("GO: Nothing");
    assert_eq!(s.asked.last(), Some(&learn(true)));
    for _ in 0..260 {
        s.h.step();
    }
    s.settle();
    assert_eq!(s.asked.last(), Some(&learn(false)));
    assert!(s.sees("GO: Nothing"));
}

#[test]
fn r62_an_engine_that_goes_does_not_wait_for_the_press_any_more() {
    let mut s = Stage::new();
    s.config.control.midi = true;
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    s.settings("Control from outside");
    s.reach("GO: Nothing");
    assert!(s.sees("Press it on the controller…"));
    s.h.state_mut().set_link(Link::Lost);
    s.settle();
    s.h.state_mut().set_link(Link::Ready);
    s.settle();
    // The new engine would fire it: the window must not say that it waits.
    assert!(!s.sees("Press it on the controller…"));
}

#[test]
fn r65_a_controller_that_goes_is_told() {
    let mut s = Stage::new();
    let input = |lost| LinkNotice::Input {
        name: "Pedal".into(),
        lost,
    };
    s.notice(input(true));
    assert!(s.sees("The controller Pedal is disconnected"));
    let mut s = Stage::new();
    s.notice(input(false));
    assert!(s.sees("The controller Pedal is connected again"));
    let mut s = Stage::new();
    s.notice(LinkNotice::OscRefused("busy".into()));
    assert!(s.sees("OSC cannot be heard"));
}

#[test]
fn delete_removes_only_what_is_seen() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.click("Settings");
    s.commands();
    s.key(Key::Delete);
    assert_eq!(s.commands(), []);
    s.click("Close the window");
    s.key(Key::Delete);
    assert!(matches!(
        s.commands()[..],
        [Command::Edit(Edit::RemoveCue(_))]
    ));
}

#[test]
fn p5_what_is_being_typed_is_kept_when_the_window_closes() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.field("Notes").click();
    s.settle();
    s.field("Notes").type_text("softly");
    s.settle();
    s.commands();
    s.h.state_mut().finish();
    s.settle();
    assert_eq!(s.commands().len(), 1);
    assert_eq!(s.live.show().cues[1].notes, "softly");
}

#[test]
fn u3_go_and_the_stops_are_there_in_every_page() {
    let mut s = Stage::new();
    for page in ["Settings", "Outputs"] {
        s.click(page);
        s.commands();
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        s.key(Key::Space);
        s.h.get_by_label("Fade and stop all").click();
        s.settle();
        assert_eq!(s.commands(), [GO, GO, Command::FadeStopAll], "{page}");
    }
}

#[test]
fn u3_no_menu_covers_the_controls() {
    let mut s = Stage::new();
    s.h.set_size(vec2(960.0, 620.0));
    s.settle();
    for (menu, item) in [("Show: Winter", "About Fauste Live"), ("Add", "Scene")] {
        s.click(menu);
        let item = s.h.get_by_label(item).rect();
        for name in ["GO", "Fade and stop all", "STOP NOW"] {
            let control = s.h.get_by_label(name).rect();
            assert!(
                item.right() + 8.0 < control.left() || control.right() < item.left(),
                "{menu}: {name}"
            );
        }
        s.key(Key::Escape);
        assert_eq!(s.commands(), [], "Escape closes the menu first");
    }
}

#[test]
fn a_control_of_the_show_acts_when_the_button_goes_down_and_once() {
    let mut s = Stage::new();
    let at = s.h.get_by_label("GO").rect().center();
    let button = |pressed| egui::Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    s.h.hover_at(at);
    s.settle();
    s.h.event(button(true));
    s.settle();
    assert_eq!(s.commands(), [GO]);
    s.h.event(button(false));
    s.settle();
    assert_eq!(s.commands(), []);
    // Assistive technology has no pointer.
    s.h.get_by_label("GO").click();
    s.settle();
    assert_eq!(s.commands(), [GO]);
}

#[test]
fn u2_what_is_typed_goes_to_the_show_when_the_field_is_left() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.field("Name").click();
    s.settle();
    s.field("Name").type_text("y night");
    s.settle();
    assert_eq!(s.names()[2], "Rain", "not at each letter");
    // Another row takes its place at the same time.
    s.click_row("1.1 Overture");
    assert_eq!(s.names()[2], "Rainy night");
    s.key(Key::Escape);
}

#[test]
fn u2_a_cue_that_is_gone_or_was_changed_is_not_written_back() {
    let mut s = Stage::new();
    let cue = s.cues()[1];
    s.click_row("1.2 Rain");
    s.field("Name").click();
    s.settle();
    s.field("Name").type_text("y");
    s.settle();
    let mut other = s.live.show().cue(cue).unwrap().clone();
    other.name = "Hail".into();
    let (now, config) = (s.now, s.config.clone());
    s.live
        .apply(Command::Edit(Edit::UpdateCue(other)), now, &config);
    s.tell();
    s.settle();
    s.click_row("1.1 Overture");
    assert_eq!(s.names()[2], "Hail");

    s.click_row("1.2 Hail");
    s.field("Name").click();
    s.settle();
    s.field("Name").type_text("storm");
    s.settle();
    s.live
        .apply(Command::Edit(Edit::RemoveCue(cue)), now, &config);
    s.tell();
    s.settle();
    assert_eq!(s.live.show().cues.len(), 3);
    assert!(s.h.query_by_label("Name").is_none(), "its details close");
}

#[test]
fn u5_every_control_has_a_name() {
    let mut s = Stage::new();
    s.lost = true;
    s.tell();
    s.click_row("1.2 Rain");
    let check = |s: &Stage, place: &str| {
        let roles = [
            Role::Button,
            Role::CheckBox,
            Role::ComboBox,
            Role::RadioButton,
            Role::Row,
            Role::Slider,
            Role::SpinButton,
            Role::TextInput,
            Role::MultilineTextInput,
        ];
        let mut controls = 0;
        for node in s.h.root().children_recursive() {
            let node = node.accesskit_node();
            if roles.contains(&node.role()) {
                controls += 1;
                let name = node.label().unwrap_or_default();
                let named = name.chars().any(char::is_alphanumeric);
                assert!(named, "{place}: {:?} {name:?}", node.role());
            }
        }
        assert!(controls > 8, "{place}: {controls}");
    };
    check(&s, "list");
    s.click_row("1 Arrival");
    check(&s, "scene");
    for page in [
        "Outputs",
        "General",
        "GO and times",
        "Sound",
        "Meters and warnings",
        "Trimming and matching",
        "Projection",
        "Keys",
        "Control from outside",
        "Control from another device",
        "Files",
    ] {
        s.h.get_by_role_and_label(Role::Button, page).scroll_to_me();
        s.settle();
        s.h.get_by_role_and_label(Role::Button, page).click();
        s.settle();
        check(&s, page);
    }
}

#[test]
fn u6_a_notice_moves_nothing() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    let places = |s: &Stage| {
        [
            "GO",
            "Fade and stop all",
            "STOP NOW",
            "Add",
            "Put on standby",
        ]
        .map(|name| s.h.get_by_label(name).rect())
        .into_iter()
        .chain([s.row("1.2 Rain").rect()])
        .collect::<Vec<_>>()
    };
    let before = places(&s);
    s.lost = true;
    s.tell();
    s.notice(LinkNotice::Repaired(vec!["a value".into()]));
    s.notice(LinkNotice::StillSounding);
    assert!(s.sees("“Desk” is not there"), "the gravest one");
    assert!(s.sees("2 more notices"));
    assert_eq!(places(&s), before);
    s.click("2 more notices");
    assert!(s.sees("Stop the sound to open another show"));
}

#[test]
fn u6_an_answer_goes_away_by_itself_and_the_rest_can_be_closed() {
    let mut s = Stage::new();
    s.notice(LinkNotice::Engine(EngineNotice::Show(Notice::EndOfList)));
    s.notice(LinkNotice::FromBackup(1));
    assert!(s.sees("an earlier version was opened"));
    s.click("Close the notice");
    assert!(s.sees("The list has ended"));
    for _ in 0..40 {
        s.h.input_mut().predicted_dt = 0.2;
        s.h.input_mut().time = Some(s.h.ctx.input(|i| i.time) + 0.2);
        s.h.step();
    }
    assert_eq!(s.h.query_all_by_role(Role::Alert).count(), 0);
}

/// The rectangles of a colour that are painted inside `place`.
fn filled(s: &Stage, place: egui::Rect, colour: egui::Color32) -> Vec<egui::Rect> {
    fn look(shape: &egui::Shape, colour: egui::Color32, found: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|one| look(one, colour, found)),
            egui::Shape::Rect(rect) if rect.fill == colour => found.push(rect.rect),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for shape in &s.h.output().shapes {
        look(&shape.shape, colour, &mut found);
    }
    found.retain(|rect| place.expand(1.0).contains_rect(*rect));
    found
}

#[test]
fn u61_a_fade_sweeps_the_button_that_began_it() {
    let band = egui::Color32::from_rgb(0xfc, 0xd1, 0x76).gamma_multiply(0.35);
    let mut s = Stage::new();
    s.key(Key::Space);
    s.commands();
    let all = s.place("Fade and stop all");
    let fade = Duration::from_millis(s.config.stop.fade_ms.into());
    assert_eq!(filled(&s, all, band), []);

    s.live
        .apply(Command::StopCue(s.cues()[0]), s.now, &s.config);
    s.now += fade / 4;
    s.tell();
    s.settle();
    let one = s.place("Cut 1.1 Overture");
    let [left] = filled(&s, one, band)[..] else {
        panic!("one band");
    };
    assert!((left.width() / one.width() - 0.75).abs() < 0.02, "{left}");
    assert_eq!(left.right(), one.right(), "its edge goes to the right");
    assert_eq!(filled(&s, all, band), [], "it began no fade");

    s.live.apply(Command::FadeStopAll, s.now, &s.config);
    s.now += fade / 2;
    s.tell();
    s.settle();
    let [left] = filled(&s, all, band)[..] else {
        panic!("one band");
    };
    assert!((left.width() / all.width() - 0.5).abs() < 0.02, "{left}");
}

#[test]
fn u61_what_is_paused_blinks() {
    let lit = egui::Color32::from_rgb(0x43, 0x2f, 0x07);
    let mut s = Stage::new();
    s.key(Key::Space);
    s.live.apply(Command::PauseAll, s.now, &s.config);
    s.tell();
    s.settle();
    // The highest one is the control, and the other is in the notice.
    let all = s.h.get_all_by_label("Resume").map(|one| one.rect());
    let control = all.reduce(|a, b| if a.top() < b.top() { a } else { b });
    let places = [control.unwrap(), s.place("Resume 1.1 Overture")];
    for place in places {
        let mut seen = Vec::new();
        for _ in 0..8 {
            seen.push(!filled(&s, place, lit).is_empty());
            s.h.input_mut().time = Some(s.h.ctx.input(|i| i.time) + 0.25);
            s.h.step();
        }
        assert!(seen.contains(&true) && seen.contains(&false), "{seen:?}");
    }
}

#[test]
fn u62_a_phone_shows_of_what_sounds_the_same_as_a_computer() {
    // A tablet has the columns and the strip of a computer.
    for size in SCREENS.into_iter().filter(|size| *size != TABLET) {
        let mut s = Stage::on(show(12), size, true);
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        s.peaks = vec![0.5, 0.3];
        s.position = 80.0;
        s.tell();
        s.settle();
        // In its row, what is left, in a box that fills.
        let row = s.row("1.1 Overture").rect();
        let shapes = &s.h.output().shapes;
        let times = shapes
            .iter()
            .filter_map(|one| painted(&one.shape, "-02:00"));
        let times: Vec<_> = times.collect();
        assert!(times.iter().any(|time| row.contains_rect(*time)), "{size}");
        assert_eq!(times.len(), 2, "and with what sounds, on {size}");
        // Its card has all that the column of a computer has.
        let played = shapes
            .iter()
            .any(|one| painted(&one.shape, "01:20 / 03:20").is_some());
        assert!(played, "what it played on {size}");
        for name in [
            "Position of 1.1 Overture",
            "Pause 1.1 Overture",
            "Stop 1.1 Overture",
        ] {
            let place = s.place(name);
            assert!(place.height() >= 30.0, "{name} on {size}: {place}");
        }
        assert_eq!(s.outside("sounding"), Vec::<String>::new());
    }
}

#[test]
fn u62_two_that_sound_are_seen_whole_and_none_moves() {
    for size in SCREENS {
        let mut s = Stage::on(show(12), size, true);
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        let alone = s.place("Stop 1.1 Overture");
        s.now += Duration::from_secs(1);
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        assert_eq!(s.live.voices().len(), 2);
        assert_eq!(s.place("Stop 1.1 Overture"), alone, "on {size}");
        let go = s.place("GO");
        for who in ["1.1 Overture", "1.2 Rain"] {
            for what in ["Stop", "Pause"] {
                let button = s.place(&format!("{what} {who}"));
                assert!(
                    button.width() >= 39.5 && button.height() >= 39.5,
                    "{button}"
                );
                if size != SIDEWAYS {
                    assert!(button.bottom() <= go.top(), "{what} {who} on {size}");
                }
            }
        }
        let [one, two] = ["1.1 Overture", "1.2 Rain"].map(|who| s.place(&format!("Stop {who}")));
        assert!(one.bottom() < two.top(), "one under the other");
        // Nothing is hidden by the end of the list of what sounds.
        let mut ends =
            s.h.output().shapes.iter().filter_map(|shape| {
                painted(&shape.shape, "1.2").map(|text| (text, shape.clip_rect))
            });
        assert!(ends.any(|(text, clip)| text.top() > alone.top() && clip.bottom() >= two.bottom() - 1.0), "{size}");
    }
}

#[test]
fn u62_over_what_is_open_on_a_phone_the_time_goes_on() {
    let mut s = Stage::phone(UPRIGHT);
    s.h.get_by_role_and_label(Role::Button, "GO").click();
    s.settle();
    s.position = 80.0;
    s.tell();
    s.choose_in("Menu", "Mixer");
    let shapes = &s.h.output().shapes;
    assert!(
        shapes
            .iter()
            .any(|one| painted(&one.shape, "-02:00").is_some())
    );
}

#[test]
fn u18_a_button_has_all_that_can_be_done_with_the_row() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.click_row("1.1");
        let before = s.live.show().cues.len();
        s.choose_in("More actions", "Duplicate");
        assert_eq!(s.live.show().cues.len(), before + 1, "{size}");
    }
}

#[test]
fn u60_what_comes_after_the_standby_is_seen() {
    for (size, touch) in [
        (vec2(1440.0, 860.0), false),
        (UPRIGHT, true),
        (SIDEWAYS, true),
    ] {
        let mut s = Stage::on(show(60), size, touch);
        let standby = |s: &Stage| {
            let name = s.live.show().cue(s.live.standby().unwrap()).unwrap();
            s.row(&format!("{} {}", name.number, name.name)).rect()
        };
        let first = standby(&s);
        let mut moves = 0;
        let mut before = first.top();
        for _ in 0..30 {
            s.live.apply(Command::StandbyNext, s.now, &s.config);
            s.tell();
            s.settle();
            let now = standby(&s);
            // Only the rows that are seen are there.
            let nodes = s.h.root().children_recursive();
            let rows = nodes.filter(|node| node.accesskit_node().role() == Role::Row);
            let after = rows.filter(|row| row.rect().top() > now.top()).count();
            let least = if size == SIDEWAYS { 1 } else { 3 };
            assert!(after >= least, "{after} after it on {size}");
            moves += usize::from(now.top() < before);
            before = now.top();
        }
        // It goes by stretches, and not at each GO, where there is room.
        if size != SIDEWAYS {
            assert!((1..20).contains(&moves), "{moves} on {size}");
        }
        // One that is only selected does not move the list.
        let at = standby(&s).top();
        s.row("2.30 ").click();
        s.settle();
        assert_eq!(standby(&s).top(), at);
    }
}

#[test]
fn u6_without_notices_their_room_is_of_the_list() {
    let wide = [vec2(1440.0, 860.0), vec2(1200.0, 820.0)];
    let sizes = wide.map(|size| (size, false)).into_iter();
    for (size, touch) in sizes.chain(SCREENS.map(|size| (size, true))) {
        let mut s = Stage::on(show(40), size, touch);
        let rows = |s: &Stage| {
            let nodes = s.h.root().children_recursive();
            let rows = nodes.filter(|node| node.accesskit_node().role() == Role::Row);
            rows.map(|node| node.rect()).collect::<Vec<_>>()
        };
        let quiet = rows(&s);
        // Nothing is between the controls and the list.
        let top = quiet[0].top();
        let above = match size {
            _ if size == SIDEWAYS => 48.0,
            _ if touch => 48.0 + 78.0,
            _ => 38.0 + 176.0,
        };
        assert!(top <= above + 48.0, "{top} on {size}");
        s.lost = true;
        s.tell();
        s.settle();
        let alert = s.h.get_by_role(Role::Alert).rect();
        let screen = s.h.ctx.content_rect();
        assert!(screen.contains_rect(alert), "{alert} on {size}");
        // It takes the end of the list, and no row moves.
        let loud = rows(&s);
        assert!(loud.len() < quiet.len(), "{size}");
        assert_eq!(quiet[..loud.len()], loud[..], "{size}");
        // The end of the list may cut the last ones.
        let under = loud.iter().filter(|row| row.intersects(alert)).count();
        assert!(under <= 2, "{under} under {alert} on {size}");
    }
}

#[test]
fn u6_a_notice_moves_no_button_of_the_panel() {
    for (size, touch) in [(vec2(1440.0, 860.0), false), (UPRIGHT, true), (SMALL, true)] {
        let mut s = Stage::on(show(2), size, touch);
        for n in 0..14 {
            let wait = CueKind::Wait(fl_model::WaitCue { duration_ms: 1000 });
            let add = Edit::AddButton {
                index: n,
                cue: NewCue::new(&format!("Door{n}"), wait),
                page: String::new(),
            };
            s.live.apply(Command::Edit(add), s.now, &s.config);
        }
        s.tell();
        s.settle();
        if touch {
            s.click("Show or hide the panel");
        }
        let places = |s: &Stage| {
            let all = s.h.get_all_by_label_contains("Fire Door");
            all.map(|node| node.rect()).collect::<Vec<_>>()
        };
        let before = places(&s);
        assert_eq!(before.len(), 14);
        s.lost = true;
        s.tell();
        s.settle();
        assert_eq!(places(&s), before, "{size}");
    }
}

#[test]
fn u7_a_folded_scene_says_what_it_hides() {
    let mut s = Stage::new();
    s.key(Key::Space);
    // Its first cue sounds and the second one is on standby.
    let row = s.row("1 Arrival").rect();
    let sign = pos2(row.left() + 87.0, row.center().y);
    s.h.hover_at(sign);
    s.h.event(egui::Event::PointerButton {
        pos: sign,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    s.h.event(egui::Event::PointerButton {
        pos: sign,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    s.settle();
    let says = s.row("1 Arrival").accesskit_node().label().unwrap();
    assert_eq!(says, "1 Arrival, scene, 2 cues, on standby, sounding");
    assert!(!s.sees("1.2 Rain, audio"));
    // It changes nothing that GO does.
    s.commands();
    s.now += Duration::from_secs(1);
    s.key(Key::Space);
    assert_eq!(s.live.voices().len(), 2);
}

#[test]
fn u8_go_with_a_broken_cue_says_why_and_how_to_go_on() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    assert!(!s.h.state().view.go_is_off());
    let config = s.config.clone();
    s.live.on_event(Event::MediaBroken(cue), s.now, &config);
    s.send(ToInterface::Files(vec![FileInfo {
        cue,
        secs: None,
        channels: None,
        error: Some("the file is missing".into()),
        stamp: None,
    }]));
    s.tell();
    s.settle();
    assert!(s.h.state().view.go_is_off());
    assert!(s.sees("Cue 1.1 cannot sound"));
    assert!(s.sees("the file is missing"));
    s.key(Key::Space);
    assert_eq!(s.live.standby(), Some(cue), "R7");
    s.click("Go to the next one  ↓");
    assert_eq!(s.live.standby(), Some(s.cues()[1]));
}

#[test]
fn r5_a_go_that_is_ignored_is_seen_in_its_button() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.key(Key::Space);
    assert_eq!(s.live.voices().len(), 1);
    assert!(s.h.state().view.too_soon.is_some());
}

#[test]
fn r6_two_clicks_put_a_cue_on_standby() {
    let mut s = Stage::new();
    // At the right, where the details will open.
    let at = s.row("2.2 Thunder2").rect().right_center() - vec2(40.0, 0.0);
    s.h.hover_at(at);
    for pressed in [true, false, true, false] {
        s.h.event(egui::Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        s.h.step();
    }
    s.settle();
    assert_eq!(s.live.standby(), Some(s.cues()[3]));
    assert!(s.live.voices().is_empty());
}

#[test]
fn r15_a_sounding_cue_offers_no_way_to_delete_it() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.click_row("1.1 Overture");
    let disabled = |name| s.h.get_by_label(name).accesskit_node().is_disabled();
    assert!(disabled("Delete"));
    assert!(disabled("Change the file…"));
}

#[test]
fn n7_the_operator_may_accept_what_the_system_chose() {
    let mut s = Stage::new();
    let mut system = s.h.state().view.devices.clone();
    system.iter_mut().find(|d| d.name == "Desk").unwrap().name = String::new();
    let devices = ToInterface::Devices(system);
    s.h.state_mut().receive(devices, 0.0);
    s.lost = true;
    s.tell();
    s.settle();
    s.click("Send to another output");
    s.click("Output of the system");
    let sent = ToEngine::SendElsewhere {
        lost: device("Desk"),
        to: device("Desk"),
        channels: 2,
    };
    let asked = s.asked.iter().any(|asked| {
        matches!((asked, &sent), (
            Request::Engine(ToEngine::SendElsewhere { lost, to, .. }),
            ToEngine::SendElsewhere { lost: l, to: t, .. },
        ) if lost == l && to == t)
    });
    assert!(asked);
}

#[test]
fn r25_the_outputs_of_a_lost_device_are_sent_to_another() {
    let mut s = Stage::new();
    s.lost = true;
    s.tell();
    s.settle();
    s.click("Send to another output");
    assert!(
        s.h.query_by_label("Desk").is_none(),
        "the lost one is not offered"
    );
    s.click("Headphones");
    let sent = ToEngine::SendElsewhere {
        lost: device("Desk"),
        to: device("Headphones"),
        channels: 4,
    };
    assert!(s.asked.contains(&Request::Engine(sent)));
}

#[test]
fn r29_files_go_after_what_is_selected_with_the_next_numbers() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.h.state_mut().add_files(
        vec!["/x/Wind.wav".into(), "/x/Bell.wav".into()],
        Place::List,
    );
    s.settle();
    let rows = ["Arrival", "Overture", "Rain", "Wind", "Bell", "Storm"];
    assert_eq!(s.names()[..6], rows);
    let numbers: Vec<_> = s
        .live
        .show()
        .cues
        .iter()
        .map(|c| c.number.clone())
        .collect();
    assert_eq!(numbers[..4], ["1.1", "1.2", "1.3", "1.4"]);
}

#[test]
fn a_scene_is_added_after_the_whole_of_the_one_before() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    s.click("Add");
    s.click("Scene");
    let rows = ["Arrival", "Overture", "Rain", "New scene", "Storm"];
    assert_eq!(s.names()[..5], rows);
}

#[test]
fn each_sounding_cue_has_its_meter() {
    let mut s = Stage::new();
    s.key(Key::Space);
    let meter = "1.1 Overture: -6 dB";
    assert_eq!(s.h.get_by_label(meter).accesskit_node().role(), Role::Meter);
    s.key(Key::Escape);
    s.key(Key::Escape);
    assert!(!s.sees(meter));
}

#[test]
fn r31_a_sounding_cue_stops_and_then_is_cut() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.commands();
    let cue = s.cues()[0];
    s.click("Stop 1.1 Overture");
    s.click("Cut 1.1 Overture");
    let stop = Command::StopCue(cue);
    assert_eq!(s.commands(), [stop.clone(), stop]);
    s.live
        .on_event(Event::VoiceEnded(VoiceId(1)), s.now, &Config::default());
}

#[test]
fn a_row_is_moved_with_the_mouse_and_a_scene_with_all_it_holds() {
    let mut s = Stage::new();
    let drag = |s: &mut Stage, row: &str, to: egui::Pos2| {
        let from = s.row(row).rect().center();
        s.h.drag_at(from);
        s.h.step();
        s.h.hover_at(from + vec2(0.0, 12.0));
        s.h.step();
        s.h.hover_at(to);
        s.h.step();
        s.h.drop_at(to);
        s.settle();
    };
    let top = s.row("1.1 Overture").rect().center_top();
    drag(&mut s, "1.2 Rain", top);
    assert_eq!(s.names()[..3], ["Arrival", "Rain", "Overture"]);
    let top = s.row("1 Arrival").rect().center_top();
    drag(&mut s, "2 Storm", top);
    let rows = [
        "Storm", "Thunder1", "Thunder2", "Arrival", "Rain", "Overture",
    ];
    assert_eq!(s.names(), rows);
}

#[test]
fn rows_move_one_place_with_the_buttons() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    s.click("Move down");
    assert_eq!(s.names()[..3], ["Arrival", "Rain", "Overture"]);
    s.click("Move up");
    s.click("Move up");
    assert_eq!(s.names()[..3], ["Overture", "Arrival", "Rain"]);
    let scene = s.scene(1);
    s.click_row("2 Storm");
    s.click("Move up");
    assert_eq!(s.names()[..3], ["Overture", "Storm", "Thunder1"]);
    s.click("Move down");
    assert_eq!(s.scene(1), scene);
}

#[test]
fn only_the_rows_that_are_seen_are_drawn() {
    let mut s = Stage::with(show(1000));
    let rows = |s: &Stage| {
        let nodes = s.h.root().children_recursive();
        nodes
            .filter(|n| n.accesskit_node().role() == Role::Row)
            .count()
    };
    assert!(rows(&s) < 40, "{}", rows(&s));
    // The standby cue is always brought into view.
    let far = s.cues()[700];
    let config = s.config.clone();
    s.live.apply(Command::Standby(far), s.now, &config);
    s.tell();
    s.settle();
    assert!(s.sees("Thunder699, audio"));
    assert!(rows(&s) < 40);
}

#[test]
fn p5_closing_while_it_sounds_asks_without_covering_the_controls() {
    let mut s = Stage::new();
    s.send(ToInterface::ConfirmClose);
    s.settle();
    s.click("Cancel");
    assert!(s.sees("1.1 Overture"));
    s.send(ToInterface::ConfirmClose);
    s.settle();
    s.h.get_by_label("GO");
    s.click("Stop and close");
    let close = Request::Engine(ToEngine::Close { stop: true });
    assert!(s.asked.contains(&close));
}

#[test]
fn p6_without_an_engine_the_show_is_seen_and_nothing_sounds() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.h.state_mut().set_link(Link::Lost);
    s.h.run_steps(2);
    assert!(s.sees("The sound engine ended"));
    assert!(s.sees("NOTHING IS SOUNDING"));
    assert!(s.sees("1.2 Rain"));
    assert!(s.h.state().view.go_is_off());
    // The next one is there at once: what happened is told until it is read.
    s.h.state_mut().set_link(Link::Ready);
    s.settle();
    assert!(s.sees("The sound engine ended and another one started"));
    s.click("Close the notice");
    assert!(!s.sees("The sound engine ended"));
}

#[test]
fn a_change_that_the_engine_refuses_is_undone_on_the_screen() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    s.h.state_mut().set_file(cue, "/other.wav".into());
    let file = |s: &Stage| s.h.state().view.show.cue(cue).unwrap().file().cloned();
    assert_eq!(file(&s), Some("/other.wav".into()));
    s.h.state_mut().take_requests();
    s.send(ToInterface::Notice(LinkNotice::Engine(EngineNotice::Show(
        Notice::CueSounding(cue),
    ))));
    assert_eq!(file(&s), Some("/Overture.wav".into()));
}

/// What `Outputs` says of the delay, and in which colour, is for the eyes: the
/// sign goes with the text.
#[test]
fn l3_the_delay_of_a_device_is_told_and_warned_of() {
    let says = |delay_ms, limit| {
        let mut s = Stage::new();
        s.delay_ms = delay_ms;
        s.config.output.warn_delay_ms = limit;
        s.send(ToInterface::Config(Box::new(s.config.clone())));
        s.tell();
        s.click("Outputs");
        let mut all = s.h.root().children_recursive();
        all.find_map(|node| {
            let text = node.accesskit_node().value()?;
            text.contains("to each GO").then_some(text)
        })
    };
    assert_eq!(says(None, 30), None);
    let good = says(Some(12), 30).unwrap();
    assert!(good.starts_with("The device adds about 12 ms"), "{good}");
    let much = says(Some(65), 30).unwrap();
    assert!(much.contains("65 ms") && much.contains("direct"), "{much}");
    assert!(!says(Some(65), 0).unwrap().contains("direct"));
}

#[test]
fn an_output_goes_to_the_channels_that_are_chosen() {
    let mut s = Stage::new();
    s.click("Outputs");
    s.click("Device: Not assigned: device of the system");
    s.click("Headphones");
    let output = s.live.show().outputs[0].id;
    let route = s.patch.route(output).unwrap().clone();
    assert_eq!(
        (route.device, route.channels),
        (device("Headphones"), vec![0, 1])
    );
    s.click("Right: 2");
    s.click("4");
    assert_eq!(s.patch.route(output).unwrap().channels, [0, 3]);
}

#[test]
fn the_media_of_a_cue_is_not_asked_of_the_disk() {
    // U4: a show whose files are not there is drawn all the same.
    let s = Stage::new();
    assert_eq!(s.live.media(s.cues()[0]), Media::Ready);
    assert!(s.sees("1.1 Overture, audio, 03:20, Main, on standby"));
}

impl Stage {
    /// Presses the mouse at `from` and lets it go at `to`.
    fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) {
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for event in [
            egui::Event::PointerMoved(from),
            button(from, true),
            egui::Event::PointerMoved(to),
            button(to, false),
        ] {
            self.h.event(event);
            self.h.step();
        }
        self.settle();
    }

    fn double_click(&mut self, at: egui::Pos2) {
        self.h.event(egui::Event::PointerMoved(at));
        self.h.step();
        for _ in 0..2 {
            let button = |pressed| egui::Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            };
            // In one frame, so that the two are near in time.
            let events = &mut self.h.input_mut().events;
            events.extend([button(true), button(false)]);
            self.h.step();
        }
        self.settle();
    }

    fn place(&self, name: &str) -> egui::Rect {
        self.h.get_by_label(name).rect()
    }
}

#[test]
fn u11_the_mode_is_always_there_and_moves_nothing() {
    let mut s = Stage::new();
    let places = |s: &Stage| {
        ["GO", "STOP NOW", "Settings", "Rehearsal mode", "Show mode"].map(|name| s.place(name))
    };
    let before = places(&s);
    let row = s.row("1.1").rect();
    s.click("Show mode");
    assert_eq!(s.commands(), [Command::SetMode(Mode::Show)]);
    assert_eq!(places(&s), before);
    assert_eq!(s.row("1.1").rect(), row);
    s.click("Settings");
    s.click("Rehearsal mode");
    assert_eq!(s.commands(), [Command::SetMode(Mode::Rehearsal)]);
}

#[test]
fn u12_a_cue_is_played_from_its_details_and_the_standby_stays() {
    let mut s = Stage::new();
    assert!(!s.sees("Play 1.2 Rain"), "a row has no button");
    s.open_details("1.2 Rain");
    s.click("Play 1.2 Rain");
    assert_eq!(s.commands(), [Command::Play(s.cues()[1])]);
    assert_eq!(s.live.standby(), Some(s.cues()[0]));
    // Now it is the button that stops it.
    assert!(!s.sees("Play 1.2 Rain"));
    s.now += Duration::from_secs(2);
    for _ in 0..10 {
        s.h.step();
    }
    s.click("Stop 1.2 Rain from its details");
    assert_eq!(s.commands(), [Command::StopCue(s.cues()[1])]);
}

#[test]
fn u12_two_clicks_on_play_do_not_stop_it() {
    let mut s = Stage::new();
    s.open_details("1.2 Rain");
    s.commands();
    let at = s.place("Play 1.2 Rain").center();
    for pressed in [true, false, true, false] {
        s.h.event(egui::Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        s.h.step();
        let requests = s.h.state_mut().take_requests();
        s.asked.extend(requests);
        if !pressed {
            // The engine answers at once.
            s.live
                .apply(Command::Play(s.cues()[1]), s.now, &Config::default());
            s.tell();
        }
    }
    let cue = s.cues()[1];
    let commands = s.commands();
    assert_eq!(commands.first(), Some(&Command::Play(cue)));
    assert!(!commands.contains(&Command::StopCue(cue)), "{commands:?}");
}

#[test]
fn u12_in_show_the_details_only_stop() {
    let mut s = Stage::new();
    s.click("Show mode");
    s.key(Key::Space);
    s.open_details("1.2 Rain");
    assert!(!s.sees("Play "));
    s.open_details("1.1 Overture");
    s.commands();
    s.click("Stop 1.1 Overture from its details");
    assert_eq!(s.commands(), [Command::StopCue(s.cues()[0])]);
}

#[test]
fn u12_what_is_loading_says_so_and_can_be_called_off() {
    let mut s = Stage::new();
    let cue = s.cues()[1];
    s.live
        .on_event(Event::MediaLoading(cue), s.now, &Config::default());
    s.tell();
    s.open_details("1.2 Rain");
    s.click("Play 1.2 Rain");
    s.commands();
    for _ in 0..10 {
        s.h.step();
    }
    s.click("Loading 1.2 Rain, do not play it");
    assert_eq!(s.commands(), [Command::StopCue(cue)]);
    assert_eq!(s.live.asked(), None);
}

#[test]
fn u13_a_click_on_the_progress_goes_there_and_a_drag_does_not() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.commands();
    let bar = s.place("Position of 1.1 Overture");
    let at = |part: f32| pos2(bar.left() + bar.width() * part, bar.center().y);
    s.drag(at(0.25), at(0.25));
    match s.commands()[..] {
        [Command::Seek { cue, secs }] => {
            assert_eq!(cue, s.cues()[0]);
            assert!((secs - 50.0).abs() < 1.0, "{secs}");
        }
        ref other => panic!("{other:?}"),
    }
    s.drag(at(0.25), at(0.75));
    assert_eq!(s.commands(), []);

    s.click("Show mode");
    s.commands();
    assert!(!s.sees("Position of 1.1"));
    s.drag(at(0.5), at(0.5));
    assert_eq!(s.commands(), []);
}

#[test]
fn u11_the_mode_is_still_seen_when_the_engine_is_lost() {
    let mut s = Stage::new();
    s.click("Show mode");
    s.h.state_mut().set_link(Link::Lost);
    s.h.step();
    assert!(!s.sees("Play "));
    let chosen = s.h.get_by_label("Show mode").accesskit_node().toggled();
    assert_eq!(chosen, Some(egui::accesskit::Toggled::True));
}

fn whole(file: &str) -> Subject {
    Subject {
        file: file.into(),
        channels: None,
        stamp: None,
    }
}

impl Stage {
    /// Its file lasts 200 s, and sounds from 10 to 190.
    fn analysed(&mut self, file: &str) {
        let shape = Shape {
            secs: 200.0,
            per_sec: 1.0,
            peaks: vec![[-60, 60, 30]; 200],
            sounds: Some((10_000, 190_000)),
        };
        let screen = self.h.state_mut();
        screen.set_shape(whole(file), Ok(Arc::new(shape)));
        self.settle();
    }

    /// The last list of files whose shape is wanted.
    fn wanted(&self) -> Option<&Wanted> {
        self.asked.iter().rev().find_map(|request| match request {
            Request::Analyse(wanted) => Some(wanted),
            _ => None,
        })
    }

    /// Where the waveforms are.
    fn waves(&self) -> Vec<egui::Rect> {
        let shapes = self.h.output().shapes.iter();
        let mesh = shapes.filter_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) if mesh.vertices.len() > 8 => Some(mesh.calc_bounds()),
            _ => None,
        });
        mesh.collect()
    }

    fn part(&self, cue: CueId) -> fl_model::Part {
        match &self.live.show().cue(cue).unwrap().kind {
            CueKind::Audio(audio) => audio.part.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// Opens the page of the first cue, whose file lasts 200 s.
    fn open_part(&mut self) -> CueId {
        self.click_row("1.1 Overture");
        for _ in 0..5 {
            self.h.step();
        }
        self.click("Configure…");
        self.analysed("/Overture.wav");
        self.cues()[0]
    }

    fn open_details(&mut self, row: &str) {
        self.click_row(row);
        for _ in 0..5 {
            self.h.step();
        }
    }

    /// Opens the window of a cue, in one of its parts.
    fn configure(&mut self, row: &str, tab: &str) {
        self.open_details(row);
        self.click("Configure…");
        self.click(tab);
    }

    /// The place of a mark, by what it says first.
    fn mark(&self, name: &str) -> egui::Rect {
        let mut nodes = self.h.root().children_recursive();
        let mark = nodes.find(|node| {
            let node = node.accesskit_node();
            node.role() == Role::Slider && node.label().is_some_and(|l| l.starts_with(name))
        });
        mark.unwrap_or_else(|| panic!("no mark {name}")).rect()
    }
}

#[test]
fn u14_the_marks_are_dragged_and_a_drag_is_one_step() {
    let mut s = Stage::new();
    let cue = s.open_part();
    let first = s.wanted().unwrap().first.clone();
    assert_eq!(first, Some(whole("/Overture.wav")), "it goes first");
    let wave = s.place("Waveform");
    let x = |secs: f32| wave.left() + wave.width() * secs / 200.0;
    let mark = s.mark("Start");
    s.drag(mark.center(), pos2(x(50.0), mark.center().y));
    let from = s.part(cue).from_ms;
    assert!((49_000..=51_000).contains(&from), "{from}");
    s.live.apply(Command::Undo, s.now, &Config::default());
    assert_eq!(s.part(cue).from_ms, 0);
}

#[test]
fn u14_a_loop_is_put_with_its_marks_and_its_passes() {
    let mut s = Stage::new();
    let cue = s.open_part();
    s.reach("Add a loop");
    let looped = s.part(cue).loops[0];
    assert_eq!(
        (looped.from_ms, looped.to_ms, looped.times),
        (0, 200_000, None)
    );
    s.reach("Until it is left");
    assert_eq!(s.part(cue).loops[0].times, Some(2));
    s.see("Waveform");
    let wave = s.place("Waveform");
    let mark = s.mark("End of loop 1");
    let there = pos2(wave.center().x, mark.center().y);
    s.drag(mark.center(), there);
    let to = s.part(cue).loops[0].to_ms;
    assert!((98_000..=102_000).contains(&to), "{to}");
}

#[test]
fn u38_another_loop_takes_the_time_that_is_free_and_none_goes_over_it() {
    let mut s = Stage::new();
    let cue = s.open_part();
    s.reach("Add a loop");
    s.reach("Add a loop");
    assert_eq!(s.part(cue).loops.len(), 1, "it does not fit");
    s.see("Waveform");
    let wave = s.place("Waveform");
    let mark = s.mark("End of loop 1");
    s.drag(mark.center(), pos2(wave.center().x, mark.center().y));
    let first = s.part(cue).loops[0];
    s.reach("Add a loop");
    let loops = s.part(cue).loops;
    assert_eq!((loops[1].from_ms, loops[1].to_ms), (first.to_ms, 200_000));
    // Its start stops at the end of the other one.
    s.see("Waveform");
    let wave = s.place("Waveform");
    let mark = s.mark("Start of loop 2");
    let aside = wave.left() + wave.width() * 0.1;
    s.drag(mark.center(), pos2(aside, mark.center().y));
    assert_eq!(s.part(cue).loops[1].from_ms, first.to_ms);
    s.reach("Remove loop 1");
    assert_eq!(s.part(cue).loops, loops[1..]);
}

#[test]
fn u14_a_click_on_the_wave_takes_there_what_sounds_and_only_in_rehearsal() {
    let mut s = Stage::new();
    let cue = s.open_part();
    let wave = s.place("Waveform");
    s.drag(wave.center(), wave.center());
    s.key(Key::Space);
    s.commands();
    s.drag(wave.center(), wave.center());
    match s.commands()[..] {
        [Command::Seek { cue: of, secs }] => {
            assert!(of == cue && (secs - 100.0).abs() < 1.0, "{secs}");
        }
        ref other => panic!("{other:?}"),
    }
    s.click("Show mode");
    s.commands();
    s.drag(wave.center(), wave.center());
    assert_eq!(s.commands(), []);
}

#[test]
fn u14_a_wave_that_cannot_be_read_says_so_and_the_numbers_are_there() {
    let mut s = Stage::new();
    s.open_part();
    let screen = s.h.state_mut();
    screen.set_shape(whole("/Overture.wav"), Err("no disk".into()));
    s.settle();
    for name in ["Start", "Fade in", "End", "Fade out"] {
        let mut nodes = s.h.root().children_recursive();
        assert!(
            nodes.any(|node| {
                let node = node.accesskit_node();
                node.role() == Role::SpinButton && node.label().is_some_and(|l| l == name)
            }),
            "{name}"
        );
    }
}

#[test]
fn r38_the_strip_leaves_the_loop_and_its_stop_does_not_move() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.commands();
    let stop = s.place("Stop 1.1 Overture");
    s.looping = Looping::Yes;
    s.tell();
    s.settle();
    assert_eq!(s.place("Stop 1.1 Overture"), stop);
    s.click("Leave the loop of 1.1 Overture");
    assert_eq!(s.commands(), [Command::LeaveLoop(s.cues()[0])]);
    s.looping = Looping::Leaving;
    s.tell();
    s.settle();
    assert!(s.sees("Last pass"));
}

#[test]
fn r36_the_progress_and_the_time_are_those_of_the_part() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    let mut new = s.live.show().cue(cue).unwrap().clone();
    if let CueKind::Audio(audio) = &mut new.kind {
        audio.part.from_ms = 60_000;
        audio.part.to_ms = Some(100_000);
    }
    s.live.apply(
        Command::Edit(Edit::UpdateCue(new)),
        s.now,
        &Config::default(),
    );
    s.tell();
    s.settle();
    assert!(
        s.row("1.1")
            .accesskit_node()
            .label()
            .unwrap()
            .contains("00:40")
    );
    s.key(Key::Space);
    s.commands();
    // It is at 80 s of the file.
    assert!(s.sees("1.1 Overture, -00:20"));
    let bar = s.place("Position of 1.1 Overture").center();
    s.drag(bar, bar);
    assert!(matches!(s.commands()[..], [Command::Seek { secs, .. }] if (secs - 80.0).abs() < 0.5));
}

impl Stage {
    /// Chooses something in a list that opens.
    fn tick(&mut self, name: &str) {
        self.h
            .get_by_role_and_label(Role::CheckBox, name)
            .scroll_to_me();
        for _ in 0..8 {
            self.h.step();
        }
        self.h.get_by_role_and_label(Role::CheckBox, name).click();
        self.settle();
    }

    fn has(&self, role: Role, name: &str) -> bool {
        let mut nodes = self.h.root().children_recursive();
        nodes.any(|node| {
            let node = node.accesskit_node();
            node.role() == role && node.label().is_some_and(|l| l == name)
        })
    }

    fn choose(&mut self, list: &str, choice: &str) {
        self.h
            .get_by_role_and_label(Role::ComboBox, list)
            .scroll_to_me();
        for _ in 0..8 {
            self.h.step();
        }
        self.h.get_by_role_and_label(Role::ComboBox, list).click();
        self.settle();
        let nodes = self.h.root().children_recursive();
        let is_it = |node: &egui_kittest::Node<'_>| {
            let node = node.accesskit_node();
            node.role() == Role::Button && node.label().is_some_and(|l| l == choice)
        };
        let found = nodes.into_iter().find(is_it);
        found
            .unwrap_or_else(|| panic!("no choice {choice}"))
            .click();
        self.settle();
    }

    fn change(&mut self, place: usize, change: impl FnOnce(&mut fl_model::Cue)) {
        let mut new = self.live.show().cue(self.cues()[place]).unwrap().clone();
        change(&mut new);
        let edit = Command::Edit(Edit::UpdateCue(new));
        self.live.apply(edit, self.now, &Config::default());
        self.tell();
        self.settle();
    }
}

#[test]
fn u15_what_waits_is_in_the_strip_and_can_be_cancelled() {
    let mut s = Stage::new();
    s.change(0, |cue| cue.wait_ms = 12_000);
    s.key(Key::Space);
    s.commands();
    assert!(s.sees("NOTHING IS SOUNDING · WAITING: 1"), "in the title");
    assert!(s.sees("1.1 Overture, Starts by itself in -00:12"));
    assert!(
        s.row("1.1")
            .accesskit_node()
            .label()
            .unwrap()
            .contains("-00:12")
    );
    s.click("Cancel 1.1 Overture");
    assert_eq!(s.commands(), [Command::StopCue(s.cues()[0])]);
    assert!(!s.sees("1.1 Overture, Starts by itself in -00:12"));
}

#[test]
fn u15_a_row_says_what_it_waits_and_what_comes_after() {
    let mut s = Stage::new();
    s.change(0, |cue| {
        cue.wait_ms = 500;
        cue.then = Then::Follow { after_ms: 0 };
    });
    let says = s.row("1.1").accesskit_node().label().unwrap();
    assert!(says.contains("waits 0.5 s, Follow: the next one"), "{says}");
}

#[test]
fn r58_a_cue_is_listened_to_and_left() {
    for mode in [Mode::Rehearsal, Mode::Show] {
        let mut s = Stage::new();
        let now = s.now;
        let config = s.config.clone();
        s.live.apply(Command::SetMode(mode), now, &config);
        s.tell();
        s.settle();
        s.click_row("1.2 Rain");
        let rain = s.cues()[1];
        s.click("Listen in the headphones");
        let listen = |cue| {
            Request::Engine(ToEngine::Listen {
                cue,
                from_secs: None,
            })
        };
        assert!(s.asked.contains(&listen(Some(rain))), "{mode:?}");
        s.listening = Some(ListenState {
            cue: rain,
            position_secs: 65.0,
            loading: false,
        });
        s.tell();
        s.settle();
        assert!(s.sees("1.2 Rain, in your headphones 01:05"));
        // In the cue and in what sounds.
        let buttons = s.h.get_all_by_label("Stop listening in the headphones");
        let last = buttons.last().unwrap();
        last.click();
        s.settle();
        assert!(s.asked.contains(&listen(None)));
    }
}

#[test]
fn r59_the_headphones_are_chosen_for_the_computer() {
    let mut s = Stage::new();
    s.click("Outputs");
    let choice = |s: &Stage| {
        let boxes = s.h.get_all_by_role(Role::ComboBox);
        boxes
            .filter_map(|node| node.accesskit_node().label())
            .collect::<Vec<_>>()
    };
    assert!(
        choice(&s).contains(&"Device: None".to_owned()),
        "{:?}",
        choice(&s)
    );
    s.choose("Device: None", "Headphones");
    let config = s.asked.iter().rev().find_map(|asked| match asked {
        Request::Engine(ToEngine::SetConfig(config)) => Some(config.clone()),
        _ => None,
    });
    let route = config.unwrap().listen.route.unwrap();
    assert_eq!(route.device, device("Headphones"));
    assert_eq!(route.channels, [0, 1]);
}

#[test]
fn r59_what_is_not_heard_is_explained() {
    for (why, text) in [
        (
            ListenNotice::NoHeadphones,
            "Choose the headphones in Outputs",
        ),
        (ListenNotice::Shared, "The show uses the channels"),
        (ListenNotice::Lost, "The headphones are not connected"),
    ] {
        let mut s = Stage::new();
        s.notice(LinkNotice::Engine(EngineNotice::Listen(why)));
        assert!(s.sees(text), "{why:?}");
    }
}

#[test]
fn r55_the_editor_makes_a_cue_lower_the_others() {
    let mut s = Stage::new();
    s.configure("1.2 Rain", "What it does to the others");
    let duck = |s: &Stage| {
        let cue = s.live.show().cues.iter().find(|cue| cue.name == "Rain");
        match &cue.unwrap().kind {
            CueKind::Audio(audio) => audio.duck,
            _ => None,
        }
    };
    assert!(s.h.query_by_label("Time to return").is_none());
    let far = "Lower the others while it sounds";
    s.reach(far);
    assert_eq!(duck(&s), Some(Duck::default()));
    let _ = s.h.get_by_role_and_label(Role::Slider, "How much");
    let _ =
        s.h.get_by_role_and_label(Role::SpinButton, "Time to return");
    s.click(far);
    assert_eq!(duck(&s), None);
}

#[test]
fn r42_the_editor_chains_a_cue() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    for _ in 0..5 {
        s.h.step();
    }
    s.choose("After it", "Follow: the next one, counting from its end");
    let cue = s.cues()[0];
    let then = s.live.show().cue(cue).unwrap().then;
    assert_eq!(then, Then::Follow { after_ms: 0 });
}

#[test]
fn r43_a_group_is_made_of_cues_of_the_list() {
    let mut s = Stage::new();
    let before = s.cues();
    s.click("Add");
    s.click("Group");
    for _ in 0..5 {
        s.h.step();
    }
    s.choose("Add a cue to the group", "1.1 Overture");
    let cues = s.cues();
    let group = cues.into_iter().find(|cue| !before.contains(cue)).unwrap();
    match &s.live.show().cue(group).unwrap().kind {
        CueKind::Group(group) => assert_eq!(group.cues, [before[0]]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn r44_what_a_chain_leaves_out_is_said() {
    let mut s = Stage::new();
    let cue = s.cues()[1];
    s.notice(LinkNotice::Engine(EngineNotice::Show(Notice::Broken(cue))));
    assert!(s.sees("cannot be played and was left out"));
}

impl Stage {
    fn press(&mut self, pos: egui::Pos2, pressed: bool) {
        self.h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        self.settle();
    }

    /// Chooses in the menu of a button of the panel.
    fn panel_menu(&mut self, button: &str, choice: &str) {
        let button = format!("Fire {button}");
        self.h.get_by_label_contains(&button).click_secondary();
        self.settle();
        self.click(choice);
        for _ in 0..5 {
            self.h.step();
        }
    }

    fn capture_key(&mut self, key: Key) {
        let (role, label) = (Role::Button, "Key");
        self.h.get_by_role_and_label(role, label).scroll_to_me();
        for _ in 0..8 {
            self.h.step();
        }
        self.h.get_by_role_and_label(role, label).click();
        self.settle();
        self.key(key);
    }

    /// Adds an audio cue to the panel, ready to sound.
    fn button(&mut self, name: &str) -> CueId {
        let audio = AudioCue::new(format!("/{name}.wav").into(), self.live.show());
        let cue = NewCue::new(name, CueKind::Audio(audio));
        let index = usize::MAX;
        let add = Command::Edit(Edit::AddButton {
            index,
            cue,
            page: String::new(),
        });
        self.live.apply(add, self.now, &Config::default());
        let cue = self.live.show().panel.last().unwrap().cue.id;
        self.live
            .on_event(Event::MediaReady(cue), self.now, &self.config);
        self.tell();
        self.settle();
        cue
    }
}

#[test]
fn u16_the_panel_opens_with_its_first_cue_and_covers_nothing() {
    let mut s = Stage::new();
    let controls = |s: &Stage| ["GO", "Fade and stop all", "STOP NOW"].map(|n| s.place(n));
    let before = controls(&s);
    s.button("Horn");
    assert_eq!(controls(&s), before);
    let button = s.place("Fire Horn");
    assert!(s.row("1.1").rect().right() <= button.left());
    s.click("Show or hide the panel");
    assert!(!s.sees("Fire Horn"));
    s.click("Show or hide the panel");
    assert!(s.sees("Fire Horn"));
}

#[test]
fn u16_a_button_acts_when_it_is_pressed_in_both_modes() {
    let mut s = Stage::new();
    let horn = s.button("Horn");
    let at = s.place("Fire Horn").left_center() + vec2(20.0, 0.0);
    for _ in 0..2 {
        s.h.hover_at(at);
        s.h.step();
        s.press(at, true);
        assert_eq!(s.commands(), [Command::Press(horn)], "when it goes down");
        s.press(at, false);
        assert_eq!(s.commands(), [], "and once");
        s.click("Show mode");
        s.commands();
    }
}

#[test]
fn u16_the_key_of_a_button_fires_it_once_and_is_never_one_of_the_show() {
    let mut s = Stage::new();
    let horn = s.button("Horn");
    s.panel_menu("Horn", "Details…");
    for _ in 0..5 {
        s.h.step();
    }
    let key = |s: &Stage| s.live.show().button(horn).unwrap().key.clone();
    s.capture_key(Key::Space);
    assert_eq!(key(&s), "");
    s.commands();
    s.capture_key(Key::H);
    assert_eq!(key(&s), "H");
    s.commands();
    s.key(Key::H);
    assert_eq!(s.commands(), [Command::Press(horn)]);
    s.click("Settings");
    s.commands();
    s.key(Key::H);
    assert_eq!(s.commands(), [Command::Press(horn)], "on any page");
}

#[test]
fn u16_a_button_is_edited_beside_the_panel_and_has_no_standby() {
    let mut s = Stage::new();
    let horn = s.button("Horn");
    s.panel_menu("Horn", "Details…");
    for _ in 0..5 {
        s.h.step();
    }
    assert!(s.sees("Fire Horn"));
    assert!(!s.sees("Put on standby"));
    s.choose("If it is pressed while it sounds", "It stops, with a fade");
    let again = s.live.show().button(horn).unwrap().again;
    assert_eq!(again, Again::Stop);
}

#[test]
fn u16_a_row_is_edited_even_where_the_panel_does_not_fit() {
    let mut s = Stage::new();
    s.button("Horn");
    s.h.set_size(vec2(960.0, 620.0));
    s.settle();
    s.click_row("1.1 Overture");
    for _ in 0..5 {
        s.h.step();
    }
    assert!(s.sees("Put on standby"));
    s.row("1.1 Overture");
}

#[test]
fn files_are_added_to_the_panel_from_the_panel() {
    let mut s = Stage::new();
    s.button("Horn");
    s.click("Add to the panel");
    s.click("Audio files…");
    assert!(s.asked.contains(&Request::PickAudio(Place::Panel)));
    let list = s.cues();
    s.h.state_mut()
        .add_files(vec!["/x/Bell.wav".into()], Place::Panel);
    s.settle();
    assert_eq!(s.cues(), list);
    assert_eq!(s.live.show().panel[1].cue.name, "Bell");
}

fn locked(command: &Command) -> bool {
    matches!(command, Command::Edit(_) | Command::Undo | Command::Redo)
}

#[test]
fn r51_nothing_edits_the_show_in_show() {
    let mut s = Stage::new();
    s.click("Show mode");
    s.click_row("1.2");
    assert!(
        s.h.query_by_label("Remove")
            .is_none_or(|n| n.accesskit_node().is_disabled())
    );
    let before = s.live.show().clone();
    s.commands();
    s.key(Key::Delete);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    s.settle();
    assert!(s.commands().iter().all(locked), "only what is refused");
    assert_eq!(*s.live.show(), before);
    s.h.get_by_label_contains("The show is locked. Change to Rehearsal to edit it. ");
    // The dialog to open another show does not appear.
    s.asked.clear();
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::O);
    s.settle();
    assert!(!s.asked.contains(&Request::OpenShow));
    // The standby is not an edit.
    s.click("Put on standby");
    assert_eq!(s.commands(), [Command::Standby(s.cues()[1])]);
}

#[test]
fn r51_what_is_being_typed_is_kept_when_the_show_is_locked() {
    let mut s = Stage::new();
    s.click_row("1.2");
    s.h.get_by_role_and_label(Role::TextInput, "Name").focus();
    s.settle();
    s.h.get_by_role_and_label(Role::TextInput, "Name")
        .type_text("Heavy ");
    s.settle();
    s.click("Show mode");
    assert_eq!(s.live.mode(), Mode::Show);
    let name = s.live.show().cues[1].name.clone();
    assert!(name.contains("Heavy"), "{name}");
}

#[test]
fn r52_the_check_leads_to_what_fails() {
    let mut s = Stage::new();
    let cue = s.cues()[2];
    s.click("Check");
    s.h.get_by_label_contains("Nothing would fail");
    s.click("Main: not assigned, it goes to the default device");
    s.h.get_by_label("Add an output");
    s.live.on_event(Event::MediaBroken(cue), s.now, &s.config);
    s.tell();
    s.settle();
    s.click("Check. 1 thing would fail in this show");
    s.click("2.1 Thunder1: its file is missing or cannot be read");
    s.h.get_by_label("Close the details");
}

#[test]
fn r54_going_to_show_says_what_would_fail_and_goes_on() {
    let mut s = Stage::new();
    let cue = s.cues()[2];
    s.live.on_event(Event::MediaBroken(cue), s.now, &s.config);
    s.tell();
    s.settle();
    let go = s.h.get_by_label_contains("GO").rect();
    assert!(s.h.query_by_label("See them").is_none());
    s.click("Show mode");
    assert_eq!(s.live.mode(), Mode::Show);
    assert_eq!(s.h.get_by_label_contains("GO").rect(), go);
    s.click("See them");
    s.h.get_by_label("Check before the show");
    assert!(s.h.query_by_label("See them").is_none(), "it was seen");
    s.click("Rehearsal mode");
    s.click("Show mode");
    s.h.get_by_label("See them");
}

#[test]
fn r53_every_file_is_read_to_its_end_and_can_be_stopped() {
    let mut s = Stage::new();
    s.click("Check");
    s.click("Read every file to its end");
    let files: Vec<_> = s
        .asked
        .iter()
        .filter_map(|request| match request {
            Request::ReadWhole(files) => Some(files.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].len(), 4);
    let screen = s.h.state_mut();
    screen.set_whole(&files[0][0], Ok(Whole::Yes));
    let short = Whole::Short {
        secs: 61.0,
        says: 200.0,
    };
    screen.set_whole(&files[0][1], Ok(short));
    screen.set_whole(&files[0][2], Err("bad data".into()));
    s.settle();
    s.h.get_by_label("Reading: 3 of 4");
    s.h.get_by_label("1.2 Rain: its file is cut: it ends at 61.0 s and should reach 200.0 s");
    s.h.get_by_label("2.1 Thunder1: its file is damaged");
    s.click("Stop reading");
    assert!(s.asked.contains(&Request::StopReading));
    s.h.state_mut().end_reading();
    s.settle();
    s.h.get_by_label("3 files were read");
}

#[test]
fn r51_nothing_is_added_to_the_panel_in_show() {
    let mut s = Stage::new();
    s.click("Show or hide the panel");
    s.click("Show mode");
    s.click("Add to the panel");
    let add = s.h.get_by_label("Audio files…");
    assert!(add.accesskit_node().is_disabled());
}

#[test]
fn r137_the_list_is_saved_as_a_page_and_as_a_table() {
    let mut show = show(1);
    let cue = Arc::make_mut(&mut show.cues[0]);
    cue.name = "=1 <b>\"Rain\" & 'wind'".into();
    cue.notes = "Two lines,\nand <script>".into();
    cue.then = Then::Continue { after_ms: 1500 };
    cue.wait_ms = 2000;
    Arc::make_mut(&mut show.cues[1]).off = true;
    let bell = AudioCue::new("/bell.wav".into(), &show);
    let bell = Command::Edit(Edit::AddButton {
        index: 0,
        cue: NewCue::new("Bell", CueKind::Audio(bell)),
        page: "House".into(),
    });
    let mut s = Stage::with(show);
    s.live.apply(bell, s.now, &s.config);
    s.tell();
    s.settle();
    let saved = |s: &mut Stage, form: &str| {
        s.click("Show: Winter");
        s.click("Save the cue list…");
        s.click(form);
        s.asked
            .iter()
            .rev()
            .find_map(|request| match request {
                Request::SaveSheet { text, extension } => Some((text.clone(), *extension)),
                _ => None,
            })
            .unwrap()
    };
    let (page, end) = saved(&mut s, "Page to print");
    assert_eq!(end, "html");
    assert!(page.contains("<html lang=\"en-US\">"));
    // What the show says is a text (R138).
    assert!(page.contains("=1 &lt;b&gt;&quot;Rain&quot; &amp; &#39;wind&#39;"));
    assert!(!page.contains("<b>") && !page.contains("<script") && !page.contains("http"));
    assert!(
        page.contains("waits 00:02") && page.contains("1.5 s"),
        "{page}"
    );
    assert!(page.contains("<tr class=\"off\">") && page.contains("turned off"));
    let places = [
        "1 Arrival",
        "Two lines",
        "Rain.wav",
        "2 Storm",
        "Panel House",
        "bell.wav",
    ];
    let places = places.map(|text| page.find(text).unwrap_or_else(|| panic!("{text}")));
    assert!(places.is_sorted(), "{places:?}");

    let (table, end) = saved(&mut s, "Table (CSV)");
    assert_eq!(end, "csv");
    let first = table.lines().nth(2).unwrap();
    assert!(first.starts_with("1.1,\"'=1 <b>\"\"Rain\"\""), "{first}");
    // While one sounds, it still says how long it is.
    s.key(Key::Space);
    let (again, _) = saved(&mut s, "Table (CSV)");
    assert_eq!(again, table);

    // It opens another program over the window (R138).
    s.click("Show mode");
    s.click("Show: Winter");
    let save = s.h.get_by_label("Save the cue list…");
    assert!(save.accesskit_node().is_disabled());
}

#[test]
fn s7_the_copy_is_followed_stopped_and_told() {
    let mut s = Stage::new();
    let menu = "Show: Winter";
    s.click(menu);
    s.click("Save with its media…");
    assert!(s.asked.contains(&Request::SavePortable));
    s.h.state_mut().start_copying();
    s.h.state_mut().set_copying(25, 100);
    s.settle();
    s.h.get_by_label("Copy");
    s.click("Stop the copy");
    assert!(s.asked.contains(&Request::StopCopying));
    s.h.state_mut().end_copying(Ok(Portable {
        show: "/usb/Winter/Winter.fshow".into(),
        missing: vec!["/gone.wav".into()],
    }));
    s.settle();
    s.h.get_by_label("The show is in /usb/Winter");
    s.h.get_by_label("1 file could not be copied:");
    s.h.get_by_label("/gone.wav");
    // The copy waits for Rehearsal: the disk is of the sound (R51).
    s.click("Show mode");
    s.click(menu);
    let save = s.h.get_by_label("Save with its media…");
    assert!(save.accesskit_node().is_disabled());
}

#[test]
fn the_notices_of_the_libraries_are_reached_from_the_about_page() {
    let mut s = Stage::new();
    s.click("Show: Winter");
    s.click("About Fauste Live");
    // Only the packages have them.
    assert!(s.h.query_by_label("Libraries of other authors").is_none());
    s.h.state_mut().library_notices = Some("/licences/THIRD-PARTY.html".into());
    s.settle();
    s.reach("Libraries of other authors");
    let file = "/licences/THIRD-PARTY.html".into();
    assert!(s.asked.contains(&Request::OpenNotices(file)));
}

#[test]
fn the_notices_are_found_where_each_package_leaves_them() {
    use fl_app::ui::about::find_notices;
    let folder = tempfile::tempdir().unwrap();
    for (program, notices) in [
        ("archive/fauste-live", "archive/licenses"),
        ("usr/bin/fauste-live", "usr/share/doc/fauste-live"),
        ("App/MacOS/fauste-live", "App/Resources/licenses"),
    ] {
        let program = folder.path().join(program);
        std::fs::create_dir_all(program.parent().unwrap()).unwrap();
        assert_eq!(find_notices(&program), None);
        let notices = folder.path().join(notices);
        std::fs::create_dir_all(&notices).unwrap();
        std::fs::write(notices.join("THIRD-PARTY.html"), "").unwrap();
        let found = find_notices(&program).unwrap();
        assert!(found.is_file(), "{found:?}");
    }
}

const UPRIGHT: egui::Vec2 = vec2(411.0, 870.0);
const SMALL: egui::Vec2 = vec2(360.0, 592.0);
const SIDEWAYS: egui::Vec2 = vec2(870.0, 363.0);
const TABLET: egui::Vec2 = vec2(800.0, 1230.0);
const SCREENS: [egui::Vec2; 4] = [UPRIGHT, SMALL, SIDEWAYS, TABLET];

impl Stage {
    fn rect_of(&self, name: &str) -> egui::Rect {
        self.h.get_by_role_and_label(Role::Button, name).rect()
    }

    fn controls(&self) -> [egui::Rect; 4] {
        ["GO", "Pause all", "Fade and stop all", "STOP NOW"].map(|name| self.rect_of(name))
    }

    /// Whatever a finger can use is inside the screen.
    #[track_caller]
    fn fits(&self, what: &str) {
        assert_eq!(self.outside(what), Vec::<String>::new());
    }

    /// What a finger can use and is not inside the screen.
    fn outside(&self, what: &str) -> Vec<String> {
        let mut found = Vec::new();
        let screen = self.h.ctx.content_rect();
        for node in self.h.root().children_recursive() {
            let access = node.accesskit_node();
            let used = matches!(
                access.role(),
                Role::Button
                    | Role::ComboBox
                    | Role::SpinButton
                    | Role::TextInput
                    | Role::MultilineTextInput
                    | Role::Slider
                    | Role::CheckBox
                    | Role::RadioButton
            );
            if !used {
                continue;
            }
            let rect = node.rect();
            let inside = rect.left() >= screen.left() - 1.0 && rect.right() <= screen.right() + 1.0;
            if !inside {
                found.push(format!("{what}: {:?} at {rect}", access.label()));
            }
        }
        found
    }

    #[track_caller]
    fn choose_in(&mut self, menu: &str, item: &str) {
        self.click(menu);
        self.h.get_by_label(item).scroll_to_me();
        self.settle();
        self.click(item);
    }
}

#[test]
fn u38_the_level_is_drawn_with_points() {
    let mut s = Stage::new();
    let cue = s.open_part();
    let points = |s: &Stage| match &s.live.show().cue(cue).unwrap().kind {
        CueKind::Audio(audio) => audio.part.points.clone(),
        _ => panic!("not audio"),
    };
    // The page draws nothing until there is one.
    assert!(points(&s).is_empty());
    let wave = s.place("Waveform");
    let x = |secs: f32| wave.left() + wave.width() * secs / 200.0;
    let there = pos2(x(50.0), wave.center().y);
    s.double_click(there);
    let [first] = points(&s)[..] else {
        panic!("{:?}", points(&s))
    };
    assert!(first.at_ms.abs_diff(50_000) < 300, "{first:?}");
    assert!((first.level.db() + 30.0).abs() < 0.5, "{first:?}");
    // In the middle, on the line.
    s.reach("Add a point");
    assert_eq!(points(&s).len(), 2);
    assert_eq!(points(&s)[1].level, first.level);
    // A drag is one step, and never goes past its neighbour.
    s.h.get_by_label("Waveform").scroll_to_me();
    s.settle();
    let wave = s.place("Waveform");
    let mark = s.mark("Point 2").center();
    s.drag(mark, pos2(x(20.0), wave.top()));
    let moved = points(&s);
    assert_eq!(moved[1].at_ms, first.at_ms + 1);
    assert_eq!(moved[1].level, Level::UNITY);
    s.live.apply(Command::Undo, s.now, &s.config);
    s.tell();
    s.settle();
    assert_eq!(points(&s)[1].level, first.level);
    s.reach("Remove point 1");
    assert_eq!(points(&s).len(), 1);
}

#[test]
fn u17_every_page_fits_a_phone() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.fits("list");
        for page in ["Outputs", "Settings", "Check", "About Fauste Live"] {
            s.choose_in("Menu", page);
            s.fits(page);
            s.click("Back to the list");
        }
        s.click_row("1.1");
        s.fits("a cue is selected");
        s.click("Edit");
        s.fits("details");
        s.click("Configure…");
        s.fits("part");
    }
}

#[test]
fn u17_the_controls_are_always_there_and_never_move() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        let before = s.controls();
        let screen = s.h.ctx.content_rect();
        for rect in before {
            assert!(screen.contains_rect(rect), "{rect} on {size}");
            assert!(rect.height() >= 48.0 && rect.width() >= 48.0, "{rect}");
        }
        assert!(!before[0].intersects(before[1]) && !before[1].intersects(before[2]));
        s.lost = true;
        s.tell();
        s.settle();
        assert_eq!(s.controls(), before);
        s.click_row("1.1");
        assert_eq!(s.controls(), before);
        s.click("Edit");
        assert_eq!(s.controls(), before);
        s.click("Close the details");
        s.choose_in("Menu", "Settings");
        assert_eq!(s.controls(), before);
        s.commands();
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        assert_eq!(s.commands(), [GO]);
    }
}

#[test]
fn u17_a_cue_that_sounds_can_be_stopped() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.h.get_by_role_and_label(Role::Button, "GO").click();
        s.settle();
        let stop = s.h.get_by_label("Stop 1.1 Overture").rect();
        let screen = s.h.ctx.content_rect();
        assert!(stop.height() >= 40.0, "{stop} on {size}");
        assert!(stop.bottom() <= screen.bottom() - 8.0, "{stop} on {size}");
        let title = s.h.get_by_label("SOUNDING: 1").rect();
        assert!(!stop.intersects(title), "{stop} {title} on {size}");
        for meter in s.h.get_all_by_role(Role::Meter) {
            assert!(!stop.intersects(meter.rect()), "{stop} on {size}");
        }
    }
}

#[test]
fn u22_the_scale_of_an_output_has_the_figures_that_fit() {
    let s = Stage::on(show(2), vec2(1440.0, 860.0), false);
    let meter = s.h.get_by_role(Role::Meter).rect();
    assert!((200.0..=240.0).contains(&meter.width()), "{meter}");
    let shapes = &s.h.output().shapes;
    for figure in ["-∞", "-40", "-30", "-20", "-15", "-10", "-5", "0"] {
        let mut places = shapes.iter().filter_map(|one| painted(&one.shape, figure));
        let under = |place: egui::Rect| meter.expand(20.0).contains_rect(place);
        assert!(places.any(under), "{figure} at {meter}");
    }
}

#[test]
fn u57_the_fader_and_the_meter_of_a_strip_are_as_tall() {
    for touch in [false, true] {
        let mut s = Stage::on(show(2), vec2(1440.0, 860.0), touch);
        s.click("Mixer");
        s.settle();
        let shapes = &s.h.output().shapes;
        let bars = |figure: &str| {
            let all = shapes.iter().filter_map(|one| painted(&one.shape, figure));
            // Those of the strip under everything are not of the mixer.
            let all = all.filter(|place| place.top() < 780.0);
            all.map(|place| place.center().y).collect::<Vec<f32>>()
        };
        let (most, full, ends) = (bars("+12"), bars("0"), bars("-∞"));
        assert_eq!((most.len(), ends.len()), (1, 2), "touch: {touch}");
        let level = |a: f32, b: f32| (a - b).abs() < 0.6;
        assert!(
            full.iter().any(|at| level(*at, most[0])),
            "{most:?} {full:?}"
        );
        assert!(level(ends[0], ends[1]), "{ends:?}");
    }
}

/// A finger that goes from one place to another in several steps.
fn swipe(s: &mut Stage, from: egui::Pos2, by: egui::Vec2) {
    s.h.drag_at(from);
    s.h.step();
    for step in 1..=10 {
        s.h.hover_at(from + by * step as f32 / 10.0);
        s.h.step();
    }
    s.h.drop_at(from + by);
    s.settle();
}

#[test]
fn u58_on_a_phone_what_opens_covers_all_but_the_controls() {
    for size in [UPRIGHT, SMALL, SIDEWAYS] {
        let mut s = Stage::phone(size);
        let before = s.controls();
        let list = s.row("1.1").rect().top();
        s.choose_in("Menu", "Mixer");
        assert_eq!(s.controls(), before, "{size}");
        // It begins over the list, where the bar was.
        let close = s.rect_of("Back to the list");
        assert!(close.top() < 48.0 && close.top() < list, "{close} {size}");
        assert!(close.width() >= 40.0 && close.height() >= 40.0, "{close}");
        // What GO would fire is always said.
        assert!(s.sees("Overture"), "{size}");
        // A notice that arrives is seen over it.
        s.lost = true;
        s.tell();
        s.settle();
        assert_eq!(s.h.get_all_by_role(Role::Alert).count(), 1, "{size}");
        assert_eq!(s.controls(), before, "{size}");
        s.click("Back to the list");
        assert_eq!(s.row("1.1").rect().top(), list, "{size}");
        s.lost = false;
        s.tell();
        s.settle();
        s.click_row("1.1");
        s.click("Edit");
        assert!(s.place("Close the details").top() < 48.0, "{size}");
        assert_eq!(s.controls(), before, "{size}");
    }
}

#[test]
fn u58_the_faders_are_for_a_finger() {
    for (size, least) in [
        (UPRIGHT, 260.0),
        (SMALL, 130.0),
        (SIDEWAYS, 110.0),
        (TABLET, 400.0),
    ] {
        let mut s = Stage::phone(size);
        s.choose_in("Menu", "Mixer");
        let fader = s.h.get_by_role_and_label(Role::Slider, "Level of Main");
        let fader = fader.rect();
        assert!(fader.height() >= least, "{fader} on {size}");
        assert!(fader.width() >= 56.0, "{fader} on {size}");
        s.click("Back to the list");
        s.click_row("1.1");
        s.click("Edit");
        let fader = s.h.get_by_role_and_label(Role::Slider, "Level").rect();
        assert!(fader.height() >= 56.0, "{fader} on {size}");
        if size.x < 560.0 {
            // All the width: its figure is over it.
            assert!(fader.width() >= size.x - 60.0, "{fader} on {size}");
        }
        s.click("Configure…");
        for tab in ["Level and outputs", "What it does to the others"] {
            s.click(tab);
            s.fits(tab);
        }
    }
}

#[test]
fn u58_a_finger_that_scrolls_moves_no_level() {
    let mut s = Stage::phone(SMALL);
    s.click_row("1.1");
    s.click("Edit");
    let level = |s: &Stage| match &s.live.show().cues[0].kind {
        CueKind::Audio(audio) => audio.level,
        _ => panic!("not audio"),
    };
    let slider = |s: &Stage| s.h.get_by_role_and_label(Role::Slider, "Level").rect();
    let before = slider(&s);
    swipe(&mut s, before.center(), vec2(18.0, -90.0));
    assert_eq!(level(&s), Level::UNITY);
    let after = slider(&s);
    assert!(after.top() < before.top() - 40.0, "{before} {after}");
    // Along it, it is a fader.
    swipe(&mut s, after.center(), vec2(-80.0, 10.0));
    assert!(level(&s).db() < -3.0);
    // Nor does a figure change under a finger that goes over it.
    let now = level(&s);
    let figure = s.h.get_by_role_and_label(Role::SpinButton, "Level").rect();
    swipe(&mut s, figure.center(), vec2(20.0, 60.0));
    assert_eq!(level(&s), now);
}

#[test]
fn u58_the_settings_of_a_phone_are_one_section_at_a_time() {
    for size in [UPRIGHT, SMALL, SIDEWAYS] {
        let mut s = Stage::phone(size);
        s.choose_in("Menu", "Settings");
        assert!(!s.sees("Fade of the stops"), "{size}");
        let section = s.rect_of("GO and times");
        assert!(section.height() >= 48.0, "{section}");
        s.reach("GO and times");
        assert!(s.sees("Fade of the stops"), "{size}");
        // One step back, by the key of the system or by the arrow.
        assert!(s.h.state_mut().back());
        s.settle();
        assert!(!s.sees("Fade of the stops"), "{size}");
        s.reach("GO and times");
        s.click("Settings");
        s.reach("Files");
        s.fits("files");
        s.click("Back to the list");
        assert!(s.sees("Overture"));
    }
}

#[test]
fn u58_two_fingers_bring_the_waveform_near() {
    let mut s = Stage::phone(UPRIGHT);
    s.click_row("1.1");
    s.click("Edit");
    s.click("Configure…");
    let wave = s.place("Waveform");
    let end = |s: &Stage| s.h.query_by_label_contains("End: ").is_some();
    assert!(end(&s));
    let touch = |s: &mut Stage, id: u64, phase, x: f32| {
        s.h.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(id),
            phase,
            pos: pos2(wave.left() + x, wave.center().y),
            force: None,
        });
    };
    touch(&mut s, 1, egui::TouchPhase::Start, 40.0);
    touch(&mut s, 2, egui::TouchPhase::Start, 80.0);
    s.h.step();
    for step in 1..=10 {
        touch(&mut s, 1, egui::TouchPhase::Move, 40.0 - step as f32 * 3.0);
        touch(&mut s, 2, egui::TouchPhase::Move, 80.0 + step as f32 * 12.0);
        s.h.step();
    }
    assert!(!end(&s), "the end is out of what is seen");
}

#[test]
fn u19_the_marks_of_the_waveform_are_for_a_finger() {
    let mut s = Stage::phone(UPRIGHT);
    s.click_row("1.1");
    s.click("Edit");
    s.click("Configure…");
    for mark in ["Start: ", "End: "] {
        let hands = s.h.get_all_by_role(Role::Slider);
        let named = |node: &egui_kittest::Node<'_>| {
            let label = node.accesskit_node().label();
            label.is_some_and(|label| label.starts_with(mark))
        };
        let hand = hands.filter(named).map(|node| node.rect()).next().unwrap();
        assert!(hand.width() >= 40.0 && hand.height() >= 40.0, "{hand}");
    }
}

#[test]
fn u17_the_levels_of_the_outputs_are_over_the_controls() {
    for size in SCREENS {
        let s = Stage::phone(size);
        let meter = s.h.get_by_role(Role::Meter).rect();
        let screen = s.h.ctx.content_rect();
        let title = s.h.get_by_label("NOTHING IS SOUNDING").rect();
        assert!(meter.bottom() <= screen.bottom() - 8.0, "{meter} on {size}");
        assert!(!title.intersects(meter), "{title} {meter} on {size}");
        for control in s.controls() {
            assert!(!control.expand(12.0).intersects(meter), "{meter} on {size}");
        }
    }
}

#[test]
fn u17_no_menu_covers_the_controls() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        let controls = s.controls();
        for (menu, item) in [("Menu", "Settings"), ("Add", "Stop")] {
            s.click(menu);
            let item = s.rect_of(item);
            for control in controls {
                assert!(!item.intersects(control), "{menu} on {size}");
            }
            s.key(Key::Escape);
        }
    }
}

#[test]
fn u18_a_row_is_selected_and_its_details_are_asked_for() {
    let mut s = Stage::phone(UPRIGHT);
    s.click_row("1.2");
    assert!(s.sees("Overture"), "the list is still there");
    s.commands();
    s.click("Put on standby");
    let rain = s.cues()[1];
    assert_eq!(s.commands(), [Command::Standby(rain)]);
    s.click("Edit");
    assert!(s.sees("Number"));
    s.click("Close the details");
    assert!(s.sees("Overture"));
}

#[test]
fn u18_the_list_stays_where_it_is_when_a_row_is_selected() {
    let mut s = Stage::phone(UPRIGHT);
    let at = s.row("2.3").rect().center();
    s.h.hover_at(at);
    s.h.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    s.h.run_steps(20);
    let before = s.row("2.4").rect();
    assert!(before.center().y < at.y, "it was scrolled");
    s.click_row("2.4");
    assert_eq!(s.row("2.4").rect().min, before.min);
}

#[test]
fn u18_what_is_added_is_seen() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        let files = vec!["/New.wav".into()];
        s.h.state_mut().add_files(files, Place::List);
        s.settle();
        let last = s.h.state().view.show.cues.last().unwrap().number.clone();
        let row = s.row(&last).rect();
        for control in s.controls() {
            assert!(!row.intersects(control), "{row} on {size}");
        }
        let seen = s.h.ctx.content_rect();
        assert!(seen.contains_rect(row), "{row} on {size}");
    }
}

#[test]
fn u19_a_finger_that_scrolls_fires_nothing() {
    let mut s = Stage::phone(UPRIGHT);
    let cue = NewCue::new(
        "Door",
        CueKind::Wait(fl_model::WaitCue { duration_ms: 1000 }),
    );
    let add = Edit::AddButton {
        index: 0,
        cue,
        page: String::new(),
    };
    s.live.apply(Command::Edit(add), s.now, &s.config);
    s.tell();
    s.settle();
    s.click("Show or hide the panel");
    s.commands();
    let at = s.h.get_by_label_contains("Fire Door").rect().center();
    s.h.drag_at(at);
    s.settle();
    s.h.hover_at(at + vec2(0.0, 90.0));
    s.settle();
    s.h.drop_at(at + vec2(0.0, 90.0));
    s.settle();
    assert_eq!(s.commands(), []);
    s.h.get_by_label_contains("Fire Door").click();
    s.settle();
    assert_eq!(s.commands().len(), 1);
}

#[test]
fn u19_a_finger_does_not_drag_a_row() {
    let mut s = Stage::phone(UPRIGHT);
    let names = s.names();
    let from = s.row("1.1").rect().center();
    s.h.drag_at(from);
    s.settle();
    s.h.hover_at(from + vec2(0.0, 150.0));
    s.settle();
    s.h.drop_at(from + vec2(0.0, 150.0));
    s.settle();
    assert_eq!(s.names(), names);
    assert_eq!(s.commands(), []);
    assert!(s.row("1.1").rect().height() >= 48.0);
}

#[test]
fn n5_the_shows_that_the_application_keeps() {
    let mut s = Stage::phone(UPRIGHT);
    s.h.state_mut().keeps_shows = true;
    s.settle();
    s.click("Menu");
    assert!(!s.sees("Save as…"));
    s.click("Open…");
    assert!(s.asked.contains(&Request::OpenShow));
    let shelved = |name: &str| fl_store::Shelved {
        name: name.into(),
        path: format!("/{name}/show.fshow").into(),
        changed: std::time::SystemTime::UNIX_EPOCH,
    };
    let (winter, summer) = (shelved("Winter"), shelved("Summer"));
    let shows = vec![winter.clone(), summer.clone()];
    s.h.state_mut().set_shows(shows, Some(winter.path));
    s.settle();
    s.fits("shows");
    assert!(s.sees("open now"));
    // Deleting is asked twice.
    s.click("Delete Summer");
    assert!(!s.asked.iter().any(|r| matches!(r, Request::DeleteShow(_))));
    s.click("Delete Summer");
    assert!(s.asked.contains(&Request::DeleteShow(summer.path.clone())));
    s.click("Cancel");
    s.click("Open Summer");
    let open = Request::Engine(ToEngine::Open(summer.path));
    assert!(s.asked.contains(&open));
    assert!(s.sees("Overture"));
    // One that is brought is seen when it is open.
    s.h.state_mut().set_shows(Vec::new(), None);
    s.settle();
    assert!(!s.sees("1.2 Rain"));
    let brought = ToInterface::Show(ShowView {
        id: "brought".into(),
        show: s.h.state().view.show.clone(),
        patch: Arc::default(),
        path: Some("/brought/show.fshow".into()),
    });
    s.h.state_mut().receive(brought, 0.0);
    s.settle();
    assert!(s.sees("1.2 Rain"));
}

#[test]
fn n8_back_goes_one_step_at_a_time() {
    let mut s = Stage::phone(UPRIGHT);
    s.click_row("1.1");
    s.click("Edit");
    s.click("Configure…");
    for seen in ["Notes", "Overture", "Overture"] {
        assert!(s.h.state_mut().back());
        s.settle();
        assert!(s.sees(seen));
    }
    assert!(!s.h.state_mut().back());
}

/// The show of another computer, on this device.
fn controlling(touch: bool) -> Stage {
    let mut s = match touch {
        true => Stage::phone(vec2(400.0, 860.0)),
        false => Stage::new(),
    };
    s.h.state_mut().view.controls = Some("Desk".into());
    s.settle();
    s
}

#[test]
fn r70_the_other_computer_is_chosen_when_nothing_sounds_here() {
    let mut s = Stage::new();
    s.click("Show: Winter");
    s.click("Control another computer…");
    assert!(s.h.get_by_label("Connect").accesskit_node().is_disabled());
    for (field, text) in [("Address", "10.0.0.2"), ("Code", "abcd efgh jkmn pqrs")] {
        s.field(field).click();
        s.settle();
        s.field(field).type_text(text);
        s.settle();
    }
    s.click("Connect");
    let asked = Request::Control("10.0.0.2".into(), "abcd efgh jkmn pqrs".into());
    assert!(s.asked.contains(&asked), "{:?}", s.asked);
    assert!(s.sees("Looking for it…"));
    s.h.state_mut().set_reached(Some(RemoteError::Code));
    s.settle();
    assert!(s.sees("The code is not that one."));
    // Something sounds.
    s.commands();
    s.click("GO");
    assert!(s.sees("Something sounds here."));
    assert!(s.h.get_by_label("Connect").accesskit_node().is_disabled());
}

#[test]
fn r67_the_show_of_another_computer_is_fired_and_not_edited() {
    for touch in [false, true] {
        let mut s = controlling(touch);
        for hidden in ["Settings", "Outputs", "Add", "Show mode", "Rehearsal mode"] {
            assert!(s.h.query_by_label(hidden).is_none(), "{hidden}");
        }
        s.commands();
        s.click("GO");
        assert_eq!(s.commands(), [GO]);
        // It is locked, though the other one is in rehearsal.
        s.click_row("1.2 Rain");
        s.commands();
        s.key(Key::Delete);
        assert_eq!(s.commands(), []);
        if touch {
            s.click("Menu");
            assert!(s.sees("Controlling Desk"));
            s.key(Key::Escape);
        }
        s.click("Play here");
        assert!(s.asked.contains(&Request::PlayHere));
    }
}

#[test]
fn r69_a_lost_computer_is_told_until_it_is_back() {
    let mut s = controlling(false);
    s.h.state_mut().set_link(Link::Lost);
    s.settle();
    assert!(s.sees("No connection with the other computer"));
    // It may be sounding there.
    assert!(!s.sees("NOTHING IS SOUNDING"));
    assert!(s.sees("WHAT SOUNDS THERE IS NOT KNOWN"));
    s.h.state_mut().set_link(Link::Ready);
    s.settle();
    assert!(!s.sees("No connection"));
    assert!(!s.sees("another one started"), "it is not the engine here");
}

#[test]
fn r66_the_settings_show_how_to_enter() {
    let mut s = Stage::new();
    s.settings("Control from another device");
    s.reach("Let a phone or another computer control this show");
    assert!(s.config.remote.on);
    let code: Code = "ABCD-EFGH-JKMN-PQRS".parse().unwrap();
    let status = RemoteStatus {
        addresses: vec!["10.0.0.2".into()],
        code: Some(code),
        error: None,
        devices: vec!["Phone".into()],
    };
    s.send(ToInterface::Remote(status));
    s.settle();
    for text in ["10.0.0.2", "ABCD-EFGH-JKMN-PQRS", "Connected: Phone"] {
        assert!(s.sees(text), "{text}");
    }
    s.reach("New code");
    let renew = Request::Engine(ToEngine::RenewCode);
    assert!(s.asked.contains(&renew));
}

#[test]
fn r68_an_order_that_came_too_late_is_told() {
    let mut s = controlling(false);
    s.notice(LinkNotice::TooLate);
    assert!(s.sees("Your order arrived too late and was not done"));
}

#[test]
fn r50_the_channels_of_a_file_are_chosen() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    s.configure("1.1 Overture", "Level and outputs");
    assert!(!s.sees("Choose the channels of the file"), "it is stereo");
    let six = FileInfo {
        cue,
        secs: Some(200.0),
        channels: Some(6),
        error: None,
        stamp: None,
    };
    s.send(ToInterface::Files(vec![six.clone()]));
    s.settle();
    let chosen = |s: &Stage| match &s.live.show().cue(cue).unwrap().kind {
        CueKind::Audio(audio) => audio.channels.as_deref().cloned(),
        other => panic!("{other:?}"),
    };
    s.reach("Choose the channels of the file");
    assert_eq!(chosen(&s), Some(Channels::default()));
    for name in ["Left 1", "Left 5", "Right 2", "Right 6", "Right 3"] {
        s.reach(name);
    }
    let wanted = Channels {
        left: vec![4],
        right: vec![2, 5],
    };
    assert_eq!(chosen(&s), Some(wanted.clone()));
    assert!(!s.sees("Some of these channels are not in the file"));
    // Its waveform is that of what it plays.
    let subject = Subject {
        channels: Some(wanted),
        ..whole("/Overture.wav")
    };
    assert_eq!(s.wanted().unwrap().first, Some(subject));
}

#[test]
fn r50_a_choice_that_does_not_fit_is_said_and_can_be_taken_away() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    let mut new = s.live.show().cue(cue).unwrap().clone();
    if let CueKind::Audio(audio) = &mut new.kind {
        audio.channels = Some(Box::new(Channels {
            left: vec![4],
            right: vec![5],
        }));
    }
    let edit = Command::Edit(Edit::UpdateCue(new));
    s.live.apply(edit, s.now, &Config::default());
    s.tell();
    s.settle();
    s.configure("1.1 Overture", "Level and outputs");
    assert!(s.sees("Some of these channels are not in the file"));
    assert!(
        s.h.state()
            .view
            .problems
            .contains(&Problem::ChannelsIgnored(cue))
    );
    s.reach("Choose the channels of the file");
    let CueKind::Audio(audio) = &s.live.show().cue(cue).unwrap().kind else {
        panic!("another kind")
    };
    assert_eq!(audio.channels, None);
}

#[test]
fn r71_each_file_is_analysed_once_in_the_order_of_the_show() {
    let mut show = show(1);
    let again = AudioCue::new("/Overture.wav".into(), &show);
    show.push(NewCue::new("Again", CueKind::Audio(again)));
    let mut other = AudioCue::new("/Rain.wav".into(), &show);
    other.channels = Some(Box::new(Channels {
        left: vec![1],
        right: vec![1],
    }));
    let channels = other.channels.as_deref().cloned();
    show.push(NewCue::new("One side", CueKind::Audio(other)));
    let s = Stage::with(show);
    let wanted = s.wanted().unwrap();
    let rest = ["/Overture.wav", "/Rain.wav", "/Thunder1.wav"].map(whole);
    let side = Subject {
        channels,
        ..whole("/Rain.wav")
    };
    assert_eq!((&wanted.first, wanted.waits), (&None, false));
    assert_eq!(wanted.rest, [&rest[..], &[side]].concat());
}

#[test]
fn r71_a_file_that_cannot_be_read_is_not_analysed_until_it_can() {
    let mut s = Stage::new();
    let info = |cue, error: Option<&str>| FileInfo {
        cue,
        secs: Some(200.0),
        channels: Some(2),
        error: error.map(str::to_owned),
        stamp: None,
    };
    let cue = s.cues()[0];
    s.asked.clear();
    s.send(ToInterface::Files(vec![info(cue, Some("not there"))]));
    s.settle();
    assert_eq!(s.wanted().unwrap().rest, []);
    s.send(ToInterface::Files(vec![info(cue, None)]));
    s.settle();
    assert_eq!(s.wanted().unwrap().rest, [whole("/Overture.wav")]);
}

#[test]
fn r71_the_files_of_another_computer_are_not_analysed() {
    let mut s = Stage::new();
    s.h.state_mut().view.controls = Some("Booth".into());
    s.asked.clear();
    s.tell();
    s.settle();
    assert_eq!(s.wanted(), None);
}

#[test]
fn r72_in_show_nothing_is_read_while_something_sounds() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.settle();
    assert!(!s.wanted().unwrap().waits, "in rehearsal it goes on");
    s.click("Show mode");
    assert!(s.wanted().unwrap().waits);
    s.key(Key::Escape);
    s.key(Key::Escape);
    let voices = s.live.voices().iter().map(|voice| voice.id);
    for voice in voices.collect::<Vec<_>>() {
        s.live
            .on_event(Event::VoiceEnded(voice), s.now, &s.config.clone());
    }
    s.tell();
    s.settle();
    assert!(!s.wanted().unwrap().waits);
}

#[test]
fn u20_the_waveform_is_wherever_the_cue_is() {
    let mut s = Stage::new();
    let audio = AudioCue::new("/Bell.wav".into(), s.live.show());
    let cue = NewCue::new("Bell", CueKind::Audio(audio));
    let index = usize::MAX;
    let add = Command::Edit(Edit::AddButton {
        index,
        cue,
        page: String::new(),
    });
    s.live.apply(add, s.now, &Config::default());
    let bell = s.live.show().panel[0].cue.id;
    let files = s.cues().into_iter().chain([bell]).map(|cue| FileInfo {
        cue,
        secs: Some(200.0),
        channels: Some(2),
        error: None,
        stamp: None,
    });
    s.send(ToInterface::Files(files.collect()));
    s.tell();
    s.settle();
    assert_eq!(s.waves(), [], "nothing is known yet");

    s.analysed("/Overture.wav");
    let [standby] = s.waves()[..] else {
        panic!("{:?}", s.waves());
    };
    assert!(standby.bottom() < s.row("1.1 Overture").rect().top());
    s.analysed("/Bell.wav");
    assert_eq!(s.waves().len(), 2, "and its button");

    s.key(Key::Space);
    s.settle();
    // The standby is another one, not known yet.
    assert_eq!(s.waves().len(), 2, "{:?}", s.waves());
    let bar = s.place("Position of 1.1 Overture");
    let mut waves = s.waves().into_iter();
    assert!(waves.any(|wave| wave.intersects(bar) && wave.width() > 0.9 * bar.width()));
}

impl Stage {
    fn level(&self, cue: CueId) -> f32 {
        match &self.live.show().cue(cue).unwrap().kind {
            CueKind::Audio(audio) => audio.level.db(),
            other => panic!("{other:?}"),
        }
    }

    /// The cues that were going to be measured last.
    fn measures(&self) -> Vec<Measure> {
        let mut asked = self.asked.iter().rev();
        let last = asked.find_map(|request| match request {
            Request::Measure(measures) => Some(measures.clone()),
            _ => None,
        });
        last.unwrap_or_default()
    }

    fn undo(&mut self) {
        self.live.apply(Command::Undo, self.now, &Config::default());
        self.tell();
        self.settle();
    }
}

#[test]
fn r73_a_cue_is_trimmed_to_where_it_sounds() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    s.click_row("1.1 Overture");
    for _ in 0..5 {
        s.h.step();
    }
    s.reach("Trim silences");
    assert!(s.sees("One could not be measured"), "it is not known yet");
    s.analysed("/Overture.wav");
    s.reach("Trim silences");
    let part = s.part(cue);
    assert_eq!((part.from_ms, part.to_ms), (10_000, Some(190_000)));
    assert!(s.sees("One cue was trimmed"));
    s.reach("Trim silences");
    assert!(s.sees("There were no silences to trim"));
    s.undo();
    assert_eq!(s.part(cue), fl_model::Part::default());
}

#[test]
fn r74_the_levels_of_a_show_are_matched_in_one_step() {
    let mut s = Stage::new();
    let cues = s.cues();
    s.click("Show: Winter");
    s.click("Match the levels of all");
    let measures = s.measures();
    assert_eq!(measures.len(), cues.len());
    assert!(s.sees("Measuring how loud they are: 0 of 4"));
    // One changes meanwhile: its measure is of no use.
    let mut new = s.live.show().cue(cues[1]).unwrap().clone();
    if let CueKind::Audio(audio) = &mut new.kind {
        audio.part.from_ms = 5000;
    }
    let edit = Command::Edit(Edit::UpdateCue(new));
    s.live.apply(edit, s.now, &Config::default());
    s.tell();
    let loud = [
        Ok(Some((-20.0, -10.0))),
        Ok(Some((-20.0, -10.0))),
        Err("no disk".to_owned()),
        Ok(Some((-10.0, -0.5))),
    ];
    for (what, loud) in measures.into_iter().zip(loud) {
        s.h.state_mut().set_measured(what, loud);
    }
    s.settle();
    assert!(s.sees("4 of 4"));
    s.h.state_mut().end_measuring();
    s.settle();
    let levels: Vec<f32> = cues.iter().map(|cue| s.level(*cue)).collect();
    assert_eq!(levels, [4.0, 0.0, 0.0, -6.0]);
    assert!(s.sees("The levels of 2 cues changed"));
    assert!(s.sees("One could not be measured"));
    s.undo();
    assert!(cues.iter().all(|cue| s.level(*cue) == 0.0));
}

#[test]
fn r75_a_scene_measures_its_own_cues_and_show_stops_it() {
    let mut s = Stage::new();
    s.click_row("1 Arrival");
    for _ in 0..5 {
        s.h.step();
    }
    s.reach("Match level");
    let cues: Vec<CueId> = s.measures().iter().map(|what| what.cue).collect();
    assert_eq!(cues, s.cues()[..2]);
    s.click("Show mode");
    assert!(s.asked.contains(&Request::StopMeasuring));
    for what in s.measures() {
        s.h.state_mut().set_measured(what, Ok(Some((-20.0, -10.0))));
    }
    s.h.state_mut().end_measuring();
    s.settle();
    assert_eq!(s.level(s.cues()[0]), 0.0);
}

#[test]
fn r75_it_can_be_stopped_by_hand() {
    let mut s = Stage::new();
    s.click("Show: Winter");
    s.click("Match the levels of all");
    s.h.get_by_role_and_label(Role::Button, "Stop").click();
    s.settle();
    assert!(s.asked.contains(&Request::StopMeasuring));
    assert!(!s.sees("Measuring how loud"));
}

#[test]
fn u21_the_end_of_a_cue_is_told() {
    let mut s = Stage::new();
    s.key(Key::Space);
    let ending = "about to end";
    assert!(!s.sees(ending));
    s.position = 189.9;
    s.tell();
    s.settle();
    assert!(!s.sees(ending));
    s.position = 190.1;
    s.tell();
    s.settle();
    assert!(s.sees("1.1 Overture, -00:10, about to end"));
    // One in a loop with no end has none.
    s.looping = Looping::Yes;
    s.tell();
    s.settle();
    assert!(!s.sees(ending));
    s.looping = Looping::Leaving;
    s.tell();
    s.settle();
    assert!(s.sees(ending));
    let mut config = s.config.clone();
    config.interface.end_warning_secs = 0;
    s.send(ToInterface::Config(Box::new(config)));
    s.settle();
    assert!(!s.sees(ending));
}

#[test]
fn u22_an_output_that_went_over_says_so_until_it_is_cleared() {
    let mut s = Stage::new();
    assert!(!s.sees("Highest peak"));
    s.peaks = vec![0.5, 1.2];
    s.tell();
    s.settle();
    s.peaks = vec![0.0, 0.0];
    s.tell();
    for _ in 0..50 {
        s.settle();
    }
    assert!(s.sees("Main went over full scale: +1.6 dB"));
    s.h.get_by_label_contains("went over").click();
    s.settle();
    assert!(!s.sees("went over"));
    s.peaks = vec![0.5, 0.5];
    s.tell();
    s.settle();
    assert!(s.sees("Highest peak of Main: -6.0 dB"));
}

#[test]
fn u22_the_highest_peak_fits_on_a_phone() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.peaks = vec![1.2, 1.2];
        s.tell();
        s.settle();
        let peak = s.h.get_by_label_contains("went over").rect();
        let meter = s.h.get_by_role(Role::Meter).rect();
        assert!(!peak.intersects(meter), "{peak} {meter} on {size}");
        assert!(peak.right() <= size.x && peak.bottom() <= size.y, "{peak}");
    }
}

#[test]
fn r76_the_level_of_an_output_changes_also_in_show() {
    let mut s = Stage::new();
    s.click("Show mode");
    s.click("Outputs");
    let output = s.live.show().outputs[0].id;
    let slider =
        s.h.get_by_role_and_label(Role::Slider, "Level on this computer");
    slider.focus();
    s.settle();
    s.key(Key::ArrowLeft);
    assert!(s.patch.level(output).db() < 0.0);
    assert_eq!(s.patch.route(output), None);
}

#[test]
fn u57_the_mixer_has_a_strip_for_each_output() {
    let mut s = Stage::new();
    let add = Edit::AddOutput {
        name: "Effects".into(),
        layout: Layout::Stereo,
    };
    s.live.apply(Command::Edit(add), s.now, &s.config);
    s.tell();
    s.settle();
    // Also in Show, where a room with an audience asks for it.
    s.click("Show mode");
    s.click("Mixer");
    let outputs: Vec<_> = s.live.show().outputs.iter().map(|o| o.id).collect();
    s.click("Mute Effects");
    assert!(s.patch.is_muted(outputs[1]) && !s.patch.is_muted(outputs[0]));
    assert!(s.sees("Effects: muted"), "the strip at the bottom says so");
    let fader = s.h.get_by_role_and_label(Role::Slider, "Level of Main");
    let rect = fader.rect();
    assert!(rect.height() > 2.0 * rect.width(), "{rect}");
    // Up is louder. A press alone moves nothing.
    let from = rect.center();
    s.h.drag_at(from);
    s.h.step();
    s.settle();
    assert_eq!(s.patch.level(outputs[0]).db(), 0.0);
    s.h.hover_at(from + vec2(0.0, 40.0));
    s.settle();
    s.h.drop_at(from + vec2(0.0, 40.0));
    s.settle();
    let low = s.patch.level(outputs[0]).db();
    assert!(low < -2.0, "{low}");
    // GO and the keys go on.
    s.key(Key::Space);
    assert_eq!(s.live.voices().len(), 1);
    s.click("Mute Effects");
    assert_eq!(s.patch.level(outputs[1]), Level::UNITY);
    assert!(!s.patch.is_muted(outputs[1]));
}

#[test]
fn u57_the_mixer_fits_on_a_phone() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.click("Menu");
        s.click("Mixer");
        let mute = s.h.get_by_label("Mute Main").rect();
        assert!(mute.right() <= size.x && mute.height() >= 40.0, "{mute}");
    }
}

#[test]
fn r164_a_controller_is_taught_for_each_output() {
    let mut s = Stage::new();
    s.config.control.midi = true;
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    s.settings("Control from outside");
    assert!(s.sees("Level of 1 Main") && s.sees("Mute of 1 Main"));
}

#[test]
fn r77_an_output_is_tried_only_in_rehearsal() {
    let mut s = Stage::new();
    s.click("Outputs");
    let output = s.live.show().outputs[0].id;
    s.reach("Try Main with a tone");
    assert_eq!(s.tone, Some(output));
    s.tell();
    s.settle();
    s.reach("Stop the tone of Main");
    assert_eq!(s.tone, None);
    s.tell();
    s.click("Show mode");
    s.reach("Try Main with a tone");
    assert_eq!(s.tone, None);
}

impl Stage {
    fn page_of(&self, cue: CueId) -> String {
        self.live.show().button(cue).unwrap().page.clone()
    }

    fn set_page(&mut self, cue: CueId, page: &str) {
        let edit = Edit::UpdateButton {
            cue,
            key: String::new(),
            again: Again::Restart,
            page: page.into(),
        };
        self.live
            .apply(Command::Edit(edit), self.now, &Config::default());
        self.tell();
        self.settle();
    }

    /// Drops a file, and the pointer is seen there later, or never.
    fn drop_file(&mut self, at: Option<egui::Pos2>) -> Option<Place> {
        self.asked.clear();
        // Absolute on every system: `/new.wav` is not on Windows.
        let path = std::env::temp_dir().join("new.wav");
        let file: egui::DroppedFileHandle = Arc::new(Dropped(path.clone()));
        self.h.input_mut().dropped_files.push(file);
        self.settle();
        if let Some(at) = at {
            self.h.hover_at(at);
            self.settle();
        } else {
            for _ in 0..3 {
                self.settle();
            }
        }
        self.asked.iter().find_map(|request| match request {
            Request::Add(files, place) => {
                assert_eq!(files, std::slice::from_ref(&path));
                Some(*place)
            }
            _ => None,
        })
    }
}

#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        Err("it is only its name".into())
    }
}

#[test]
fn r80_a_new_page_takes_the_new_buttons_and_the_others_stay() {
    let mut s = Stage::new();
    let horn = s.button("Horn");
    assert!(s.sees("Page of the panel: Page 1"));
    s.click("New page");
    assert!(s.sees("Page of the panel: Page 2"));
    assert!(!s.sees("Fire Horn"), "the new one is empty");
    s.h.state_mut()
        .add_files(vec!["/Bell.wav".into()], Place::Panel);
    s.settle();
    let bell = s.live.show().panel[1].cue.id;
    assert_eq!(s.page_of(bell), "Page 2");
    assert_eq!(s.page_of(horn), "");
    assert!(s.sees("Fire Bell"));
    s.click("Page of the panel: Page 1");
    assert!(s.sees("Fire Horn") && !s.sees("Fire Bell"));
}

#[test]
fn r80_a_page_is_renamed_and_goes_with_its_last_button() {
    let mut s = Stage::new();
    let (horn, bell) = (s.button("Horn"), s.button("Bell"));
    s.set_page(bell, "Storm");
    s.click("Page of the panel: Storm");
    s.click("Rename the page");
    s.field("Name of the page").focus();
    s.settle();
    s.field("Name of the page").type_text(" at sea");
    s.settle();
    s.key(Key::Enter);
    s.settle();
    assert_eq!(s.page_of(bell), "Storm at sea");
    assert!(s.sees("Fire Bell"), "it is still seen");
    // Its last button goes to the other: the one that is left is seen.
    s.set_page(bell, "");
    assert!(!s.sees("Page of the panel: Storm at sea"));
    assert!(s.sees("Fire Horn") && s.sees("Fire Bell"));
    let _ = horn;
}

#[test]
fn u54_the_pages_are_turned_with_keys_and_deleted_whole() {
    let mut s = Stage::new();
    let (horn, bell) = (s.button("Horn"), s.button("Bell"));
    s.set_page(bell, "Storm");
    assert!(s.sees("Fire Horn") && !s.sees("Fire Bell"));
    s.key(Key::PageDown);
    assert!(s.sees("Fire Bell") && !s.sees("Fire Horn"));
    s.key(Key::PageDown);
    assert!(s.sees("Fire Horn"), "after the last one, the first");
    s.key(Key::PageUp);
    assert!(s.sees("Fire Bell"));
    // Not while it sounds.
    let delete = "Delete the page and its buttons";
    s.click("Fire Bell");
    s.click(delete);
    assert!(s.live.show().button(bell).is_some());
    s.live.apply(Command::Panic, s.now, &s.config);
    s.tell();
    s.settle();
    s.click(delete);
    assert!(s.live.show().button(bell).is_none());
    assert!(s.live.show().button(horn).is_some());
    assert!(s.sees("Fire Horn"));
    // The only one that is left stays.
    s.click(delete);
    assert!(s.live.show().button(horn).is_some());
    s.live.apply(Command::Undo, s.now, &s.config);
    assert!(s.live.show().button(bell).is_some(), "one step");
}

#[test]
fn u56_a_group_folds_and_says_what_it_hides() {
    let mut s = Stage::with(show(3));
    let cues = s.cues();
    let ids = vec![cues[2], cues[3]];
    s.live.apply(
        Command::Edit(Edit::Gather {
            cues: ids,
            group: NewCue::new("Storm", CueKind::Group(GroupCue::default())),
        }),
        s.now,
        &s.config,
    );
    s.tell();
    s.settle();
    let rows = |s: &Stage, name: &str| s.sees(name);
    assert!(rows(&s, "Thunder1") && rows(&s, "Thunder2"));
    // The arrow is where the kind of the others is.
    let group = s.live.show().cues[2].id;
    let number = s.live.show().cues[2].number.clone();
    let start = format!("{number} Storm");
    let start = start.trim();
    let arrow = s.row(start).rect().left_center() + vec2(113.0, 0.0);
    s.h.hover_at(arrow);
    for pressed in [true, false] {
        s.h.event(egui::Event::PointerButton {
            pos: arrow,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    s.settle();
    assert!(!s.sees("Thunder1") && !s.sees("Thunder2"));
    assert!(s.sees("folded") && s.sees("Thunder3"));
    // GO fires the same, and the row says that something in it sounds.
    s.live.apply(Command::Standby(group), s.now, &s.config);
    s.live.apply(GO, s.now, &s.config);
    s.tell();
    s.settle();
    let row = s.row(start).accesskit_node().label().unwrap();
    assert!(row.contains("sounding"), "{row}");
    // What is added in it is seen.
    s.click_row(start);
    s.h.state_mut()
        .add_files(vec!["/Wind.wav".into()], Place::List);
    s.settle();
    assert!(s.sees("Wind") && s.sees("Thunder1"));
    let wind = s.live.show().cues.iter().find(|cue| cue.name == "Wind");
    assert_eq!(s.live.show().holder(wind.unwrap().id), Some(group));
}

/// A window with room for the column.
fn large(panel: bool) -> Stage {
    let mut s = Stage::on(show(12), vec2(1440.0, 860.0), false);
    if panel {
        s.button("Horn");
    }
    s
}

#[test]
fn u55_what_sounds_is_at_the_right_and_nothing_moves() {
    for panel in [false, true] {
        let mut s = large(panel);
        let (row, title) = ("1.1 Overture", "NOTHING IS SOUNDING");
        let before = (s.row(row).rect(), s.h.get_by_label("GO").rect());
        let column = s.h.get_by_label(title).rect();
        assert!(column.left() > s.row(row).rect().right());
        s.key(Key::Space);
        assert_eq!((s.row(row).rect(), s.h.get_by_label("GO").rect()), before);
        let screen = s.h.ctx.content_rect();
        for name in [
            "Pause 1.1 Overture",
            "Repeat 1.1 Overture once when it ends",
            "Stop 1.1 Overture",
        ] {
            let button = s.h.get_by_label(name).rect();
            assert!(button.left() > column.left() - 1.0, "{name}");
            assert!(screen.contains_rect(button), "{name}");
        }
        assert!(s.sees("01:20 / 03:20"));
        // The outputs are under all of it.
        let meters = s.h.get_all_by_role(Role::Meter).map(|node| node.rect());
        let lowest = meters.map(|rect| rect.top()).fold(0.0, f32::max);
        assert!(lowest > s.h.get_by_label("Stop 1.1 Overture").rect().bottom());
        s.commands();
        s.click("Stop 1.1 Overture");
        let cue = s.cues()[0];
        assert_eq!(s.commands(), [Command::StopCue(cue)]);
    }
}

#[test]
fn u55_the_cards_do_not_cover_one_another() {
    let mut s = large(false);
    s.key(Key::Space);
    s.now += Duration::from_secs(2);
    s.key(Key::Space);
    let stop = |name: &str| s.h.get_by_label(name).rect().top();
    let (first, second) = (stop("Stop 1.1 Overture"), stop("Stop 1.2 Rain"));
    // A whole card is 114 points high, and 6 apart from the next one.
    assert_eq!((second - first).abs(), 120.0);
}

#[test]
fn u49_a_button_is_edited_from_its_menu_and_nothing_on_it_is_not_to_fire() {
    for touch in [false, true] {
        let mut s = Stage::on(show(2), vec2(1440.0, 860.0), touch);
        let horn = s.button("Horn");
        s.settle();
        s.commands();
        let place = s.h.get_by_label_contains("Fire Horn").rect();
        // The menu fires nothing, neither when it opens nor when it is used.
        s.panel_menu("Horn", "Details…");
        assert_eq!(s.commands(), [], "touch: {touch}");
        assert_eq!(s.field("Name").value().as_deref(), Some("Horn"));
        // Also its corner fires it.
        let corner = place.right_top() + vec2(-12.0, 12.0);
        s.press(corner, true);
        s.press(corner, false);
        assert_eq!(s.commands(), [Command::Press(horn)], "touch: {touch}");
    }
}

#[test]
fn u49_a_finger_that_stays_on_a_button_opens_its_menu_and_does_not_fire_it() {
    let mut s = Stage::on(show(2), vec2(1440.0, 860.0), true);
    s.button("Horn");
    s.settle();
    s.commands();
    let at = s.h.get_by_label_contains("Fire Horn").rect().center();
    let touch = |s: &mut Stage, phase| {
        s.h.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos: at,
            force: None,
        });
        s.press(at, phase == egui::TouchPhase::Start);
    };
    touch(&mut s, egui::TouchPhase::Start);
    for _ in 0..90 {
        s.h.step();
    }
    touch(&mut s, egui::TouchPhase::End);
    assert!(s.sees("Details…"));
    assert_eq!(s.commands(), []);
}

#[test]
fn u49_the_buttons_get_smaller_until_all_of_them_are_seen() {
    for (wide, count) in [(1440.0, 18), (1920.0, 30)] {
        let mut s = Stage::on(show(2), vec2(wide, 860.0), false);
        let mut sizes = Vec::new();
        for n in 0..count {
            s.button(&format!("Sound {n:02}"));
            s.settle();
            let one = s.h.get_by_label_contains("Fire Sound 00").rect();
            sizes.push(one.size());
        }
        let (first, last) = (sizes[0], sizes[count - 1]);
        assert!(first.x < 160.0 && first.y <= 84.0, "{sizes:?}");
        assert!(last.x >= 100.0 && last.y >= 56.0, "{sizes:?}");
        assert!(last.y < first.y, "{sizes:?}");
        // One more never makes them wider.
        let mut steps = sizes.windows(2);
        assert!(steps.all(|two| two[1].x <= two[0].x + 0.5), "{sizes:?}");
        let end = format!("Fire Sound {:02}", count - 1);
        let end = s.h.get_by_label_contains(&end).rect();
        let lowest = s.h.ctx.content_rect().bottom() - 46.0;
        assert!(end.bottom() < lowest, "without moving them: {end}");
    }
}

/// The words of the last picture that a line cuts in two.
fn cut_words(shape: &egui::Shape, found: &mut Vec<String>) {
    match shape {
        egui::Shape::Vec(all) => all.iter().for_each(|one| cut_words(one, found)),
        egui::Shape::Text(text) => {
            let rows = &text.galley.rows;
            let cut = rows.iter().rev().skip(1).any(|row| {
                let last = row.glyphs.last().map_or(' ', |glyph| glyph.chr);
                !row.ends_with_newline && last.is_alphanumeric()
            });
            if cut {
                found.push(text.galley.text().to_owned());
            }
        }
        _ => {}
    }
}

#[test]
fn u5_the_names_of_the_stops_are_inside_of_them() {
    for locale in LOCALES {
        for size in SCREENS {
            let mut s = Stage::phone(size);
            s.config.interface.language = locale.tag.into();
            s.send(ToInterface::Config(Box::new(s.config.clone())));
            s.settle();
            let tr = fl_app::ui::i18n::I18n::new(locale.tag);
            for name in ["fade-stop", "panic"].map(|key| tr.t(key)) {
                let button = s.h.get_by_label(&name).rect();
                let mut shapes = s.h.output().shapes.iter();
                let text = shapes.find_map(|one| painted(&one.shape, &name)).unwrap();
                assert!(
                    button.contains_rect(text),
                    "{name} on {size}: {text} in {button}"
                );
            }
        }
    }
}

#[test]
fn u5_no_word_is_cut_in_two() {
    let of = |tag: &'static str| {
        let mut found = Vec::new();
        for size in [vec2(1440.0, 860.0), vec2(1200.0, 820.0), vec2(390.0, 844.0)] {
            let mut s = Stage::on(show(12), size, size.x < 500.0);
            s.config.interface.language = tag.into();
            s.send(ToInterface::Config(Box::new(s.config.clone())));
            s.settle();
            for shape in &s.h.output().shapes {
                cut_words(&shape.shape, &mut found);
            }
        }
        found
    };
    std::thread::scope(|threads| {
        let all = LOCALES.iter().map(|locale| locale.tag);
        let all: Vec<_> = all.map(|tag| threads.spawn(move || of(tag))).collect();
        let found = all.into_iter().flat_map(|one| one.join().unwrap());
        assert_eq!(found.collect::<Vec<_>>(), Vec::<String>::new());
    });
}

#[test]
fn u55_the_details_have_room_or_a_window() {
    // Beside the list, without the panel.
    let mut s = large(false);
    s.click_row("1.2 Rain");
    s.settle();
    let details = s.field("Name").rect();
    assert!(details.left() > s.row("1.2 Rain").rect().right());
    // With it, over it: the list and what sounds are seen.
    let mut s = large(true);
    let row = s.row("1.2 Rain").rect();
    s.click_row("1.2 Rain");
    s.settle();
    assert_eq!(s.row("1.2 Rain").rect(), row);
    let details = s.field("Name").rect();
    assert!(details.left() > row.right(), "{details}");
    assert!(details.right() < s.h.get_by_label("NOTHING IS SOUNDING").rect().left());
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO], "GO goes on");
}

#[test]
fn r80_a_button_moves_among_those_of_its_page() {
    let mut s = Stage::new();
    let (a, b, c) = (s.button("A1"), s.button("B1"), s.button("C1"));
    s.set_page(b, "Storm");
    s.click("Page of the panel: Page 1");
    s.h.get_by_label("Fire C1").click_secondary();
    s.settle();
    s.click("Move before");
    let order: Vec<CueId> = s.live.show().panel.iter().map(|b| b.cue.id).collect();
    assert_eq!(order, [c, a, b]);
}

#[test]
fn r81_the_keys_work_on_every_page_and_a_page_says_that_it_sounds() {
    let mut s = Stage::new();
    let (horn, bell) = (s.button("Horn"), s.button("Bell"));
    let edit = Edit::UpdateButton {
        cue: bell,
        key: "B".into(),
        again: Again::Restart,
        page: "Storm".into(),
    };
    s.live.apply(Command::Edit(edit), s.now, &Config::default());
    s.tell();
    s.settle();
    s.click("Page of the panel: Page 1");
    assert!(s.sees("Fire Horn") && !s.sees("Fire Bell"));
    s.commands();
    s.key(Key::B);
    assert_eq!(s.commands(), [Command::Press(bell)]);
    assert!(s.sees("Page of the panel: Storm, sounding"));
    let _ = horn;
}

#[test]
fn u23_files_go_to_where_they_are_dropped() {
    let mut s = Stage::new();
    s.button("Horn");
    let panel = s.h.get_by_label("Fire Horn").rect().center();
    let list = s.row("1.2 Rain").rect().center();
    assert_eq!(s.drop_file(Some(panel)), Some(Place::Panel));
    assert_eq!(s.drop_file(Some(list)), Some(Place::List));
    assert_eq!(s.drop_file(None), Some(Place::List), "it is not known");
    s.click("Show mode");
    assert_eq!(s.drop_file(Some(panel)), None, "Show takes none");
}

#[test]
fn u23_when_only_the_panel_is_seen_they_go_there() {
    let mut s = Stage::on(show(2), vec2(820.0, 820.0), false);
    s.button("Horn");
    s.click("Show or hide the panel");
    assert_eq!(s.drop_file(None), Some(Place::Panel));
}

#[test]
fn u24_the_border_of_the_panel_is_moved_and_stays() {
    let mut s = Stage::new();
    s.button("Horn");
    let border = |s: &Stage| s.h.get_by_label("Width of the panel").rect().center();
    let before = border(&s);
    s.drag(before, before - vec2(60.0, 0.0));
    s.settle();
    let after = border(&s);
    assert!((before.x - after.x - 60.0).abs() < 12.0, "{before} {after}");
    let width = s.config.interface.panel_width;
    assert!(width > 330);
    // As far as each one can be used, and no more.
    s.drag(after, egui::pos2(5.0, after.y));
    s.settle();
    assert!(border(&s).x > 540.0, "{}", border(&s));
    let at = border(&s);
    s.drag(at, egui::pos2(1195.0, at.y));
    s.settle();
    assert!(border(&s).x < 1200.0 - 330.0, "{}", border(&s));
    assert_eq!(s.config.interface.panel_width, 330);
}

#[test]
fn r78_a_file_that_changed_is_analysed_again() {
    let mut s = Stage::new();
    let cues = s.cues();
    let wanted = |s: &Stage| {
        let mut asked = s.asked.iter().rev();
        let last = asked.find_map(|request| match request {
            Request::Analyse(wanted) => Some(wanted.rest.clone()),
            _ => None,
        });
        last.unwrap()
    };
    let before = wanted(&s);
    s.asked.clear();
    let stamp = fl_link::Stamp {
        bytes: 9,
        changed: 9,
    };
    let files = cues.iter().map(|cue| FileInfo {
        cue: *cue,
        secs: Some(100.0),
        channels: Some(2),
        error: None,
        stamp: (*cue == cues[0]).then_some(stamp),
    });
    s.send(ToInterface::Files(files.collect()));
    s.settle();
    let after = wanted(&s);
    assert_ne!(before[0], after[0]);
    assert_eq!(before[1..], after[1..]);
}

/// Some languages need twice the letters of English.
#[test]
fn u25_every_language_fits_a_phone() {
    use fl_app::ui::i18n::LOCALES;
    // Each language on its own thread: one after another take half a minute.
    std::thread::scope(|threads| {
        let all = LOCALES.iter().map(|locale| locale.tag);
        let all: Vec<_> = all
            .map(|tag| threads.spawn(move || on_a_phone(tag)))
            .collect();
        let outside = all.into_iter().flat_map(|one| one.join().unwrap());
        assert_eq!(outside.collect::<Vec<_>>(), Vec::<String>::new());
    });
}

/// What is outside the screen of a phone in this language.
fn on_a_phone(tag: &'static str) -> Vec<String> {
    let texts = fl_app::ui::i18n::I18n::new(tag);
    let mut outside = Vec::new();
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.config.interface.language = tag.into();
        s.send(ToInterface::Config(Box::new(s.config.clone())));
        s.settle();
        outside.extend(s.outside(&format!("{tag}: list")));
        let controls = ["key-go", "fade-stop", "panic"].map(|key| s.rect_of(&texts.t(key)));
        for (i, control) in controls.iter().enumerate() {
            assert!(s.h.ctx.content_rect().contains_rect(*control));
            for other in &controls[i + 1..] {
                assert!(!control.intersects(*other), "{tag} on {size}");
            }
        }
        for page in ["bar-outputs", "bar-settings", "bar-check", "menu-about"] {
            s.choose_in(&texts.t("bar-menu"), &texts.t(page));
            outside.extend(s.outside(&format!("{tag}: {page}")));
            s.click(&texts.t("page-back"));
        }
    }
    outside
}

// Phase 8: running the list.

#[test]
fn r94_a_cue_is_turned_off_and_its_row_says_so() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.reach("Turned off");
    assert!(s.live.show().cues[1].off);
    let row = s.row("1.2 Rain").accesskit_node().label().unwrap();
    assert!(row.contains("turned off"), "{row}");
    assert!(s.h.query_by_label("Play 1.2 Rain").is_none());
    assert!(s.h.query_by_label("Put on standby").is_none());
    s.reach("Turned off");
    assert!(!s.live.show().cues[1].off);
}

/// Adds a jump at the end, to the first cue.
fn with_jump() -> Stage {
    let mut show = show(2);
    let target = show.cues[0].id;
    let mut jump = NewCue::new("Go to 1.1 Overture", CueKind::GoTo(GoToCue { target }));
    jump.number = "2.3".into();
    show.push(jump);
    Stage::with(show)
}

#[test]
fn u29_a_press_on_where_a_jump_leads_selects_it() {
    let mut s = with_jump();
    let row = s.row("2.3").rect();
    let text = s.row("2.3").accesskit_node().label().unwrap();
    assert!(text.contains("go to") && text.contains("→ 1.1"), "{text}");
    s.h.hover_at(pos2(row.right() - 100.0, row.center().y));
    s.h.drag_at(pos2(row.right() - 100.0, row.center().y));
    s.h.drop_at(pos2(row.right() - 100.0, row.center().y));
    s.settle();
    assert_eq!(s.field("Name").value().as_deref(), Some("Overture"));
}

#[test]
fn r107_a_jump_is_added_and_says_where_it_goes() {
    let mut s = Stage::new();
    s.click_row("2.2");
    s.click("Add");
    s.click("Go to");
    let show = s.live.show();
    let added = show.cues.last().unwrap();
    let first = show.cues[2].id;
    assert_eq!(added.kind, CueKind::GoTo(GoToCue { target: first }));
    assert_eq!(added.name, "Go to 2.1 Thunder1");
    assert!(!s.sees("Wait before it"), "it has none");
}

#[test]
fn u30_ctrl_d_duplicates_what_is_selected() {
    let mut s = Stage::new();
    s.click_row("1.2 Rain");
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    s.settle();
    assert_eq!(s.live.show().cues[2].name, "Rain");
    assert_eq!(s.live.show().cues[2].number, "1.3");
    assert_eq!(s.field("Number").value().as_deref(), Some("1.3"));
}

#[test]
fn r112_settings_go_to_every_cue_of_a_scene_in_one_step() {
    let mut s = Stage::new();
    let id = s.cues()[0];
    let mut cue = s.live.show().cue(id).unwrap().clone();
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.level = fl_model::Level::new(-7.0);
    }
    s.live
        .apply(Command::Edit(Edit::UpdateCue(cue)), s.now, &s.config);
    s.tell();
    s.click_row("1.1");
    s.reach("Copy its settings");
    s.click_row("2 Storm");
    s.reach("Paste");
    let level = |s: &Stage, n: usize| match &s.live.show().cues[n].kind {
        CueKind::Audio(audio) => audio.level.db(),
        _ => panic!("not audio"),
    };
    assert_eq!([1, 2, 3].map(|n| level(&s, n)), [0.0, -7.0, -7.0]);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    s.settle();
    assert_eq!([2, 3].map(|n| level(&s, n)), [0.0, 0.0]);
}

fn search(s: &mut Stage, text: &str) {
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::F);
    s.settle();
    s.field("Number, name, notes or file").type_text(text);
    s.settle();
}

#[test]
fn r113_a_cue_is_found_without_its_accents_and_the_standby_stays() {
    let mut show = show(2);
    let mut cue = NewCue::new(
        "Canción última",
        CueKind::Wait(fl_model::WaitCue { duration_ms: 1 }),
    );
    cue.number = "2.3".into();
    show.push(cue);
    let mut s = Stage::with(show);
    let standby = s.live.standby();
    let scene = s.scene(1);
    s.h.state_mut().fold(scene);
    s.commands();
    search(&mut s, "ULTIMA");
    assert!(s.sees("1 found"));
    s.key(Key::Enter);
    assert_eq!(s.live.standby(), standby);
    assert_eq!(s.field("Name").value().as_deref(), Some("Canción última"));
    s.row("2.3");
    assert!(s.sees("1/1"));
    assert_eq!(s.commands(), [], "GO was not pressed");
}

#[test]
fn r113_enter_goes_from_one_to_the_next_and_round() {
    let mut s = Stage::new();
    search(&mut s, "thunder");
    for expected in ["Thunder1", "Thunder2", "Thunder1"] {
        s.key(Key::Enter);
        assert_eq!(s.field("Name").value().as_deref(), Some(expected));
    }
    s.click("Close the search");
    assert!(!s.sees("found"));
}

#[test]
fn r113_a_button_of_the_panel_is_found_in_show() {
    let mut show = show(2);
    let audio = AudioCue::new("/bell.wav".into(), &show);
    show.insert_button(
        0,
        NewCue::new("Doorbell", CueKind::Audio(audio)),
        "x".into(),
    );
    let mut s = Stage::with(show);
    s.live.apply(Command::SetMode(Mode::Show), s.now, &s.config);
    s.tell();
    s.settle();
    search(&mut s, "bell");
    s.key(Key::Enter);
    assert!(s.sees("1/1"));
}

#[test]
fn u26_the_screen_says_when_the_next_cue_enters() {
    let mut s = Stage::new();
    s.click_row("1.1");
    s.choose(
        "After it",
        "At GO: it repeats until GO, and then the next one enters",
    );
    assert_eq!(s.live.show().cues[0].then, Then::AtGo);
    let row = s.row("1.1").accesskit_node().label().unwrap();
    assert!(row.contains("repeats until GO"), "{row}");
    s.looping = Looping::Yes;
    s.now += Duration::from_secs(9);
    s.key(Key::Space);
    assert!(s.sees("STANDBY, 1.2, Rain"));
    assert!(!s.sees("ENTERS"));
    s.looping = Looping::Leaving;
    s.now += Duration::from_secs(9);
    s.key(Key::Space);
    // Of 200 seconds, 80 have sounded.
    assert!(s.sees("ENTERS IN 02:00, 1.2, Rain"));
    s.now += Duration::from_secs(9);
    s.key(Key::Space);
    assert!(s.sees("STANDBY, 2.1, Thunder1"));
}

#[test]
fn u37_a_fade_says_what_it_changes_and_each_output_has_its_balance() {
    let mut show = show(1);
    let main = show.outputs[0].id;
    let side = show.add_output("Side", Layout::Stereo);
    let voice = show.add_output("Voice", Layout::Mono);
    let fade = fl_model::FadeCue {
        target: show.cues[0].id,
        level: Some(Level::OFF),
        sends: Vec::new(),
        duration_ms: 3000,
        curve: fl_model::Curve::Linear,
        stop_target: false,
    };
    show.push(NewCue::new("Away", CueKind::Fade(fade)));
    let mut s = Stage::with(show);
    let last = s.live.show().cues.len() - 1;
    let fade = |s: &Stage| match &s.live.show().cues[last].kind {
        CueKind::Fade(fade) => fade.clone(),
        _ => panic!("not a fade"),
    };
    s.click_row("Away");
    s.reach("Change the level of the cue");
    assert_eq!(fade(&s).level, None);
    assert!(s.sees("It changes nothing: choose the level of the cue or an output."));
    s.tick("Side");
    assert_eq!(fade(&s).sends, [Send::to(side)]);
    assert!(!s.sees("It changes nothing: choose the level of the cue or an output."));
    let slider = |s: &Stage, name: &str| s.has(Role::Slider, name);
    assert!(slider(&s, "Level into Side") && slider(&s, "Balance into Side"));
    s.tick("Voice");
    assert!(slider(&s, "Level into Voice") && !slider(&s, "Balance into Voice"));
    assert_eq!(fade(&s).sends, [Send::to(side), Send::to(voice)]);

    // One output has a balance too, and no level.
    let mut s = Stage::new();
    s.configure("1.1", "Level and outputs");
    assert!(slider(&s, "Balance into Main") && !slider(&s, "Level into Main"));
    assert_eq!(s.live.show().outputs[0].id, main);
}

#[test]
fn r92_what_a_cue_stops_is_chosen_and_its_row_says_so() {
    let mut s = Stage::new();
    s.configure("1.2", "What it does to the others");
    s.reach("Stop the others when it starts");
    s.reach("Those of the panel too");
    let CueKind::Audio(audio) = &s.live.show().cues[1].kind else {
        panic!("not audio");
    };
    let clears = audio.clears.unwrap();
    assert_eq!((clears.fade_ms, clears.panel), (2000, true));
    let row = s.row("1.2").accesskit_node().label().unwrap();
    assert!(row.contains("stops the others"), "{row}");
}

#[test]
fn u27_p_pauses_everything_and_then_it_goes_on() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.key(Key::P);
    assert!(s.sees("Paused: 1.1"));
    assert!(
        s.row("1.1")
            .accesskit_node()
            .label()
            .unwrap()
            .contains("paused")
    );
    s.key(Key::P);
    assert!(!s.sees("Paused: 1.1"));
    let expected = [GO, Command::PauseAll, Command::ResumeAll];
    assert_eq!(s.commands(), expected);
}

#[test]
fn u27_the_controls_of_the_pause() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.click("Pause 1.1 Overture");
    s.click("Resume 1.1 Overture");
    s.click("Pause all");
    s.commands();
    // The control and the notice.
    let resumes: Vec<_> = s.h.get_all_by_label("Resume").collect();
    assert_eq!(resumes.len(), 2);
    for resume in resumes {
        resume.click();
    }
    s.settle();
    assert_eq!(s.commands()[0], Command::ResumeAll);
    assert!(!s.live.voices()[0].paused);
}

#[test]
fn u27_with_something_sounding_the_control_pauses_the_rest() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.key(Key::P);
    s.now += Duration::from_secs(5);
    s.key(Key::Space);
    s.commands();
    s.key(Key::P);
    assert_eq!(s.commands(), [Command::PauseAll]);
    s.key(Key::P);
    assert_eq!(s.commands(), [Command::ResumeAll]);
}

#[test]
fn u27_a_button_that_had_the_key_keeps_it() {
    let mut show = show(0);
    let audio = AudioCue::new("/bell.wav".into(), &show);
    let bell = NewCue::new("Bell", CueKind::Audio(audio));
    let bell = show.insert_button(0, bell, String::new());
    show.panel[0].key = "P".into();
    let mut s = Stage::with(show);
    s.key(Key::P);
    assert_eq!(s.commands(), [Command::Press(bell)]);
    assert!(s.sees("P is of a button of the panel, so Pause all has no key"));
    s.settings("Keys");
    s.click("Pause all, or resume: P");
    s.key(Key::K);
    s.commands();
    s.key(Key::K);
    assert_eq!(s.commands(), [Command::PauseAll]);
}

/// The two thunders in order, in a group at the start of the list.
fn with_playlist() -> (Stage, CueId) {
    let mut show = show(2);
    let cues: Vec<CueId> = show.cues.iter().skip(2).map(|cue| cue.id).collect();
    let group = GroupCue { cues, order: None };
    let mut group = NewCue::new("Storm music", CueKind::Group(group));
    group.number = "0".into();
    let id = show.insert(0, group);
    (Stage::with(show), id)
}

#[test]
fn r97_a_group_is_put_in_order_from_its_details() {
    let (mut s, id) = with_playlist();
    s.click_row("0");
    s.reach("One after another");
    s.reach("Repeat until it is stopped");
    s.reach("Move 2.2 Thunder2 up in the group");
    s.commands();
    let Some(CueKind::Group(group)) = s.live.show().cue(id).map(|cue| cue.kind.clone()) else {
        panic!("a group");
    };
    assert_eq!(group.order.map(|order| order.times), Some(0));
    assert!(group.cues[0] > group.cues[1]);
}

#[test]
fn r100_a_group_in_order_has_its_row_in_the_strip() {
    let (mut s, id) = with_playlist();
    s.click_row("0");
    s.reach("One after another");
    s.key(Key::Space);
    s.commands();
    s.click("Next cue of 0 Storm music");
    assert_eq!(s.commands(), [Command::NextIn(id)]);
    let row = s.h.get_all_by_role(Role::ProgressIndicator);
    let said: Vec<_> = row.filter_map(|row| row.accesskit_node().label()).collect();
    assert!(
        said.iter()
            .any(|text| text.contains("Storm music, 2.2 Thunder2 2/2")),
        "{said:?}"
    );
    s.click("Stop 0 Storm music");
    assert_eq!(s.commands(), [Command::StopCue(id)]);
    assert!(s.live.going().is_empty());
}

impl Stage {
    /// The clock of the computer, on the day of the show.
    fn clock(&mut self, secs: u32) {
        let wall = Wall {
            day: 1,
            ms: secs * 1000,
        };
        self.live.clock(wall, self.now, &self.config);
        self.tell();
        self.settle();
    }
}

#[test]
fn u28_a_time_of_the_day_is_set_in_the_details_and_seen_in_its_row() {
    let mut s = Stage::new();
    s.click_row("1.2");
    s.reach("Fire it at a time of the day");
    s.commands();
    let rain = s.cues()[1];
    assert_eq!(s.live.show().cue(rain).unwrap().at, Some(21 * 3600));
    let said = s.row("1.2").accesskit_node().label().unwrap();
    assert!(said.contains("at 21:00:00"), "{said}");
}

#[test]
fn u28_the_next_time_is_in_the_strip_and_can_be_cancelled() {
    let mut show = show(2);
    let rain = show.cues[1].id;
    std::sync::Arc::make_mut(&mut show.cues[1]).at = Some(21 * 3600);
    let mut s = Stage::with(show);
    s.live = Live::new(s.live.show().clone(), None).in_mode(Mode::Show);
    s.clock(20 * 3600);
    assert!(s.sees("The times of the day of this show are not active"));
    s.click("Activate the times");
    assert_eq!(s.commands(), [Command::AcceptTimes]);
    s.clock(20 * 3600);
    s.click("Cancel the time of 1.2 Rain for today");
    s.click("Restore the time of 1.2 Rain");
    let expected = [Command::CancelTime(rain), Command::RestoreTime(rain)];
    assert_eq!(s.commands(), expected);
}

/// A picture, a video and black, after what the show has.
fn with_seen() -> Stage {
    let mut show = show(0);
    let still = StillCue {
        file: Some("/Forest.png".into()),
        ..StillCue::default()
    };
    show.push(NewCue::new("Forest", CueKind::Still(still)));
    let mut video = AudioCue::new("/Storm.mp4".into(), &show);
    video.picture = Some(Picture::default());
    show.push(NewCue::new("Storm", CueKind::Audio(video)));
    show.push(NewCue::new("Dark", CueKind::Still(StillCue::default())));
    Stage::with(show)
}

#[test]
fn u31_pictures_videos_and_black_are_added() {
    let mut s = Stage::new();
    s.click("Add");
    s.click("Pictures and videos…");
    assert!(s.asked.contains(&Request::PickSeen(Place::List)));
    let files = ["/a/Sea.JPG", "/a/Boat.mkv", "/a/Wind.wav"].map(Into::into);
    s.h.state_mut().add_files(files.to_vec(), Place::List);
    s.settle();
    let kinds = s.live.show().cues.iter().map(|cue| {
        let has_picture = matches!(&cue.kind, CueKind::Audio(audio) if audio.picture.is_some());
        (cue.name.clone(), cue.file().is_some(), has_picture)
    });
    let kinds = kinds.collect::<Vec<_>>();
    let is = |name: &str, sounds, seen| kinds.contains(&(name.into(), sounds, seen));
    assert!(is("Sea", false, false) && is("Boat", true, true) && is("Wind", true, false));
    s.click("Add");
    s.click("Black screen");
    let black = CueKind::Still(StillCue::default());
    assert!(s.live.show().cues.iter().any(|cue| cue.kind == black));
}

#[test]
fn u31_a_row_says_what_it_is() {
    let s = with_seen();
    let said = |name: &str| s.row(name).accesskit_node().label().unwrap();
    assert!(said("Forest").contains("picture"), "{}", said("Forest"));
    assert!(said("Storm").contains("video"));
    assert!(said("Dark").contains("black"));
}

#[test]
fn u32_what_is_projected_is_seen_below_with_its_way_to_black() {
    let mut s = with_seen();
    let forest = s.cues()[2];
    s.live.apply(Command::Standby(forest), s.now, &s.config);
    s.live
        .apply(Command::Go { repeat: false }, s.now, &s.config);
    s.tell();
    s.settle();
    assert!(
        s.row("Forest")
            .accesskit_node()
            .label()
            .unwrap()
            .contains("on the screen")
    );
    assert!(
        s.h.query_by_label_contains("Forest, on the screen")
            .is_some()
    );
    s.click("Leave the screen in black");
    assert_eq!(s.commands(), [Command::Black]);
    assert!(s.h.query_by_label("Leave the screen in black").is_none());
}

#[test]
fn u32_what_sounds_keeps_its_rows_beside_what_is_projected() {
    let top = |s: &mut Stage| {
        s.settle();
        let title = s.h.get_by_label("NOTHING IS SOUNDING");
        title.rect().top()
    };
    let without = top(&mut Stage::new());
    // From the start, so that nothing moves in the show.
    assert_eq!(top(&mut with_seen()), without - 32.0);
}

#[test]
fn u39_a_text_is_added_and_written() {
    let mut s = Stage::with(show(0));
    let before = s.live.show().cues.len();
    s.click("Add");
    s.reach("Text on the screen");
    let cues = &s.live.show().cues;
    assert_eq!(cues.len(), before + 1);
    let id = s.live.show().cues[before].id;
    let words = |s: &Stage| match &s.live.show().cue(id).unwrap().kind {
        CueKind::Still(still) => still.words().unwrap().clone(),
        _ => panic!("not a text"),
    };
    assert_eq!(words(&s), fl_model::ScreenText::default());
    s.field("What it says").scroll_to_me();
    s.settle();
    s.field("What it says").click();
    s.settle();
    s.field("What it says").type_text("Ten years later");
    s.settle();
    s.choose("Where on the screen", "At the bottom");
    // What was being typed is not lost by another change of the same cue.
    s.h.state_mut().finish();
    s.settle();
    assert_eq!(words(&s).text, "Ten years later");
    assert_eq!(words(&s).place, fl_model::TextPlace::Bottom);
    assert_eq!(words(&s).text, "Ten years later");
    assert!(s.has(
        Role::SpinButton,
        "Height of the letters, in % of the screen"
    ));
    let row = s.row("2.1").accesskit_node().label().unwrap();
    assert!(row.contains("text"), "{row}");
}

#[test]
fn u33_the_details_say_how_it_is_seen() {
    let mut s = with_seen();
    s.configure("Storm", "Picture");
    s.reach("On the screen");
    s.click("It covers the screen and loses its edges");
    s.reach("At its end stays");
    s.click("Its last image");
    let picture = |s: &Stage| match &s.live.show().cues[3].kind {
        CueKind::Audio(audio) => audio.picture,
        _ => panic!("not a video"),
    };
    let expected = Picture {
        fit: Fit::Fill,
        fade_ms: 0,
        at_end: AtEnd::Stay,
    };
    assert_eq!(picture(&s), Some(expected));
    s.reach("Project its picture");
    assert_eq!(picture(&s), None);
    // Its picture can be asked for again.
    assert!(s.sees("Project its picture"));
    s.click_row("Forest");
    assert!(s.sees("Change…") || s.sees("Change the file…"), "its file");
    assert!(!s.sees("At its end stays"));
    s.click_row("1.1");
    assert!(!s.sees("Project its picture"), "a sound has none");
}

#[test]
fn r122_the_place_of_the_projection_is_chosen_among_the_screens() {
    let mut s = Stage::with(show(0));
    let screen = |name: &str, x| ScreenRef {
        name: name.into(),
        x,
        y: 0,
        width: 1920,
        height: 1080,
    };
    let monitor = |name: &str, x, is_own| Monitor {
        screen: screen(name, x),
        is_own,
    };
    s.h.state_mut().monitors = vec![monitor("A", 0, true), monitor("B", 1920, false)];
    s.settings("Projection");
    s.reach("Pictures and videos are seen on");
    assert!(s.sees("A (1920×1080) · this window is there"));
    s.click("B (1920×1080)");
    assert_eq!(
        s.config.projection.place,
        FlPlace::Screen(screen("B", 1920))
    );
    // It was taken away: it is still the chosen one.
    s.h.state_mut().monitors.pop();
    s.settle();
    s.reach("Pictures and videos are seen on");
    assert!(
        s.h.query_all_by_label_contains("B · not connected")
            .next()
            .is_some()
    );
}

#[test]
fn r124_a_lost_screen_and_a_projection_that_falls_are_told() {
    let mut s = with_seen();
    let status = |lost, fallen| {
        ToInterface::Projection(ProjectionStatus {
            on: true,
            lost,
            fallen,
            video: true,
        })
    };
    s.send(status(true, false));
    s.settle();
    assert!(s.sees("The screen of the projection is not there"));
    s.send(status(false, true));
    s.settle();
    assert!(s.sees("The projection fails again and again"));
    s.send(status(false, false));
    s.settle();
    assert!(!s.sees("The projection fails again and again"));
    s.notice(LinkNotice::NotSeen {
        file: "/Forest.png".into(),
        why: "it is damaged".into(),
    });
    assert!(s.sees("Forest is not seen on the screen"));
}

#[test]
fn r127_the_check_tells_what_the_projection_lacks() {
    let mut s = with_seen();
    let on = |on| {
        ToInterface::Projection(ProjectionStatus {
            on,
            ..ProjectionStatus::default()
        })
    };
    let has = |s: &Stage, problem: Problem| s.h.state().view.problems.contains(&problem);
    assert!(has(&s, Problem::NoScreen));
    s.send(on(true));
    s.settle();
    assert!(!has(&s, Problem::NoScreen) && has(&s, Problem::NoVideo));
}

fn osc_to(host: &str) -> Address {
    let (host, port) = (host.to_owned(), 8000);
    Address::Osc { host, port }
}

/// A message to the lights, after what the show has.
fn with_message() -> Stage {
    let mut show = show(0);
    let message = Message::Osc {
        address: "/cue/1".into(),
        arguments: String::new(),
    };
    let to = "Lights".into();
    let kind = CueKind::Message(MessageCue { to, message });
    show.push(NewCue::new("Blackout", kind));
    Stage::with(show)
}

fn id_of(s: &Stage, name: &str) -> CueId {
    let show = s.live.show();
    show.cues.iter().find(|cue| cue.name == name).unwrap().id
}

fn message_of(s: &Stage, name: &str) -> MessageCue {
    let show = s.live.show();
    let cue = show.cues.iter().find(|cue| cue.name == name).unwrap();
    let CueKind::Message(message) = &cue.kind else {
        panic!()
    };
    message.clone()
}

#[test]
fn u35_a_destination_is_added_renamed_and_removed() {
    let mut s = with_message();
    s.settings("Control from outside");
    s.reach("Add an OSC destination");
    let destinations = |s: &Stage| s.config.control.destinations.clone();
    assert_eq!(destinations(&s)[0].name, "Destination 1");
    s.reach("Add a MIDI destination");
    let midi = &destinations(&s)[1];
    assert_eq!(midi.name, "Destination 2");
    assert_eq!(
        midi.address,
        Address::Midi {
            port: String::new()
        }
    );
    assert!(s.sees("its MIDI output is not connected"));
    s.send(ToInterface::MidiOutputs(vec!["Desk".into()]));
    s.settle();
    s.reach("Remove the destination Destination 1");
    assert_eq!(destinations(&s).len(), 1);
    assert_eq!(destinations(&s)[0].name, "Destination 2");
}

#[test]
fn u35_the_cues_follow_the_new_name_of_their_destination() {
    let mut s = with_message();
    let address = osc_to("10.0.0.7");
    let name = "Lights".into();
    s.config.control.destinations = vec![Destination { name, address }];
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    s.settings("Control from outside");
    let name = "Name of the destination";
    s.h.get_by_label(name).scroll_to_me();
    s.settle();
    s.field(name).click();
    s.settle();
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    s.settle();
    s.field(name).type_text("Lamps");
    s.settle();
    s.key(Key::Enter);
    assert_eq!(s.config.control.destinations[0].name, "Lamps");
    assert_eq!(message_of(&s, "Blackout").to, "Lamps");
}

#[test]
fn u34_a_message_says_what_is_wrong_and_is_sent_to_try_it() {
    let mut s = with_message();
    let label = |s: &Stage| s.row("Blackout").accesskit_node().label().unwrap();
    assert!(label(&s).contains("message"), "{}", label(&s));
    s.click_row("Blackout");
    s.settle();
    assert!(s.sees("no destination with that name"));
    let id = id_of(&s, "Blackout");
    let unknown = Problem::Unsent(id, Fault::Unknown);
    assert!(s.h.state().view.problems.contains(&unknown));
    assert!(s.h.query_by_label("Send now").is_none());
    let address = osc_to("10.0.0.7");
    let name = "Lights".into();
    s.config.control.destinations = vec![Destination { name, address }];
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    assert!(!s.h.state().view.problems.contains(&unknown));
    s.reach("Send now");
    let message = message_of(&s, "Blackout");
    let now = ToEngine::SendNow { cue: id, message };
    assert_eq!(s.asked.last(), Some(&Request::Engine(now)));
}

#[test]
fn u34_a_message_is_added_for_the_first_destination() {
    let mut s = Stage::new();
    let port = "Desk".to_owned();
    let address = Address::Midi { port };
    let name = "Mixer".into();
    s.config.control.destinations = vec![Destination { name, address }];
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    s.settle();
    s.click("Add");
    s.click("Message to another device");
    let added = message_of(&s, "Message");
    assert_eq!(added.to, "Mixer");
    assert!(matches!(added.message, Message::Midi(_)));
}

#[test]
fn r131_a_message_that_is_not_sent_is_seen_until_it_is_read() {
    let mut s = with_message();
    let cue = id_of(&s, "Blackout");
    s.notice(LinkNotice::Engine(EngineNotice::NotSent {
        cue,
        to: "Lights".into(),
        why: Unsent::Late,
    }));
    assert!(s.sees("Blackout is not sent to Lights"));
    let mut s = with_message();
    s.notice(LinkNotice::Destination {
        name: "Lights".into(),
        lost: true,
    });
    assert!(s.sees("The destination Lights is disconnected"));
}

// Several cues at once.

impl Stage {
    fn click_with(&mut self, starts: &str, modifiers: Modifiers) {
        self.row(starts).click_modifiers(modifiers);
        self.settle();
    }

    /// The rows that are selected, by their numbers.
    fn selected(&self) -> Vec<String> {
        let rows = self.h.root().children_recursive().filter(|node| {
            let node = node.accesskit_node();
            node.role() == Role::Row && node.toggled() == Some(egui::accesskit::Toggled::True)
        });
        let number = |label: String| label.split(' ').next().unwrap().to_owned();
        rows.filter_map(|node| node.accesskit_node().label().map(number))
            .collect()
    }
}

#[test]
fn u40_ctrl_adds_a_row_and_shift_all_those_between() {
    let mut s = Stage::with(show(4));
    s.click_row("1.2");
    s.click_with("2.2", Modifiers::COMMAND);
    assert_eq!(s.selected(), ["1.2", "2.2"]);
    assert!(s.sees("2 cues"));
    assert!(s.h.query_by_label("Name").is_none(), "no field of only one");
    s.click_with("2.2", Modifiers::COMMAND);
    assert_eq!(s.selected(), ["1.2"]);
    assert_eq!(s.field("Name").value().as_deref(), Some("Rain"));
    s.click_with("2.3", Modifiers::SHIFT);
    assert_eq!(s.selected(), ["1.2", "2.1", "2.2", "2.3"]);
    // From the same row, up.
    s.click_with("1.1", Modifiers::SHIFT);
    assert_eq!(s.selected(), ["1.1", "1.2"]);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    s.settle();
    assert_eq!(s.selected().len(), 6);
    s.click_row("2.1");
    assert_eq!(s.selected(), ["2.1"]);
}

#[test]
fn u40_what_a_scene_hides_is_not_selected() {
    let mut s = Stage::new();
    let hidden = s.scene(1);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    s.settle();
    s.h.state_mut().fold(hidden);
    s.settle();
    assert_eq!(s.selected(), ["1.1", "1.2"]);
    s.key(Key::Delete);
    assert_eq!(s.names(), ["Arrival", "Storm", "Thunder1", "Thunder2"]);
}

#[test]
fn r150_several_are_deleted_turned_off_and_moved_in_one_step() {
    let mut s = Stage::new();
    let undo = |s: &mut Stage| {
        s.h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        s.settle();
    };
    let names = s.names();
    s.click_row("1.1");
    s.click_with("2.1", Modifiers::COMMAND);
    s.click("Turn off");
    let off = |s: &Stage| s.live.show().cues.iter().filter(|cue| cue.off).count();
    assert_eq!(off(&s), 2);
    undo(&mut s);
    assert_eq!(off(&s), 0);
    s.click("Move down");
    let moved = [
        "Arrival", "Rain", "Storm", "Thunder2", "Overture", "Thunder1",
    ];
    assert_eq!(s.names(), moved);
    undo(&mut s);
    assert_eq!(s.names(), names);
    s.key(Key::Delete);
    assert_eq!(s.names(), ["Arrival", "Rain", "Storm", "Thunder2"]);
    undo(&mut s);
    assert_eq!(s.names(), names);
}

#[test]
fn r150_a_drag_takes_all_that_are_selected() {
    let mut s = Stage::new();
    s.click_row("1.2");
    s.click_with("2.2", Modifiers::COMMAND);
    let from = s.row("2.2").rect().center();
    let to = s.row("1.1").rect().center_top();
    s.h.drag_at(from);
    s.h.step();
    s.h.hover_at(from - vec2(0.0, 12.0));
    s.h.step();
    s.h.hover_at(to);
    s.h.step();
    s.h.drop_at(to);
    s.settle();
    let names = [
        "Arrival", "Rain", "Thunder2", "Overture", "Storm", "Thunder1",
    ];
    assert_eq!(s.names(), names);
    assert_eq!(s.selected().len(), 2, "and they stay selected");
}

#[test]
fn r15_none_is_deleted_if_one_of_them_sounds() {
    let mut s = Stage::new();
    s.key(Key::Space);
    s.click_row("1.1");
    s.click_with("1.2", Modifiers::COMMAND);
    let remove = s.h.get_by_label("Delete");
    assert!(remove.accesskit_node().is_disabled());
    s.key(Key::Delete);
    assert_eq!(s.names().len(), 6);
}

#[test]
fn r151_the_copies_are_what_is_selected_then() {
    let mut s = Stage::new();
    s.click_row("1.1");
    s.click_with("1.2", Modifiers::SHIFT);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    s.settle();
    let names = ["Arrival", "Overture", "Rain", "Overture", "Rain", "Storm"];
    assert_eq!(s.names()[..6], names);
    assert_eq!(s.selected(), ["1.3", "1.4"]);
}

#[test]
fn r51_several_are_not_changed_in_show() {
    let mut s = Stage::new();
    let names = s.names();
    s.live.apply(Command::SetMode(Mode::Show), s.now, &s.config);
    s.tell();
    s.settle();
    s.click_row("1.1");
    s.click_with("1.2", Modifiers::COMMAND);
    s.key(Key::Delete);
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::D);
    s.settle();
    assert_eq!(s.names(), names);
    assert!(s.h.get_by_label("Turn off").accesskit_node().is_disabled());
}

#[test]
fn u40_with_a_finger_each_touch_adds_a_row() {
    let mut s = Stage::phone(UPRIGHT);
    s.click_row("1.1");
    s.choose_in("More actions", "Select several");
    s.click_row("1.2");
    assert_eq!(s.selected(), ["1.1", "1.2"]);
    assert!(s.sees("2 cues"));
    s.click_row("1.2");
    assert_eq!(s.selected(), ["1.1"]);
    s.click_row("1.2");
    s.click("Edit");
    s.reach("Turn off");
    assert!(s.live.show().cues[0].off && s.live.show().cues[1].off);
    s.click("Close the details");
    assert!(s.selected().is_empty());
    // The standby went on to the first one that is not off.
    s.click_row("2.1");
    s.click_row("2.2");
    assert_eq!(s.selected(), ["2.2"], "each press selects one again");
}

#[test]
fn u40_selecting_several_fits_every_phone() {
    for size in SCREENS {
        let mut s = Stage::phone(size);
        s.click_row("1.1");
        assert_eq!(s.outside("one"), Vec::<String>::new());
        s.choose_in("More actions", "Select several");
        assert_eq!(s.outside("several"), Vec::<String>::new());
    }
}

#[test]
fn u41_a_row_says_its_loops_and_its_notes() {
    let mut s = Stage::new();
    let once = |from_ms, times| fl_model::Loop {
        from_ms,
        to_ms: from_ms + 1000,
        times,
    };
    s.change(0, |cue| {
        cue.notes = "When the door\ncloses".into();
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.part.loops = vec![once(0, Some(3)), once(5000, None)];
        }
    });
    let says = s.row("1.1").accesskit_node().label().unwrap();
    assert!(says.contains("2 loops, until it is left"), "{says}");
    assert!(says.contains("When the door closes"), "{says}");
    s.change(0, |cue| cue.then = Then::AtGo);
    let says = s.row("1.1").accesskit_node().label().unwrap();
    assert!(!says.contains("loops"), "At GO already says it: {says}");
}

#[test]
fn u40_a_cue_that_was_just_added_is_only_one() {
    let mut s = Stage::phone(UPRIGHT);
    s.h.state_mut()
        .add_files(vec!["/New.wav".into()], Place::List);
    s.settle();
    s.h.get_by_label("Put on standby");
}

#[test]
fn u40_another_show_has_nothing_selected_with_it() {
    let mut s = Stage::new();
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    s.settle();
    s.send(ToInterface::Show(ShowView {
        id: "other".into(),
        show: Arc::new(show(3)),
        patch: Arc::default(),
        path: None,
    }));
    s.h.step();
    assert!(s.selected().len() < 2, "{:?}", s.selected());
}

/// What is known of the file of every cue.
fn known(s: &mut Stage, secs: Option<f64>) {
    let all: Vec<CueId> = s.live.show().all_cues().map(|cue| cue.id).collect();
    let files = all.into_iter().map(|cue| FileInfo {
        cue,
        secs,
        channels: Some(2),
        error: None,
        stamp: None,
    });
    s.send(ToInterface::Files(files.collect()));
    s.settle();
}

fn end_measuring(s: &mut Stage, loud: Loud) {
    for what in s.measures() {
        s.h.state_mut().set_measured(what, Ok(loud));
    }
    s.h.state_mut().end_measuring();
    s.settle();
}

#[test]
fn r156_an_audio_that_enters_is_as_loud_as_the_others() {
    let mut s = Stage::new();
    let files = ["/a/Wind.wav", "/a/Sea.wav"].map(Into::into);
    s.h.state_mut().add_files(files.to_vec(), Place::List);
    s.settle();
    assert_eq!(s.measures(), [], "what the files are is not known yet");
    known(&mut s, Some(200.0));
    let new = s.cues()[4..].to_vec();
    let measured: Vec<CueId> = s.measures().iter().map(|what| what.cue).collect();
    assert_eq!(measured, new);
    // One changes meanwhile, and keeps what the operator chose.
    let mut own = s.live.show().cue(new[1]).unwrap().clone();
    if let CueKind::Audio(audio) = &mut own.kind {
        audio.level = Level::new(-3.0);
    }
    let edit = Command::Edit(Edit::UpdateCue(own));
    s.live.apply(edit, s.now, &Config::default());
    s.tell();
    end_measuring(&mut s, Some((-10.0, -1.0)));
    assert_eq!((s.level(new[0]), s.level(new[1])), (-6.0, -3.0));
    assert_eq!(s.level(s.cues()[0]), 0.0, "what was there stays");
    // One step back is what the operator did, and not this.
    s.undo();
    assert_eq!((s.level(new[0]), s.level(new[1])), (-6.0, -6.0));
}

#[test]
fn r156_nothing_is_matched_when_it_is_off_in_show_or_while_it_sounds() {
    let add = |s: &mut Stage| {
        let files = vec!["/a/Wind.wav".into()];
        s.h.state_mut().add_files(files, Place::List);
        s.settle();
        known(s, Some(200.0));
    };
    let mut s = Stage::new();
    s.config.analysis.match_new = false;
    s.send(ToInterface::Config(Box::new(s.config.clone())));
    add(&mut s);
    assert_eq!(s.measures(), []);

    // Show stops it, and it goes on in the next rehearsal.
    let mut s = Stage::new();
    add(&mut s);
    let cue = s.cues()[4];
    s.click("Show mode");
    assert!(s.asked.contains(&Request::StopMeasuring));
    s.asked.clear();
    s.settle();
    assert_eq!(s.measures(), []);
    s.click("Rehearsal mode");
    assert_eq!(s.measures().len(), 1);
    // It sounds when the answer comes: its level does not jump.
    s.live
        .on_event(Event::MediaReady(cue), s.now, &Config::default());
    s.live.apply(Command::Play(cue), s.now, &Config::default());
    s.tell();
    end_measuring(&mut s, Some((-10.0, -1.0)));
    assert_eq!(s.level(cue), 0.0);
}

#[test]
fn u44_the_ends_and_the_middle_of_a_fader_are_easy_to_reach() {
    let mut s = Stage::new();
    s.open_details("1.1 Overture");
    s.h.get_by_role_and_label(Role::Slider, "Level")
        .scroll_to_me();
    s.settle();
    let rail = s.h.get_by_role_and_label(Role::Slider, "Level").rect();
    let from = pos2(rail.left() + 60.0, rail.top() + 10.0);
    let cue = s.cues()[0];
    let by = |s: &mut Stage, x: f32| s.drag(from, from + vec2(x, 0.0));
    // Past the end is the end, and it does not need the edge of the fader.
    by(&mut s, rail.width());
    assert_eq!(s.level(cue), 12.0);
    by(&mut s, -rail.width());
    assert_eq!(s.level(cue), Level::OFF.db());
    by(&mut s, rail.width());
    // From the top to 0 dB, and a little beside it.
    let run = rail.width() - 13.0;
    let low = (1.0f32 - 72.0 / 192.0).powf(8.0);
    let zero = ((1.0f32 - 12.0 / 192.0).powf(8.0) - low) / (1.0 - low);
    by(&mut s, -run * (1.0 - zero) + 2.0);
    assert_eq!(s.level(cue), 0.0);
    by(&mut s, -20.0);
    let level = s.level(cue);
    assert!(level < -1.0 && level > -6.0, "{level}");
}

#[test]
fn u47_a_press_on_a_fader_changes_nothing() {
    let mut s = Stage::new();
    s.open_details("1.1 Overture");
    let rail = s.h.get_by_role_and_label(Role::Slider, "Level").rect();
    let (cue, y) = (s.cues()[0], rail.top() + 10.0);
    s.drag(pos2(rail.center().x, y), pos2(rail.center().x - 40.0, y));
    let level = s.level(cue);
    assert_ne!(level, 0.0);
    for x in [rail.left() + 8.0, rail.right() - 8.0] {
        s.drag(pos2(x, y), pos2(x, y));
        assert_eq!(s.level(cue), level);
    }
}

#[test]
fn u45_a_file_that_does_not_say_how_long_it_is_has_its_progress() {
    let mut s = Stage::new();
    known(&mut s, None);
    s.key(Key::Space);
    assert!(!s.sees("Position of 1.1 Overture"));
    s.analysed("/Overture.wav");
    assert!(s.sees("Position of 1.1 Overture"));
    let row = s.row("1.1").accesskit_node().label().unwrap();
    assert!(row.contains("-02:00"), "{row}");
}

#[test]
fn u46_what_sounds_says_what_it_played_and_of_how_much() {
    let mut s = Stage::new();
    s.key(Key::Space);
    assert!(s.sees("1.1 Overture, -02:00, 01:20 / 03:20"));
}

/// Where a text is in the last picture, when all of it is seen.
fn painted(shape: &egui::Shape, text: &str) -> Option<egui::Rect> {
    match shape {
        egui::Shape::Vec(all) => all.iter().find_map(|one| painted(one, text)),
        egui::Shape::Text(one) if one.galley.text() == text && !one.galley.elided => {
            Some(one.galley.rect.translate(one.pos.to_vec2()))
        }
        _ => None,
    }
}

#[test]
fn u46_a_card_has_what_was_played_beside_its_buttons_and_the_level_under_it() {
    for (wide, touch) in [(1290.0, false), (1290.0, true), (1920.0, false)] {
        for looping in [Looping::No, Looping::Yes] {
            let mut s = Stage::on(show(12), vec2(wide, 860.0), touch);
            s.looping = looping;
            s.live.apply(GO, s.now, &s.config);
            s.tell();
            s.settle();
            let case = format!("{wide}, touch: {touch}, {looping:?}");
            let shapes = &s.h.output().shapes;
            let all = shapes.iter();
            let time = all
                .filter_map(|one| painted(&one.shape, "01:20 / 03:20"))
                .max_by(|a, b| a.left().total_cmp(&b.left()));
            let time = time.unwrap_or_else(|| panic!("all of it is seen: {case}"));
            let meters = s.h.get_all_by_role(Role::Meter);
            let meter = meters
                .map(|node| node.rect())
                .min_by(|a, b| a.top().total_cmp(&b.top()))
                .unwrap();
            let first = match looping {
                Looping::No => "Repeat 1.1 Overture once when it ends",
                _ => "Leave the loop of 1.1 Overture",
            };
            let button = s.h.get_by_label(first).rect();
            assert!(time.right() < button.left(), "{case}: {time} {button}");
            assert!(time.center().y > button.top(), "{case}: {time} {button}");
            assert!(time.bottom() <= meter.top() + 1.0, "{case}: {time} {meter}");
            assert!(meter.bottom() <= button.bottom(), "{case}");
            assert!(meter.right() < button.left(), "{case}");
        }
    }
}

#[test]
fn u42_the_window_of_a_cue_covers_no_control_and_stops_no_key() {
    let mut s = Stage::new();
    s.open_details("1.1 Overture");
    let row = s.row("1.2 Rain").rect();
    s.click("Configure…");
    s.click("Level and outputs");
    assert_eq!(s.row("1.2 Rain").rect(), row, "the list is there");
    let window = {
        let all = s.h.get_all_by_role(Role::Window);
        let rects: Vec<egui::Rect> = all.map(|node| node.rect()).collect();
        let screen = s.h.ctx.content_rect();
        *rects
            .iter()
            .find(|rect| rect.width() < screen.width() - 100.0)
            .unwrap()
    };
    let go = s.h.get_by_role_and_label(Role::Button, "GO").rect();
    assert!(!window.intersects(go), "{window} {go}");
    s.commands();
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO]);
    let strip = s.place("Stop 1.1 Overture");
    assert!(!window.intersects(strip), "{window} {strip}");
    s.click("Close the window");
    assert!(!s.sees("What it does to the others"));
}

#[test]
fn u42_the_window_follows_the_cue_that_is_selected() {
    let mut s = Stage::new();
    s.configure("1.1 Overture", "Part, fades and loops");
    s.h.state_mut().set_link(Link::Ready);
    let second = s.cues()[1];
    // With the keyboard and assistive technology, as it may be covered.
    s.row("1.2 Rain").click_accesskit();
    s.settle();
    let first = s.wanted().unwrap().first.clone();
    assert_eq!(first, Some(whole("/Rain.wav")));
    let gone = Command::Edit(Edit::RemoveCue(second));
    s.live.apply(gone, s.now, &Config::default());
    s.tell();
    s.settle();
    s.settle();
    assert!(!s.sees("Waveform"), "without its cue it closes");
}

/// `1.1` and `1.2` in a group, which is selected.
fn grouped() -> (Stage, CueId) {
    let mut s = Stage::new();
    let cues = s.cues()[..2].to_vec();
    let group = NewCue::new("Medley", CueKind::Group(GroupCue::default()));
    let edit = Command::Edit(Edit::Gather { cues, group });
    s.live.apply(edit, s.now, &Config::default());
    s.tell();
    s.settle();
    let id = s.cues()[0];
    (s, id)
}

fn held(s: &Stage, id: CueId) -> Vec<CueId> {
    match &s.live.show().cue(id).unwrap().kind {
        CueKind::Group(group) => group.cues.clone(),
        other => panic!("{other:?}"),
    }
}

/// The cue that was just added.
fn added(s: &mut Stage, kind: &str) -> (CueId, fl_model::Cue) {
    let before = s.cues();
    s.choose_in("Add", kind);
    let id = *s.cues().iter().find(|id| !before.contains(id)).unwrap();
    (id, s.live.show().cue(id).unwrap().clone())
}

#[test]
fn u50_what_acts_on_a_cue_takes_the_one_that_is_selected() {
    for (kind, name) in [
        ("Fade", "Fade out Overture"),
        ("Stop", "Stop Overture"),
        ("Loop exit", "Overture: leave the loop"),
    ] {
        let mut s = Stage::new();
        let ids = s.cues();
        s.click_row("1.1 Overture");
        let (id, cue) = added(&mut s, kind);
        let target = match cue.kind {
            CueKind::Fade(ref fade) => fade.target,
            CueKind::Leave(leave) => leave.target,
            CueKind::Stop(StopCue {
                target: StopTarget::Cue(target),
                ..
            }) => target,
            ref other => panic!("{other:?}"),
        };
        assert_eq!((target, cue.name.as_str()), (ids[0], name));
        assert_eq!(s.cues()[1], id, "right after it");
        // Another one, and the name says it.
        s.h.get_by_label("Acts on").scroll_to_me();
        s.settle();
        s.h.get_by_role_and_label(Role::ComboBox, "Acts on").click();
        s.settle();
        s.h.get_by_role_and_label(Role::Button, "1.2 Rain").click();
        s.settle();
        let now = s.live.show().cue(id).unwrap().name.clone();
        assert_eq!(now, name.replace("Overture", "Rain"));
    }
}

#[test]
fn u50_without_a_cue_a_stop_is_of_everything() {
    let mut s = Stage::new();
    let (_, cue) = added(&mut s, "Stop");
    assert_eq!(cue.name, "Silence");
    assert!(matches!(
        cue.kind,
        CueKind::Stop(StopCue {
            target: StopTarget::All,
            ..
        })
    ));
}

#[test]
fn u50_what_acts_on_a_group_goes_after_it() {
    for row in ["Medley", "1.1 Overture"] {
        let (mut s, group) = grouped();
        let first = held(&s, group)[0];
        s.click_row(row);
        let (id, cue) = added(&mut s, "Fade");
        let CueKind::Fade(fade) = cue.kind else {
            panic!("not a fade")
        };
        let expected = if row == "Medley" { group } else { first };
        assert_eq!(fade.target, expected);
        assert_eq!(s.cues()[3], id);
        assert_eq!(held(&s, group).len(), 2);
    }
}

#[test]
fn r159_a_wait_that_is_added_fires_the_next_one() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    let (_, cue) = added(&mut s, "Wait");
    assert_eq!(cue.then, Then::Follow { after_ms: 0 });
    s.h.get_by_label_contains("Then it fires").scroll_to_me();
    s.settle();
    assert!(s.sees("Then it fires 1.2 Rain."));
}

#[test]
fn u29_a_press_on_what_a_cue_acts_on_goes_there() {
    let mut s = Stage::new();
    s.click_row("1.1 Overture");
    let (_, cue) = added(&mut s, "Fade");
    let row = s.row(&cue.number).rect();
    let at = pos2(row.right() - 100.0, row.center().y);
    s.drag(at, at);
    assert_eq!(s.field("Name").value().as_deref(), Some("Overture"));
}

#[test]
fn u51_the_buttons_are_once_more_pause_and_stop() {
    for size in [vec2(1440.0, 860.0), vec2(1200.0, 820.0), vec2(390.0, 844.0)] {
        let mut s = Stage::on(show(12), size, size.x < 500.0);
        s.live.apply(GO, s.now, &s.config);
        s.tell();
        s.settle();
        let again = s.place("Repeat 1.1 Overture once when it ends");
        let pause = s.place("Pause 1.1 Overture");
        let stop = s.place("Stop 1.1 Overture");
        assert!(again.right() < pause.left(), "{size:?}");
        assert!(pause.right() < stop.left(), "{size:?}");
    }
}

#[test]
fn u51_what_sounds_is_repeated_once_more() {
    let mut s = Stage::new();
    let cue = s.cues()[0];
    s.key(Key::Space);
    s.commands();
    let stop = s.place("Stop 1.1 Overture");
    s.click("Repeat 1.1 Overture once when it ends");
    let asked = |on| [Command::Repeat { cue, on }];
    assert_eq!(s.commands(), asked(true));
    s.repeats = true;
    s.tell();
    s.settle();
    assert_eq!(s.place("Stop 1.1 Overture"), stop);
    s.click("1.1 Overture will be repeated once: do not repeat it");
    assert_eq!(s.commands(), asked(false));
}

#[test]
fn u51_what_the_next_go_ends_is_not_repeated() {
    let mut s = Stage::new();
    s.change(0, |cue| cue.then = Then::AtGo);
    s.key(Key::Space);
    s.commands();
    s.looping = Looping::Yes;
    s.tell();
    s.settle();
    s.click("Repeat 1.1 Overture once when it ends");
    assert_eq!(s.commands(), []);
}

#[test]
fn u52_the_menu_of_a_cue_adds_a_fade_right_under_it() {
    let mut s = Stage::new();
    let ids = s.cues();
    s.row("1.1 Overture").click_secondary();
    s.settle();
    assert!(!s.sees("Add its loop exit below"), "it has none");
    s.click("Add a fade of it below");
    let id = s.cues()[1];
    assert!(!ids.contains(&id));
    let cue = s.live.show().cue(id).unwrap().clone();
    assert!(matches!(cue.kind, CueKind::Fade(ref fade) if fade.target == ids[0]));
    assert_eq!(cue.name, "Fade out Overture");
}

#[test]
fn r161_a_group_brings_its_cues_inside() {
    let mut s = Stage::new();
    let ids = s.cues();
    s.change(1, |cue| {
        cue.kind = CueKind::Group(fl_model::GroupCue {
            cues: vec![ids[2], ids[0]],
            order: None,
        });
    });
    s.click_row("1.2");
    s.h.get_by_label("Bring its cues inside").scroll_to_me();
    s.settle();
    s.click("Bring its cues inside");
    assert_eq!(s.cues()[..3], [ids[1], ids[2], ids[0]]);
    assert_eq!(held(&s, ids[1]), [ids[2], ids[0]]);
    assert!(!s.sees("Bring its cues inside"));
}

#[test]
fn u48_the_settings_are_a_window_over_the_list() {
    let mut s = Stage::new();
    let row = s.row("1.2 Rain").rect();
    s.click("Settings");
    assert_eq!(s.row("1.2 Rain").rect(), row, "the list is there");
    assert!(s.sees("Language"));
    // The outputs are one of its sections, and the button goes to them.
    s.click("Outputs");
    assert!(s.sees("Level on this computer") && !s.sees("Language"));
    s.commands();
    s.key(Key::Space);
    assert_eq!(s.commands(), [GO]);
    s.click("Close the window");
    assert!(!s.sees("Level on this computer"));
}

#[test]
fn u48_a_window_is_moved_and_never_covers_a_control() {
    let mut s = Stage::new();
    s.click("Settings");
    let place = |s: &Stage| s.rect_of("Close the window");
    let before = place(&s);
    let title = before.left_center() - vec2(60.0, 0.0);
    s.drag(title, title + vec2(-40.0, 0.0));
    assert!(place(&s).left() < before.left());
    // As far up as it goes, it is under GO and the notices.
    s.drag(title - vec2(40.0, 0.0), pos2(title.x, 0.0));
    let go = s.h.get_by_role_and_label(Role::Button, "GO").rect();
    assert!(place(&s).top() > go.bottom());
}

#[test]
fn u49_the_panel_is_stopped_and_the_list_goes_on() {
    let mut show = show(2);
    let audio = AudioCue::new("/bell.wav".into(), &show);
    let bell = NewCue::new("Bell", CueKind::Audio(audio));
    let bell = show.insert_button(0, bell, String::new());
    let mut s = Stage::with(show);
    s.click("Stop the panel");
    assert_eq!(s.commands(), [], "nothing sounds");
    s.key(Key::Space);
    s.live
        .on_event(Event::MediaReady(bell), s.now, &Config::default());
    s.live
        .apply(Command::Press(bell), s.now, &Config::default());
    s.tell();
    s.settle();
    s.commands();
    s.click("Stop the panel: 1");
    assert_eq!(s.commands(), [Command::StopCue(bell)]);
}

#[test]
fn u43_a_row_says_in_which_group_it_is_and_how_the_group_fires() {
    let (mut s, id) = grouped();
    let says = |s: &Stage, row: &str| s.row(row).accesskit_node().label().unwrap();
    assert!(says(&s, "1.1").contains("in the group Medley"));
    assert!(!says(&s, "2.1").contains("in the group"));
    assert!(says(&s, "Medley").contains("All at once"));
    s.click_row("Medley");
    s.reach("One after another");
    assert!(says(&s, "Medley").contains("One after another"));
    s.reach("Remove 1.1 Overture from the group");
    let cues = s.cues();
    assert_eq!(held(&s, id), cues[1..2]);
    assert_eq!(s.names()[..4], ["Arrival", "Medley", "Rain", "Overture"]);
}

#[test]
fn u43_several_are_grouped_and_what_is_added_goes_in() {
    let mut s = Stage::new();
    s.click_row("1.1");
    s.h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    s.settle();
    s.click("Group");
    let id = s.cues()[0];
    assert_eq!(held(&s, id), s.cues()[1..]);
    // The group is selected now.
    let wind = vec!["/a/Wind.wav".into()];
    s.h.state_mut().add_files(wind, Place::List);
    s.settle();
    assert_eq!(held(&s, id), s.cues()[1..]);
    assert_eq!(s.cues().len(), 6);
    s.click_row("1.3 Group");
    for _ in 0..5 {
        s.h.step();
    }
    s.reach("Ungroup");
    assert_eq!(s.cues().len(), 5);
}

#[test]
fn u43_a_group_moves_whole_past_another() {
    let (mut s, first) = grouped();
    let cues = s.cues()[3..].to_vec();
    let group = NewCue::new("Second", CueKind::Group(GroupCue::default()));
    let edit = Command::Edit(Edit::Gather { cues, group });
    s.live.apply(edit, s.now, &Config::default());
    s.tell();
    s.settle();
    let second = s.cues()[3];
    s.click_row("Second");
    for _ in 0..5 {
        s.h.step();
    }
    // Past the scene, and then past the other one.
    s.click("Move up");
    s.click("Move up");
    assert_eq!(s.cues()[0], second);
    assert_eq!((held(&s, second).len(), held(&s, first).len()), (2, 2));
    s.click("Move down");
    assert_eq!(s.cues()[0], first);
}
