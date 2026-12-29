//! Messages to other devices (spec of phase 10, §4).

use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};
use fl_control::{Outlet, Outputs, Port, SendBytes, Told};
use fl_model::{
    Address, ControlConfig, CueId, Destination, Fault, Message, MessageCue, MidiMessage, Outgoing,
    Unsent,
};

const LONG: Duration = Duration::from_secs(20);

/// Outputs that the test plugs, and may hang.
#[derive(Clone)]
struct Fake {
    ports: Arc<Mutex<Vec<Port>>>,
    sent: Sender<(String, Vec<u8>)>,
    /// The one with this id does not return.
    hangs: Arc<Mutex<String>>,
}

impl Fake {
    fn plug(&self, name: &str, id: &str) {
        let (id, name) = (id.into(), name.into());
        self.ports.lock().unwrap().push(Port { id, name });
    }
}

impl Outputs for Fake {
    fn ports(&self) -> Vec<Port> {
        self.ports.lock().unwrap().clone()
    }

    fn open(&self, port: &Port) -> Result<SendBytes, String> {
        let (fake, id) = (self.clone(), port.id.clone());
        Ok(Box::new(move |bytes| {
            while *fake.hangs.lock().unwrap() == id {
                std::thread::sleep(Duration::from_millis(5));
            }
            if !fake.ports().iter().any(|port| port.id == id) {
                return Err("it broke".to_owned());
            }
            fake.sent.send((id.clone(), bytes.to_vec())).unwrap();
            Ok(())
        }))
    }
}

struct Bench {
    fake: Fake,
    sent: Receiver<(String, Vec<u8>)>,
    queue: Sender<Outgoing>,
    outlet: Outlet,
}

fn midi(name: &str, port: &str) -> Destination {
    let (name, port) = (name.into(), port.into());
    let address = Address::Midi { port };
    Destination { name, address }
}

fn osc(name: &str, port: u16) -> Destination {
    let address = Address::Osc {
        host: "127.0.0.1".into(),
        port: port.into(),
    };
    let name = name.into();
    Destination { name, address }
}

fn config(destinations: Vec<Destination>) -> ControlConfig {
    ControlConfig {
        destinations,
        ..ControlConfig::default()
    }
}

impl Bench {
    fn new(ports: &[(&str, &str)], destinations: Vec<Destination>) -> Self {
        let (send, sent) = unbounded();
        let fake = Fake {
            ports: Arc::default(),
            sent: send,
            hangs: Arc::default(),
        };
        for (name, id) in ports {
            fake.plug(name, id);
        }
        let (queue, waiting) = unbounded();
        let outputs = Arc::new(fake.clone());
        let outlet = Outlet::spawn(&config(destinations), outputs, waiting).unwrap();
        Self {
            fake,
            sent,
            queue,
            outlet,
        }
    }

    fn send(&self, cue: u64, to: &str, message: Message) {
        self.send_of(cue, to, message, Instant::now());
    }

    fn send_of(&self, cue: u64, to: &str, message: Message, at: Instant) {
        let message = MessageCue {
            to: to.into(),
            message,
        };
        let cue = CueId(cue);
        self.queue.send(Outgoing { cue, message, at }).unwrap();
    }

    fn told(&self) -> Told {
        self.outlet.told().recv_timeout(LONG).unwrap()
    }

    fn sent(&self) -> (String, Vec<u8>) {
        self.sent.recv_timeout(LONG).unwrap()
    }
}

fn program(program: u8) -> Message {
    let channel = 0;
    Message::Midi(MidiMessage::Program { channel, program })
}

fn outputs(names: &[&str]) -> Told {
    Told::Outputs(names.iter().map(|&name| name.to_owned()).collect())
}

fn not_sent(cue: u64, to: &str, why: Unsent) -> Told {
    let (cue, to) = (CueId(cue), to.into());
    Told::NotSent { cue, to, why }
}

#[test]
fn r128_an_osc_message_arrives_as_it_was_written() {
    let device = UdpSocket::bind("127.0.0.1:0").unwrap();
    device.set_read_timeout(Some(LONG)).unwrap();
    let port = device.local_addr().unwrap().port();
    let bench = Bench::new(&[], vec![osc("Lights", port)]);
    let message = Message::Osc {
        address: "/cue/go".into(),
        arguments: r#"7 0.5 "main list""#.into(),
    };
    bench.send(1, "Lights", message);
    let mut datagram = [0; 200];
    let (read, _) = device.recv_from(&mut datagram).unwrap();
    let mut expected = b"/cue/go\0,ifs\0\0\0\0".to_vec();
    expected.extend(7_i32.to_be_bytes());
    expected.extend(0.5_f32.to_be_bytes());
    expected.extend(b"main list\0\0\0");
    assert_eq!(datagram[..read], expected);
}

#[test]
fn r131_what_cannot_be_sent_is_told() {
    let bench = Bench::new(&[], vec![midi("Desk", "Desk MIDI")]);
    bench.send(1, "Nobody", program(1));
    let unknown = Unsent::Fault(Fault::Unknown);
    assert_eq!(bench.told(), not_sent(1, "Nobody", unknown));
    bench.send(2, "Desk", program(1));
    let unreachable = Unsent::Fault(Fault::Unreachable);
    assert_eq!(bench.told(), not_sent(2, "Desk", unreachable));
}

