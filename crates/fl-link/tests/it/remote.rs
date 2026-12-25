//! Another device over the network, with real sockets.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use fl_link::remote::{Code, Computer, RemoteClient, RemoteError, RemoteEvent, RemoteServer};
use fl_link::{LinkNotice, ToInterface};
use fl_model::{Command, Mode};

const LONG: Duration = Duration::from_secs(20);
const GO: Command = Command::Go { repeat: false };

fn free_port() -> u16 {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap().port()
}

struct Net {
    server: RemoteServer,
    code: Code,
    port: u16,
}

impl Net {
    fn new(most: usize) -> Self {
        let (code, port) = (Code::new().unwrap(), free_port());
        let server = RemoteServer::start(port, code.clone(), "Desk", most).unwrap();
        Self { server, code, port }
    }

    fn enter(&self, name: &str) -> Result<RemoteClient, RemoteError> {
        self.through(self.port, name)
    }

    fn through(&self, port: u16, name: &str) -> Result<RemoteClient, RemoteError> {
        RemoteClient::connect("127.0.0.1", port, &self.code, name, || {})
    }

    fn next(&self) -> RemoteEvent {
        self.server.events().recv_timeout(LONG).unwrap()
    }

    fn connected(&self) -> (u64, String) {
        match self.next() {
            RemoteEvent::Connected { id, name } => (id, name),
            event => unreachable!("{event:?}"),
        }
    }

    fn order(&self) -> (Command, Duration) {
        match self.next() {
            RemoteEvent::Order { command, asked, .. } => (*command, asked.elapsed()),
            event => unreachable!("{event:?}"),
        }
    }

    fn is_quiet(&self, for_ms: u64) -> bool {
        let wait = Duration::from_millis(for_ms);
        self.server.events().recv_timeout(wait).is_err()
    }
}

fn hears(client: &mut RemoteClient, wanted: impl Fn(&ToInterface) -> bool) {
    let limit = Instant::now() + LONG;
    while Instant::now() < limit {
        if client.poll().iter().any(&wanted) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    unreachable!("it does not arrive");
}

fn notice(n: u32) -> ToInterface {
    ToInterface::Notice(LinkNotice::FromBackup(n))
}

/// A network between both sides, which can hold what the device says.
struct Wire {
    port: u16,
    holds: Arc<AtomicBool>,
}

impl Wire {
    fn to(port: u16) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let own = listener.local_addr().unwrap().port();
        let holds = Arc::new(AtomicBool::new(false));
        let held = holds.clone();
        std::thread::spawn(move || {
            for device in listener.incoming().flatten() {
                let engine = TcpStream::connect(("127.0.0.1", port)).unwrap();
                let back = (engine.try_clone().unwrap(), device.try_clone().unwrap());
                let held = held.clone();
                std::thread::spawn(move || carry(device, engine, Some(&held)));
                std::thread::spawn(move || carry(back.0, back.1, None));
            }
        });
        Self { port: own, holds }
    }
}

fn carry(mut from: TcpStream, mut to: TcpStream, holds: Option<&AtomicBool>) {
    let mut bytes = [0; 4096];
    while let Ok(read @ 1..) = from.read(&mut bytes) {
        while holds.is_some_and(|holds| holds.load(Ordering::Acquire)) {
            std::thread::sleep(Duration::from_millis(5));
        }
        if to.write_all(&bytes[..read]).is_err() {
            break;
        }
    }
    let _ = to.shutdown(std::net::Shutdown::Both);
}

#[test]
fn r66_who_has_the_code_enters() {
    let net = Net::new(4);
    let mut phone = net.enter("Phone\n on stage").unwrap();
    assert_eq!(phone.name, "Desk");
    let (id, name) = net.connected();
    assert_eq!(name, "Phone on stage");
    assert_eq!(net.server.names(), ["Phone on stage"]);
    net.server.send_to(id, notice(1));
    hears(&mut phone, |message| *message == notice(1));
    phone.order(GO, Instant::now());
    let (command, age) = net.order();
    assert_eq!(command, GO);
    assert!(age < Duration::from_millis(700), "{age:?}");
}

