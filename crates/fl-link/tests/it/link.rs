use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fl_engine::director::State;
use fl_link::{
    Bye, Client, ConnectError, Kind, LinkNotice, Refusal, Server, ServerEvent, ShowView, ToEngine,
    ToInterface, endpoint_file,
};
use fl_model::{Command, Patch, Show};
use interprocess::local_socket::Stream;
use interprocess::local_socket::prelude::*;

/// No machine needs this long.
const LONG: Duration = Duration::from_secs(20);

fn server(folder: &Path, unresponsive_ms: u64) -> Server {
    Server::start(folder, Duration::from_millis(unresponsive_ms)).unwrap()
}

fn client(folder: &Path) -> Client {
    Client::connect(folder, LONG, Kind::Text, || {}).unwrap()
}

fn event(server: &Server) -> ServerEvent {
    server.events().recv_timeout(LONG).expect("an event")
}

/// Polls until `done` finds what it wants among all that arrived.
fn receive(client: &mut Client, done: impl Fn(&[ToInterface]) -> bool) -> Vec<ToInterface> {
    let limit = Instant::now() + LONG;
    let mut all = Vec::new();
    while !done(&all) {
        assert!(Instant::now() < limit, "it does not arrive: {all:?}");
        all.extend(client.poll());
        std::thread::sleep(Duration::from_millis(1));
    }
    all
}

fn state(starved: u64) -> ToInterface {
    ToInterface::State(Arc::new(State {
        mode: fl_model::Mode::Show,
        asked: Some(fl_model::CueId(2)),
        tone: None,
        listening: None,
        standby: None,
        waiting: None,
        media: vec![],
        voices: vec![],
        timers: Vec::new(),
        entering: None,
        going: Vec::new(),
        times: Vec::new(),
        times_wait: false,
        holding: None,
        stop_all_left: Some(0.5),
        screen: fl_engine::director::ScreenState::default(),
        outputs: vec![],
        last_go: None,
        starved,
        xruns: 0,
    }))
}

fn go() -> ToEngine {
    ToEngine::command(Command::Go { repeat: false }, Instant::now())
}

/// A connection that speaks for itself.
struct Raw(Stream);

impl Raw {
    fn open(folder: &Path) -> (Self, String) {
        let file = std::fs::read(endpoint_file(folder)).unwrap();
        let file: serde_json::Value = serde_json::from_slice(&file).unwrap();
        let address = file["address"].as_str().unwrap();
        #[cfg(unix)]
        let name = address.to_fs_name::<interprocess::local_socket::GenericFilePath>();
        #[cfg(windows)]
        let name = address.to_ns_name::<interprocess::local_socket::GenericNamespaced>();
        let stream = Stream::connect(name.unwrap()).unwrap();
        (Self(stream), file["token"].as_str().unwrap().to_owned())
    }

    fn write(&mut self, message: &ToEngine) {
        let json = serde_json::to_vec(message).unwrap();
        let length = u32::try_from(json.len()).unwrap();
        self.0.write_all(&length.to_le_bytes()).unwrap();
        self.0.write_all(&json).unwrap();
    }

    fn read(&mut self) -> Option<ToInterface> {
        let mut length = [0; 4];
        self.0.read_exact(&mut length).ok()?;
        let mut json = vec![0; u32::from_le_bytes(length) as usize];
        self.0.read_exact(&mut json).ok()?;
        Some(serde_json::from_slice(&json).unwrap())
    }

    fn hello(folder: &Path) -> Self {
        let (mut raw, token) = Self::open(folder);
        raw.write(&ToEngine::Hello {
            version: fl_link::VERSION.into(),
            token,
            kind: Kind::Text,
            opens: None,
        });
        assert_eq!(raw.read(), Some(ToInterface::Welcome));
        raw
    }
}