#[test]
fn r132_one_that_hangs_holds_nobody_else_and_what_is_late_is_discarded() {
    let ports = [("Desk", "1"), ("Lamp", "2")];
    let bench = Bench::new(&ports, vec![midi("Desk", "Desk"), midi("Lamp", "Lamp")]);
    assert_eq!(bench.told(), outputs(&["Desk", "Lamp"]));
    *bench.fake.hangs.lock().unwrap() = "1".into();
    bench.send(1, "Desk", program(1));
    bench.send(2, "Desk", program(2));
    bench.send(3, "Lamp", program(3));
    assert_eq!(bench.sent(), ("2".into(), vec![0xC0, 3]));
    std::thread::sleep(Duration::from_millis(1100));
    bench.fake.hangs.lock().unwrap().clear();
    assert_eq!(bench.sent(), ("1".into(), vec![0xC0, 1]));
    assert_eq!(bench.told(), not_sent(2, "Desk", Unsent::Late));
    bench.send(4, "Desk", program(4));
    assert_eq!(bench.sent(), ("1".into(), vec![0xC0, 4]));
}

#[test]
fn r132_a_queue_that_is_full_is_told() {
    let bench = Bench::new(&[("Desk", "1")], vec![midi("Desk", "Desk")]);
    assert_eq!(bench.told(), outputs(&["Desk"]));
    *bench.fake.hangs.lock().unwrap() = "1".into();
    for cue in 0..80 {
        bench.send(cue, "Desk", program(1));
    }
    let Told::NotSent { why, .. } = bench.told() else {
        panic!()
    };
    assert_eq!(why, Unsent::Late);
    bench.fake.hangs.lock().unwrap().clear();
}

#[test]
fn r135_an_output_that_goes_and_returns_is_told_and_used_again() {
    let bench = Bench::new(&[("Desk", "20:0")], vec![midi("Lights", "Desk")]);
    assert_eq!(bench.told(), outputs(&["Desk"]));
    bench.fake.ports.lock().unwrap().clear();
    let name = || "Lights".to_owned();
    assert_eq!(bench.told(), outputs(&[]));
    let gone = Told::Destination {
        name: name(),
        lost: true,
    };
    assert_eq!(bench.told(), gone);
    bench.fake.plug("Desk", "24:0");
    assert_eq!(bench.told(), outputs(&["Desk"]));
    let back = Told::Destination {
        name: name(),
        lost: false,
    };
    assert_eq!(bench.told(), back);
    bench.send(1, "Lights", program(9));
    assert_eq!(bench.sent(), ("24:0".into(), vec![0xC0, 9]));
}

#[test]
fn r135_one_that_returns_before_anybody_looks_is_used_again() {
    let bench = Bench::new(&[("Desk", "20:0")], vec![midi("Desk", "Desk")]);
    assert_eq!(bench.told(), outputs(&["Desk"]));
    bench.fake.ports.lock().unwrap()[0].id = "24:0".into();
    // Until it is looked at, once a second.
    let limit = Instant::now() + LONG;
    while bench.sent.is_empty() {
        assert!(Instant::now() < limit, "it never arrives");
        bench.send(1, "Desk", program(9));
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(bench.sent(), ("24:0".into(), vec![0xC0, 9]));
}

#[test]
fn r131_what_the_system_says_is_told() {
    let bench = Bench::new(&[("Desk", "1")], vec![midi("Desk", "Desk")]);
    assert_eq!(bench.told(), outputs(&["Desk"]));
    // Unplugged, and nobody has looked yet.
    bench.fake.ports.lock().unwrap().clear();
    bench.send(1, "Desk", program(1));
    let told: Vec<Told> = (0..3).map(|_| bench.told()).collect();
    let failed = not_sent(1, "Desk", Unsent::Failed("it broke".into()));
    let gone = not_sent(1, "Desk", Unsent::Fault(Fault::Unreachable));
    assert!(told.contains(&failed) || told.contains(&gone), "{told:?}");
}

#[test]
fn r130_a_change_of_the_destinations_takes_effect() {
    let bench = Bench::new(&[("A", "1"), ("B", "2")], vec![midi("Desk", "A")]);
    assert_eq!(bench.told(), outputs(&["A", "B"]));
    bench.outlet.set_config(&config(vec![midi("Desk", "B")]));
    std::thread::sleep(Duration::from_millis(100));
    bench.send(1, "Desk", program(1));
    assert_eq!(bench.sent(), ("2".into(), vec![0xC0, 1]));
}

/// With the MIDI of the system, where there is one.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "it needs the MIDI of the system"]
fn the_outputs_of_the_system_are_used() {
    use fl_control::{Inputs, SystemInputs, SystemOutputs};
    use midir::os::unix::VirtualInput;

    let (send, heard) = unbounded();
    let input = midir::MidiInput::new("Test desk").unwrap();
    let on = move |_: u64, bytes: &[u8], (): &mut ()| send.send(bytes.to_vec()).unwrap();
    let _desk = input.create_virtual("In", on, ()).unwrap();
    let (queue, waiting) = unbounded();
    let name = "Test desk:In";
    let config = config(vec![midi("Desk", name)]);
    let outlet = Outlet::spawn(&config, Arc::new(SystemOutputs), waiting).unwrap();
    let Told::Outputs(names) = outlet.told().recv_timeout(LONG).unwrap() else {
        panic!()
    };
    assert!(names.contains(&name.to_owned()), "{names:?}");
    std::thread::sleep(Duration::from_millis(300));
    let message = Message::Midi(MidiMessage::Bytes("F0 7F 01 02 01 01 31 F7".into()));
    let (cue, to, at) = (CueId(1), "Desk".into(), Instant::now());
    let message = MessageCue { to, message };
    queue.send(Outgoing { cue, message, at }).unwrap();
    let bytes = heard.recv_timeout(LONG).unwrap();
    assert_eq!(bytes, [0xF0, 0x7F, 1, 2, 1, 1, 0x31, 0xF7]);
    // It does not hear itself (R134).
    let inputs = SystemInputs.ports();
    let own = |port: &Port| port.name.contains("Messages");
    assert!(!inputs.iter().any(own), "{inputs:?}");
}
