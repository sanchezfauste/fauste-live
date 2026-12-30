use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fl_control::{Control, Event, Inputs, OnMessage, Order, Port, Status};
use fl_model::{ControlAction, ControlConfig, Strip, Trigger};

use crate::osc::message;

const LONG: Duration = Duration::from_secs(20);
const PAD: Trigger = Trigger::Note {
    channel: 0,
    note: 60,
};
const PRESS: [u8; 3] = [0x90, 60, 100];

type Plugged = (Port, Option<OnMessage>);

/// Inputs that the test plugs and plays.
#[derive(Clone, Default)]
struct Fake(Arc<Mutex<Vec<Plugged>>>);

impl Fake {
    fn plug(&self, name: &str, id: &str) {
        let port = Port {
            id: id.into(),
            name: name.into(),
        };
        self.0.lock().unwrap().push((port, None));
    }

    fn unplug(&self, id: &str) {
        self.0.lock().unwrap().retain(|(port, _)| port.id != id);
    }

    fn play(&self, id: &str, message: &[u8]) {
        let mut ports = self.0.lock().unwrap();
        let port = ports.iter_mut().find(|(port, _)| port.id == id).unwrap();
        port.1.as_mut().expect("it is heard")(message);
    }
}

impl Inputs for Fake {
    fn ports(&mut self) -> Vec<Port> {
        let ports = self.0.lock().unwrap();
        ports.iter().map(|(port, _)| port.clone()).collect()
    }

    fn open(&mut self, port: &Port, heard: OnMessage) -> Result<Box<dyn std::any::Any>, String> {
        let mut ports = self.0.lock().unwrap();
        let found = ports.iter_mut().find(|(open, _)| open == port);
        found.ok_or("gone")?.1 = Some(heard);
        Ok(Box::new(()))
    }
}

fn midi() -> ControlConfig {
    let mut config = ControlConfig {
        midi: true,
        ..ControlConfig::default()
    };
    config.bind(ControlAction::Go, Some(PAD));
    config
}

fn next(control: &Control) -> Event {
    control.events().recv_timeout(LONG).unwrap()
}

fn is_quiet(control: &Control) -> bool {
    let wait = Duration::from_millis(100);
    control.events().recv_timeout(wait).is_err()
}

fn status(inputs: &[&str]) -> Event {
    Event::Status(Status {
        inputs: inputs.iter().map(|&name| name.to_owned()).collect(),
        osc_error: None,
    })
}

fn is_go(event: &Event) -> bool {
    matches!(
        event,
        Event::Order {
            order: Order::Do(ControlAction::Go),
            ..
        }
    )
}

#[test]
fn r61_nothing_is_heard_until_it_is_turned_on() {
    let fake = Fake::default();
    fake.plug("Pads", "1");
    let config = ControlConfig {
        midi: false,
        ..midi()
    };
    let control = Control::spawn(&config, Box::new(fake.clone())).unwrap();
    assert!(is_quiet(&control));
    assert!(fake.0.lock().unwrap()[0].1.is_none());
    control.set_config(&midi());
    assert_eq!(next(&control), status(&["Pads"]));
    fake.play("1", &PRESS);
    assert!(is_go(&next(&control)));
    // One that does nothing.
    fake.play("1", &[0x90, 61, 100]);
    assert!(is_quiet(&control));
}

#[test]
fn r62_a_message_to_learn_does_nothing_else() {
    let fake = Fake::default();
    fake.plug("Pads", "1");
    let control = Control::spawn(&midi(), Box::new(fake.clone())).unwrap();
    assert_eq!(next(&control), status(&["Pads"]));
    control.learn(true);
    fake.play("1", &PRESS);
    assert_eq!(next(&control), Event::Learnt(PAD));
    // Only the first one.
    fake.play("1", &PRESS);
    assert!(is_go(&next(&control)));
    control.learn(true);
    control.learn(false);
    fake.play("1", &PRESS);
    assert!(is_go(&next(&control)));
}

#[test]
fn r164_the_fader_of_a_controller_says_where_it_is() {
    let fader = Trigger::Controller {
        channel: 0,
        controller: 7,
    };
    let mut config = midi();
    config.bind(ControlAction::Level(2), Some(fader));
    let fake = Fake::default();
    fake.plug("Desk", "1");
    let control = Control::spawn(&config, Box::new(fake.clone())).unwrap();
    assert_eq!(next(&control), status(&["Desk"]));
    for value in [0, 63, 64, 64, 127] {
        fake.play("1", &[0xB0, 7, value]);
        let Event::Order { order, .. } = next(&control) else {
            panic!("no order");
        };
        let change = Strip::Travel(f32::from(value) / 127.0);
        assert_eq!(order, Order::Output { place: 2, change });
    }
    // Taught again: it moves nothing meanwhile.
    control.learn(true);
    fake.play("1", &[0xB0, 7, 10]);
    assert!(is_quiet(&control));
    fake.play("1", &[0xB0, 7, 90]);
    assert_eq!(next(&control), Event::Learnt(fader));
}