#[test]
fn r66_without_the_code_nobody_enters() {
    let net = Net::new(4);
    let other = Code::new().unwrap();
    let enter = RemoteClient::connect("127.0.0.1", net.port, &other, "X", || {});
    assert_eq!(enter.err(), Some(RemoteError::Code));
    // What is not this protocol, or says too much.
    for words in [&b"GET / HTTP/1.1\r\n\r\n"[..], &[0xFF; 3000], &[0, 0]] {
        let mut stream = TcpStream::connect(("127.0.0.1", net.port)).unwrap();
        let _ = stream.write_all(words);
        let _ = stream.shutdown(std::net::Shutdown::Write);
        let _ = stream.read_to_end(&mut Vec::new());
    }
    assert!(net.is_quiet(200));
    assert!(net.server.names().is_empty());
    assert!(net.enter("Phone").is_ok());
}

#[test]
fn r66_a_greeting_that_was_captured_opens_nothing() {
    let net = Net::new(4);
    // The first record of a good device, kept by who hears the network.
    let spy = TcpListener::bind("127.0.0.1:0").unwrap();
    let place = spy.local_addr().unwrap().port();
    let code = net.code.clone();
    let device = std::thread::spawn(move || {
        RemoteClient::connect("127.0.0.1", place, &code, "Phone", || {}).err()
    });
    let mut heard = spy.accept().unwrap().0;
    let mut length = [0; 2];
    heard.read_exact(&mut length).unwrap();
    let mut greeting = vec![0; u16::from_be_bytes(length).into()];
    heard.read_exact(&mut greeting).unwrap();
    drop(heard);
    assert_eq!(device.join().unwrap(), Some(RemoteError::NoAnswer));
    // Sent again, it is answered, but it does not enter.
    let mut stream = TcpStream::connect(("127.0.0.1", net.port)).unwrap();
    stream.write_all(&length).unwrap();
    stream.write_all(&greeting).unwrap();
    stream.write_all(&[0, 20]).unwrap();
    stream.write_all(&[7; 20]).unwrap();
    let _ = stream.read_to_end(&mut Vec::new());
    assert!(net.is_quiet(200));
    assert!(net.server.names().is_empty());
}

#[test]
fn r66_a_new_code_leaves_the_others_out() {
    let mut net = Net::new(4);
    let mut phone = net.enter("Phone").unwrap();
    net.connected();
    let port = net.port;
    drop(std::mem::replace(&mut net, Net::new(1)));
    let limit = Instant::now() + LONG;
    while phone.is_connected() {
        phone.poll();
        assert!(Instant::now() < limit);
        std::thread::sleep(Duration::from_millis(5));
    }
    // And the port is free.
    let again = RemoteServer::start(port, net.code.clone(), "Desk", 1).unwrap();
    let old = phone;
    drop((old, again));
}

#[test]
fn r67_a_device_cannot_edit_nor_change_the_mode() {
    let net = Net::new(4);
    let phone = net.enter("Phone").unwrap();
    net.connected();
    for command in [
        Command::SetMode(Mode::Rehearsal),
        Command::SetMode(Mode::Show),
        Command::Undo,
        Command::Redo,
    ] {
        phone.order(command, Instant::now());
    }
    phone.order(Command::Panic, Instant::now());
    // Only the last one arrives, and the device stays.
    assert_eq!(net.order().0, Command::Panic);
    assert_eq!(net.server.names().len(), 1);
}

#[test]
fn r68_the_age_of_an_order_counts_what_the_network_held() {
    let net = Net::new(4);
    let wire = Wire::to(net.port);
    let phone = net.through(wire.port, "Phone").unwrap();
    net.connected();
    phone.order(GO, Instant::now());
    assert!(net.order().1 < Duration::from_millis(700));
    // Alive, but late.
    wire.holds.store(true, Ordering::Release);
    let pressed = Instant::now();
    phone.order(GO, pressed);
    std::thread::sleep(Duration::from_millis(1500));
    wire.holds.store(false, Ordering::Release);
    let (_, age) = net.order();
    assert!(age >= Duration::from_millis(1500), "{age:?}");
    assert!(age < pressed.elapsed() + Duration::from_millis(700));
    // The screen was frozen, and only now says it.
    let before = Instant::now().checked_sub(Duration::from_secs(5)).unwrap();
    phone.order(GO, before);
    assert!(net.order().1 >= Duration::from_secs(5));
}

