//! The engine inside a service of the system (spec §3.4), with no sound card.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use fc_backends::NullBackend;
use fl_app::host;
use fl_app::outside::Outside;
use fl_engine::director::State;
use fl_link::{Client, Device, Kind, LinkNotice, ShowView, ToEngine, ToInterface};
use fl_model::{Command, CueKind, Edit, Mode, NewCue, StopCue, StopTarget};
use fl_store::Paths;

const LONG: Duration = Duration::from_secs(20);

struct Service {
    dir: tempfile::TempDir,
    outside: Arc<Outside>,
    engine: JoinHandle<Result<(), String>>,
}

fn start(dir: tempfile::TempDir) -> Service {
    let outside = Arc::new(Outside::default());
    let (paths, around) = (paths(&dir), outside.clone());
    let engine = std::thread::spawn(move || {
        host::run_with(&paths, vec![Arc::new(NullBackend)], Some(around))
    });
    Service {
        dir,
        outside,
        engine,
    }
}

fn paths(dir: &tempfile::TempDir) -> Paths {
    Paths::under(dir.path()).with_shelf()
}

/// What an interface knows.
struct Seen {
    client: Client,
    show: Option<ShowView>,
    state: Option<Arc<State>>,
    notices: Vec<LinkNotice>,
    devices: Option<Vec<Device>>,
}

impl Service {
    fn connect(&self) -> Seen {
        let end = Instant::now() + LONG;
        loop {
            let folder = paths(&self.dir).data;
            if let Ok(client) = Client::connect(&folder, LONG, Kind::Window, || {}) {
                return Seen {
                    client,
                    show: None,
                    state: None,
                    notices: Vec::new(),
                    devices: None,
                };
            }
            assert!(Instant::now() < end, "no engine");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn until(&self, what: &str, is: impl Fn(&Outside) -> bool) {
        let end = Instant::now() + LONG;
        while !is(&self.outside) {
            assert!(Instant::now() < end, "never: {what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

impl Seen {
    fn until(&mut self, what: &str, is: impl Fn(&Self) -> bool) {
        let end = Instant::now() + LONG;
        while !is(self) {
            assert!(Instant::now() < end, "never: {what}");
            for message in self.client.poll() {
                match message {
                    ToInterface::Show(show) => self.show = Some(show),
                    ToInterface::State(state) => self.state = Some(state),
                    ToInterface::Notice(notice) => self.notices.push(notice),
                    ToInterface::Devices(devices) => self.devices = Some(devices),
                    _ => {}
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn command(&self, command: Command) {
        self.client.send(ToEngine::command(command, Instant::now()));
    }
}

/// A cue that waits so long before it acts.
fn late_cue(secs: u32) -> Command {
    let kind = CueKind::Stop(StopCue {
        target: StopTarget::All,
        fade_ms: 0,
    });
    let mut cue = NewCue::new("Late", kind);
    cue.wait_ms = secs * 1000;
    Command::Edit(Edit::AddCue { index: 0, cue })
}

#[test]
fn n1_the_show_goes_on_without_its_interface() {
    let service = start(tempfile::tempdir().unwrap());
    let mut seen = service.connect();
    seen.until("a show", |seen| seen.show.is_some());
    assert!(!service.outside.seen().active);
    seen.command(late_cue(600));
    seen.until("a cue on standby", |seen| {
        seen.state.as_ref().is_some_and(|s| s.standby.is_some())
    });
    seen.command(Command::Go { repeat: false });
    service.until("active", |outside| outside.seen().active);
    drop(seen);
    std::thread::sleep(Duration::from_millis(300));
    assert!(service.outside.seen().active);
    assert!(!service.engine.is_finished());

    let mut again = service.connect();
    again.until("what waits", |seen| {
        seen.state.as_ref().is_some_and(|s| !s.timers.is_empty())
    });
    again.client.send(ToEngine::Close { stop: true });
    service.engine.join().unwrap().unwrap();
    assert!(!service.outside.seen().active);
}

#[test]
fn n2_show_keeps_the_service_in_place() {
    let service = start(tempfile::tempdir().unwrap());
    let mut seen = service.connect();
    seen.until("a show", |seen| seen.show.is_some());
    seen.command(Command::SetMode(Mode::Show));
    service.until("active", |outside| outside.seen().active);
    seen.command(Command::SetMode(Mode::Rehearsal));
    service.until("calm", |outside| !outside.seen().active);
    seen.client.send(ToEngine::Close { stop: false });
    service.engine.join().unwrap().unwrap();
}

#[test]
fn n4_another_application_that_takes_the_sound_is_told() {
    let service = start(tempfile::tempdir().unwrap());
    let mut seen = service.connect();
    seen.until("a show", |seen| seen.show.is_some());
    service.outside.sound_taken();
    seen.until("told", |seen| {
        seen.notices.contains(&LinkNotice::SoundTaken)
    });
    seen.client.send(ToEngine::Close { stop: false });
    service.engine.join().unwrap().unwrap();
}

#[test]
fn n7_the_sound_does_not_jump_to_another_output() {
    let service = start(tempfile::tempdir().unwrap());
    let mut seen = service.connect();
    let is_lost = |seen: &Seen, lost: bool| {
        let outputs = seen.state.as_ref().map(|s| &s.outputs);
        outputs.is_some_and(|all| !all.is_empty() && all.iter().all(|o| o.lost == lost))
    };
    seen.until("sound", |seen| is_lost(seen, false));
    // The headphones go, and the system would go on through its speaker.
    service.outside.set_gone(true);
    seen.until("silence", |seen| is_lost(seen, true));
    std::thread::sleep(Duration::from_millis(1500));
    seen.client.send(ToEngine::Devices);
    seen.until("a while", |seen| seen.devices.is_some());
    assert!(is_lost(&seen, true), "it is not opened again by itself");
    service.outside.set_gone(false);
    seen.until("sound again", |seen| is_lost(seen, false));

    // The operator may prefer the speaker.
    service.outside.set_gone(true);
    seen.until("silence", |seen| is_lost(seen, true));
    let device = seen.devices.as_ref().unwrap()[0].clone();
    seen.client.send(ToEngine::SendElsewhere {
        lost: device.device.clone(),
        to: device.device,
        channels: device.channels,
    });
    seen.until("the speaker", |seen| is_lost(seen, false));
    seen.client.send(ToEngine::Close { stop: false });
    service.engine.join().unwrap().unwrap();
}

#[test]
fn n5_a_new_show_has_its_folder() {
    let service = start(tempfile::tempdir().unwrap());
    let mut seen = service.connect();
    seen.until("a show", |seen| seen.show.is_some());
    seen.client.send(ToEngine::Close { stop: false });
    service.engine.join().unwrap().unwrap();
    assert_eq!(fl_store::shelf(&paths(&service.dir)).len(), 1);
}