#[test]
fn r65_an_input_goes_and_comes_back_with_another_identity() {
    let fake = Fake::default();
    fake.plug("Pedal", "1");
    let control = Control::spawn(&midi(), Box::new(fake.clone())).unwrap();
    assert_eq!(next(&control), status(&["Pedal"]));
    fake.unplug("1");
    let input = |lost| Event::Input {
        name: "Pedal".into(),
        lost,
    };
    assert_eq!(next(&control), input(true));
    assert_eq!(next(&control), status(&[]));
    fake.plug("Pedal", "2");
    assert_eq!(next(&control), input(false));
    assert_eq!(next(&control), status(&["Pedal"]));
    fake.play("2", &PRESS);
    assert!(is_go(&next(&control)));
}

#[test]
fn r65_an_input_that_comes_back_at_once_is_heard_and_nothing_is_told() {
    let fake = Fake::default();
    fake.plug("Pedal", "1");
    let control = Control::spawn(&midi(), Box::new(fake.clone())).unwrap();
    assert_eq!(next(&control), status(&["Pedal"]));
    // Between two looks.
    let again = Port {
        id: "2".into(),
        name: "Pedal".into(),
    };
    fake.0.lock().unwrap()[0] = (again, None);
    let limit = Instant::now() + LONG;
    while fake.0.lock().unwrap()[0].1.is_none() {
        assert!(Instant::now() < limit, "it is not heard");
        std::thread::sleep(Duration::from_millis(20));
    }
    fake.play("2", &PRESS);
    assert!(is_go(&next(&control)));
}

/// A port that nobody uses, as far as can be known.
fn free_port() -> u16 {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.local_addr().unwrap().port()
}

fn osc(port: u16) -> ControlConfig {
    ControlConfig {
        osc: true,
        osc_port: port.into(),
        ..ControlConfig::default()
    }
}

/// Sends until it is heard: the port may not be open yet.
fn send_until_heard(control: &Control, port: u16) -> Event {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let limit = Instant::now() + LONG;
    while Instant::now() < limit {
        let _ = socket.send_to(&message("/fauste/go", vec![]), ("127.0.0.1", port));
        let wait = Duration::from_millis(50);
        if let Ok(event) = control.events().recv_timeout(wait) {
            return event;
        }
    }
    unreachable!("nothing is heard")
}

#[test]
fn r63_osc_is_heard_and_its_port_is_left_free() {
    let port = free_port();
    let control = Control::spawn(&osc(port), Box::new(Fake::default())).unwrap();
    assert!(is_go(&send_until_heard(&control, port)));
    // What is not understood does not stop it.
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.send_to(&[0xFF; 1200], ("127.0.0.1", port)).unwrap();
    socket.send_to(b"#bundle", ("127.0.0.1", port)).unwrap();
    assert!(is_go(&send_until_heard(&control, port)));
    control.set_config(&ControlConfig::default());
    let limit = Instant::now() + LONG;
    while UdpSocket::bind(("127.0.0.1", port)).is_err() {
        assert!(Instant::now() < limit);
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn r65_a_busy_port_is_told_and_taken_when_it_is_free() {
    let other = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = other.local_addr().unwrap().port();
    let control = Control::spawn(&osc(port), Box::new(Fake::default())).unwrap();
    match next(&control) {
        Event::Status(status) => assert!(status.osc_error.is_some()),
        event => unreachable!("{event:?}"),
    }
    drop(other);
    assert_eq!(next(&control), status(&[]));
    assert!(is_go(&send_until_heard(&control, port)));
}

/// With a virtual port, which needs the MIDI of the system.
#[cfg(unix)]
#[test]
#[ignore = "it needs the MIDI of the system"]
fn r61_the_inputs_of_the_system_are_heard() {
    use midir::os::unix::VirtualOutput;
    let control = Control::spawn(&midi(), Box::new(fl_control::SystemInputs)).unwrap();
    std::thread::sleep(Duration::from_millis(1500));
    let output = midir::MidiOutput::new("A test").unwrap();
    // It is plugged with the application open.
    let mut pad = output.create_virtual("Pad of the test").unwrap();
    let heard = |wanted: &dyn Fn(&Event) -> bool| {
        let limit = Instant::now() + LONG;
        while Instant::now() < limit {
            if control
                .events()
                .recv_timeout(LONG)
                .is_ok_and(|event| wanted(&event))
            {
                return;
            }
        }
        unreachable!("it is not heard");
    };
    heard(
        &|event| matches!(event, Event::Status(s) if s.inputs.iter().any(|i| i.contains("Pad of the test"))),
    );
    pad.send(&PRESS).unwrap();
    heard(&is_go);
    pad.close();
    heard(&|event| matches!(event, Event::Input { lost: true, .. }));
}