#[test]
fn r69_a_silent_network_is_lost_at_both_sides_and_its_go_too() {
    let net = Net::new(4);
    let wire = Wire::to(net.port);
    let mut phone = net.through(wire.port, "Phone").unwrap();
    let (id, _) = net.connected();
    wire.holds.store(true, Ordering::Release);
    phone.order(GO, Instant::now());
    let gone = RemoteEvent::Gone {
        id,
        name: "Phone".into(),
    };
    assert_eq!(net.next(), gone);
    let limit = Instant::now() + LONG;
    while phone.is_connected() {
        phone.poll();
        assert!(Instant::now() < limit);
        std::thread::sleep(Duration::from_millis(5));
    }
    wire.holds.store(false, Ordering::Release);
    let again = net.through(wire.port, "Phone").unwrap();
    net.connected();
    assert!(net.is_quiet(500), "the old GO is not done");
    again.order(GO, Instant::now());
    assert_eq!(net.order().0, GO);
}

#[test]
fn r69_a_device_that_does_not_read_holds_nobody() {
    let net = Net::new(4);
    let _frozen = net.enter("Frozen").unwrap();
    net.connected();
    let mut other = net.enter("Other").unwrap();
    net.connected();
    let start = Instant::now();
    let error = "x".repeat(100_000);
    for _ in 0..2000 {
        net.server
            .send(&ToInterface::Notice(LinkNotice::Refused(error.clone())));
    }
    net.server.send(&notice(7));
    assert!(start.elapsed() < Duration::from_secs(5), "it never waits");
    hears(&mut other, |message| *message == notice(7));
}

#[test]
fn r66_only_as_many_devices_as_allowed() {
    let net = Net::new(1);
    let phone = net.enter("One").unwrap();
    net.connected();
    assert_eq!(net.enter("Two").err(), Some(RemoteError::Full));
    drop(phone);
    assert!(matches!(net.next(), RemoteEvent::Gone { .. }));
    assert!(net.enter("Two").is_ok());
}

#[test]
fn a_place_that_is_not_there() {
    let code = Code::new().unwrap();
    let reach = |address: &str| {
        let client = RemoteClient::connect(address, free_port(), &code, "X", || {});
        client.err()
    };
    assert_eq!(reach("127.0.0.1"), Some(RemoteError::NoAnswer));
    for address in ["", "  "] {
        assert_eq!(reach(address), Some(RemoteError::Address), "{address}");
    }
}

#[test]
fn r66_the_code_is_typed_in_any_way_and_kept_for_the_user_only() {
    let folder = tempfile::tempdir().unwrap();
    let code = Code::of(folder.path()).unwrap();
    assert_eq!(Code::of(folder.path()).unwrap(), code);
    let text = code.to_string();
    assert_eq!(text.len(), 19, "in groups of four");
    assert!(!format!("{code:?}").contains(&text));
    let odd = text.replace('-', " ").replace('0', "o").replace('1', "l");
    assert_eq!(odd.to_lowercase().parse(), Ok(code.clone()));
    for bad in ["", "ABCD", "ABCD-EFGH-JKMN-PQRU", "ñ234-5678-9ABC-DEFG"] {
        assert!(bad.parse::<Code>().is_err(), "{bad}");
    }
    let new = Code::renew(folder.path()).unwrap();
    assert_ne!(new, code);
    assert_eq!(Code::of(folder.path()).unwrap(), new);
    let place = Computer {
        address: "10.0.0.2".into(),
        code: new,
        active: true,
    };
    assert_eq!(Computer::load(folder.path()), None);
    place.save(folder.path()).unwrap();
    assert_eq!(Computer::load(folder.path()), Some(place));
    #[cfg(unix)]
    for file in std::fs::read_dir(folder.path()).unwrap() {
        use std::os::unix::fs::PermissionsExt;
        let mode = file.unwrap().metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
}