#[test]
fn a_message_goes_and_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let mut client = client(dir.path());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    client.send(ToEngine::Select(None));
    client.send(go());
    assert_eq!(
        event(&server),
        ServerEvent::Message(Box::new(ToEngine::Select(None)))
    );
    let ServerEvent::Message(message) = event(&server) else {
        panic!("a message");
    };
    assert!(matches!(
        *message,
        ToEngine::Command { command, age_us }
            if *command == Command::Go { repeat: false } && age_us < 20_000_000
    ));
    let show = ToInterface::Show(ShowView {
        id: "test".into(),
        show: Arc::new(Show::new("Test")),
        patch: Arc::new(Patch::default()),
        path: Some(dir.path().join("show")),
    });
    server.send(state(3));
    server.send(show.clone());
    let got = receive(&mut client, |all| all.len() == 2);
    assert!(got.contains(&show) && got.contains(&state(3)));
    drop(client);
    assert_eq!(event(&server), ServerEvent::Gone { goodbye: true });
}

#[test]
fn p3_an_interface_that_panics_says_no_goodbye() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let client = client(dir.path());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    let fallen = std::thread::spawn(move || {
        let _client = client;
        panic!("on purpose");
    });
    assert!(fallen.join().is_err());
    // Its socket closes with its process, which here goes on.
    let said = server.events().recv_timeout(Duration::from_millis(300));
    assert!(said.is_err(), "{said:?}");
}

#[test]
fn no_engine_is_told_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let connect = || Client::connect(dir.path(), LONG, Kind::Text, || {});
    assert!(matches!(connect(), Err(ConnectError::NotRunning)));
    // An engine that fell leaves its file.
    let file = r#"{"address":"/nowhere/engine.sock","token":""}"#;
    std::fs::write(endpoint_file(dir.path()), file).unwrap();
    assert!(matches!(connect(), Err(ConnectError::NotRunning)));
}

#[test]
fn p8_another_version_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let (mut raw, token) = Raw::open(dir.path());
    raw.write(&ToEngine::Hello {
        version: "0.0.0-other".into(),
        token,
        kind: Kind::Text,
        opens: None,
    });
    let version = Refusal::Version(fl_link::VERSION.into());
    assert_eq!(raw.read(), Some(ToInterface::Refused(version)));
    assert_eq!(raw.read(), None);
    assert!(server.events().is_empty());
}

#[test]
fn p8_a_wrong_token_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let (mut raw, _) = Raw::open(dir.path());
    raw.write(&ToEngine::Hello {
        version: fl_link::VERSION.into(),
        token: String::new(),
        kind: Kind::Text,
        opens: None,
    });
    assert_eq!(raw.read(), Some(ToInterface::Refused(Refusal::Token)));
    // And nobody commands before the greeting.
    let (mut raw, _) = Raw::open(dir.path());
    raw.write(&go());
    assert_eq!(raw.read(), None);
    assert!(server.events().is_empty());
}

#[cfg(unix)]
#[test]
fn p8_only_the_user_can_read_the_token() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let _server = server(dir.path(), 1000);
    let mode = std::fs::metadata(endpoint_file(dir.path())).unwrap();
    assert_eq!(mode.permissions().mode() & 0o777, 0o600);
}

#[test]
fn garbage_ends_the_connection_and_the_server_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    for garbage in [
        &b"\xff\xff\xff\xff{}"[..],
        b"\x04\0\0\0{{{{",
        b"\x02\0\0\0{}",
    ] {
        let mut raw = Raw::hello(dir.path());
        assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
        raw.0.write_all(garbage).unwrap();
        assert_eq!(raw.read(), None);
        assert_eq!(event(&server), ServerEvent::Gone { goodbye: false });
    }
    let (mut raw, _) = Raw::open(dir.path());
    raw.0.write_all(b"\xff\xff\xff\xff").unwrap();
    assert_eq!(raw.read(), None);
    client(dir.path());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
}

#[test]
fn p7_a_frozen_interface_does_not_hold_the_engine() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let mut frozen = client(dir.path());
    let mut show = Show::new("Test");
    show.name = "x".repeat(1_000_000);
    let show = ShowView {
        id: "test".into(),
        show: Arc::new(show),
        patch: Arc::new(Patch::default()),
        path: None,
    };
    let start = Instant::now();
    for n in 0..5000 {
        server.send(state(n));
        server.send(ToInterface::Show(show.clone()));
        server.send(ToInterface::Notice(LinkNotice::FromBackup(n as u32)));
    }
    assert!(start.elapsed() < Duration::from_secs(5));
    // It wakes up: it gets the last of everything, and not all of it.
    let last = |all: &[ToInterface]| {
        all.contains(&state(4999))
            && all.contains(&ToInterface::Notice(LinkNotice::FromBackup(4999)))
    };
    let got = receive(&mut frozen, last);
    assert!(got.len() < 2000, "{}", got.len());
}

/// The state names cues of the show.
#[test]
fn p2_the_state_waits_for_the_show() {
    let folder = tempfile::tempdir().unwrap();
    let server = server(folder.path(), 1000);
    let mut client = client(folder.path());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    server.send(state(1));
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(client.poll(), vec![]);
    let view = ShowView {
        id: "test".into(),
        show: Arc::new(Show::new("a")),
        patch: Arc::new(Patch::default()),
        path: None,
    };
    server.send(ToInterface::Show(view.clone()));
    let all = receive(&mut client, |all| all.len() == 2);
    assert_eq!(all, vec![ToInterface::Show(view), state(1)]);
}

#[test]
fn s8_a_show_that_starts_the_application_is_opened_also_in_the_one_that_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 20_000);
    let enter = |show: &str| {
        let (folder, show) = (dir.path().to_owned(), show.into());
        let enter = move || Client::connect_with(&folder, LONG, Kind::Text, Some(show), || {});
        std::thread::spawn(enter)
    };
    let open = |show: &str| ServerEvent::Message(Box::new(ToEngine::Open(show.into())));
    let mut first = enter("/a.fshow").join().unwrap().unwrap();
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    assert_eq!(event(&server), open("/a.fshow"));
    let second = enter("/b.fshow");
    receive(&mut first, |all| all.contains(&ToInterface::Raise));
    assert!(second.join().unwrap().is_err());
    assert_eq!(event(&server), open("/b.fshow"));
}

#[test]
fn p4_a_live_interface_is_raised_and_the_second_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 20_000);
    let mut first = client(dir.path());
    let folder = dir.path().to_owned();
    let second =
        std::thread::spawn(move || Client::connect(&folder, LONG, Kind::Text, || {}).map(drop));
    receive(&mut first, |all| all.contains(&ToInterface::Raise));
    let second = second.join().unwrap();
    assert!(matches!(
        second,
        Err(ConnectError::Refused(Refusal::AlreadyOpen))
    ));
    first.send(go());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    assert!(matches!(event(&server), ServerEvent::Message(_)));
    assert!(server.events().is_empty());
}

#[test]
fn p4_a_frozen_interface_is_replaced_and_its_commands_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 200);
    let mut frozen = client(dir.path());
    let new = client(dir.path());
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    assert_eq!(event(&server), ServerEvent::Connected(Kind::Text));
    // The old one wakes up with a GO in its hands.
    frozen.send(go());
    receive(&mut frozen, |all| {
        all.contains(&ToInterface::Bye(Bye::Replaced))
    });
    new.send(ToEngine::Devices);
    assert_eq!(
        event(&server),
        ServerEvent::Message(Box::new(ToEngine::Devices))
    );
    drop(frozen);
    std::thread::sleep(Duration::from_millis(100));
    assert!(server.events().is_empty(), "nobody misses it");
    assert!(server.is_connected());
}

#[test]
fn closing_says_goodbye() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(dir.path(), 1000);
    let mut client = client(dir.path());
    server.close(LONG);
    receive(&mut client, |all| {
        all.contains(&ToInterface::Bye(Bye::Closed))
    });
}
