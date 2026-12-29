//! Messages to other devices (spec of phase 10, §4).

use fl_model::{
    Action, Address, Argument, Command, ControlConfig, CueId, CueKind, Destination, Fault, Message,
    MessageCue, MidiMessage, NewCue, Patch, Problem, Seen, Then, check, osc_arguments,
};

use crate::support::{Stage, audio, show, started};

const FIRST: CueId = CueId(2);

fn message(to: &str, message: Message) -> NewCue {
    let to = to.to_owned();
    NewCue::new("m", CueKind::Message(MessageCue { to, message }))
}

fn osc(address: &str, arguments: &str) -> Message {
    Message::Osc {
        address: address.into(),
        arguments: arguments.into(),
    }
}

fn sent(actions: &[Action]) -> Vec<CueId> {
    let sent = |action: &Action| match action {
        Action::Message { cue } => Some(*cue),
        _ => None,
    };
    actions.iter().filter_map(sent).collect()
}

fn control() -> ControlConfig {
    let destination = |name: &str, address| Destination {
        name: name.into(),
        address,
    };
    ControlConfig {
        destinations: vec![
            destination(
                "Lights",
                Address::Osc {
                    host: "10.0.0.7".into(),
                    port: 8000,
                },
            ),
            destination(
                "Desk",
                Address::Midi {
                    port: "Desk MIDI".into(),
                },
            ),
        ],
        ..ControlConfig::default()
    }
}

#[test]
fn r128_a_message_is_sent_by_its_go_and_the_chain_goes_on_at_once() {
    let mut first = message("Lights", osc("/cue/1", ""));
    first.then = Then::Follow { after_ms: 0 };
    let mut s = Stage::new(vec![first, audio("a"), audio("b")]);
    let actions = s.go();
    assert_eq!(sent(&actions), [FIRST]);
    let mut all = actions;
    all.extend(s.pass(10));
    assert_eq!(started(&all), [CueId(3)]);
    assert_eq!(s.live.standby(), Some(CueId(4)));
}

#[test]
fn r128_its_wait_counts_and_a_stop_ends_it_before_it_is_sent() {
    let mut first = message("Lights", osc("/cue/1", ""));
    first.wait_ms = 500;
    let mut s = Stage::new(vec![first]);
    assert_eq!(sent(&s.go()), []);
    assert_eq!(sent(&s.pass(490)), []);
    assert_eq!(sent(&s.pass(10)), [FIRST]);
    s.apply(Command::Standby(FIRST));
    s.go();
    // The stops send nothing (R133).
    assert_eq!(sent(&s.apply(Command::Panic)), []);
    assert_eq!(sent(&s.pass(5000)), []);
}

#[test]
fn r129_the_bytes_of_each_midi_message() {
    let bytes = |message: MidiMessage| message.bytes();
    let note = MidiMessage::NoteOn {
        channel: 9,
        note: 36,
        velocity: 100,
    };
    assert_eq!(bytes(note), Some(vec![0x99, 36, 100]));
    let off = MidiMessage::NoteOff {
        channel: 0,
        note: 36,
    };
    assert_eq!(bytes(off), Some(vec![0x80, 36, 0]));
    let controller = MidiMessage::Controller {
        channel: 15,
        controller: 7,
        value: 127,
    };
    assert_eq!(bytes(controller), Some(vec![0xBF, 7, 127]));
    let program = MidiMessage::Program {
        channel: 1,
        program: 5,
    };
    assert_eq!(bytes(program), Some(vec![0xC1, 5]));
    // A show is not to be trusted.
    let odd = MidiMessage::NoteOn {
        channel: 16,
        note: 1,
        velocity: 1,
    };
    assert_eq!(bytes(odd), None);
    let odd = MidiMessage::Controller {
        channel: 1,
        controller: 1,
        value: 128,
    };
    assert_eq!(bytes(odd), None);
}

#[test]
fn r129_a_message_in_hexadecimal_is_whole_and_only_one() {
    let bytes = |text: &str| MidiMessage::Bytes(text.into()).bytes();
    let show_control = [0xF0, 0x7F, 0x01, 0x02, 0x01, 0x01, 0x31, 0xF7];
    assert_eq!(
        bytes("F0 7F 01 02 01 01 31 F7"),
        Some(show_control.to_vec())
    );
    assert_eq!(bytes("f07f0102010131f7"), Some(show_control.to_vec()));
    assert_eq!(bytes("90 3C 40"), Some(vec![0x90, 0x3C, 0x40]));
    assert_eq!(bytes("FA"), Some(vec![0xFA]));
    for bad in [
        "",
        "9",
        "90 3C",
        "90 3C 40 90 3C 40",
        "3C 40",
        "90 3C 80",
        "90 3C 40 1",
        "F0 7F",
        "F0 90 F7",
        "F0 F7 F7",
        "F7",
        "GG",
        "ñ0",
        "+1 02",
        "F4",
    ] {
        assert_eq!(bytes(bad), None, "{bad}");
    }
}

#[test]
fn r129_the_arguments_of_osc_as_they_are_written() {
    let text = |text: &str| Argument::Text(text.into());
    let read = osc_arguments(r#"1 -2.5 go "two words" "7" true "a \"b\" \\""#).unwrap();
    let expected = [
        Argument::Int(1),
        Argument::Float(-2.5),
        text("go"),
        text("two words"),
        text("7"),
        Argument::Bool(true),
        text(r#"a "b" \"#),
    ];
    assert_eq!(read, expected);
    assert_eq!(osc_arguments("   "), Some(vec![]));
    assert_eq!(osc_arguments(r#""""#), Some(vec![text("")]));
    // No number of OSC holds it: it is a text.
    assert_eq!(
        osc_arguments("99999999999"),
        Some(vec![text("99999999999")])
    );
    assert_eq!(osc_arguments("inf"), Some(vec![text("inf")]));
    for bad in [r#""open"#, r#"a"b"#, r#""a"b"#] {
        assert_eq!(osc_arguments(bad), None, "{bad}");
    }
}

#[test]
fn r130_a_name_leads_to_the_address_of_this_computer() {
    let control = control();
    let way = |to: &str, message| {
        let to = to.into();
        let cue = MessageCue { to, message };
        cue.way(&control, &["Desk MIDI".into()])
            .map(|d| d.name.clone())
    };
    let program = Message::Midi(MidiMessage::Program {
        channel: 0,
        program: 1,
    });
    assert_eq!(way("Lights", osc("/a", "1")), Ok("Lights".into()));
    assert_eq!(way("Desk", program.clone()), Ok("Desk".into()));
    assert_eq!(way("Video", osc("/a", "")), Err(Fault::Unknown));
    // Each destination speaks one of them.
    assert_eq!(way("Lights", program.clone()), Err(Fault::Unknown));
    for bad in ["", "/", "a", "/a b", "/ñ"] {
        assert_eq!(way("Lights", osc(bad, "")), Err(Fault::Malformed), "{bad}");
    }
    assert_eq!(way("Lights", osc("/a", "\"")), Err(Fault::Malformed));
    let cue = MessageCue {
        to: "Desk".into(),
        message: program,
    };
    assert_eq!(cue.way(&control, &[]).err(), Some(Fault::Unreachable));
}

#[test]
fn r134_it_is_not_sent_to_this_same_application() {
    let mut control = control();
    let cue = MessageCue {
        to: "Lights".into(),
        message: osc("/fauste/go", ""),
    };
    let mut way = |host: &str, port, osc| {
        control.osc = osc;
        control.destinations[0].address = Address::Osc {
            host: host.into(),
            port,
        };
        cue.way(&control, &[]).err()
    };
    assert_eq!(way("127.0.0.1", 9000, true), Some(Fault::Itself));
    assert_eq!(way("::1", 9000, true), Some(Fault::Itself));
    assert_eq!(way("127.0.0.1", 9000, false), None);
    assert_eq!(way("127.0.0.1", 9001, true), None);
    assert_eq!(way("not an address", 9001, true), Some(Fault::Unreachable));
    assert_eq!(way("10.0.0.7", 0, true), Some(Fault::Unreachable));
}

#[test]
fn r136_the_check_says_which_messages_would_not_arrive() {
    let mut off = message("Nobody", osc("/a", ""));
    off.name = "off".into();
    let mut show = show(vec![
        message("Lights", osc("/a", "")),
        message("Lights", osc("a", "")),
        message("Nobody", osc("/a", "")),
        message("Desk", Message::Midi(MidiMessage::Bytes("FA".into()))),
        off,
    ]);
    std::sync::Arc::make_mut(&mut show.cues[4]).off = true;
    let control = control();
    let seen = Seen {
        broken: &|_| false,
        damaged: &|_| false,
        channels: &|_| None,
        length_ms: &|_| None,
        screen: true,
        video: true,
        lost: &[],
        folder: None,
        control: &control,
        midi_outputs: &[],
    };
    let found = check(&show, &Patch::default(), &seen);
    let found: Vec<_> = found
        .into_iter()
        .filter(|problem| matches!(problem, Problem::Unsent(..)))
        .collect();
    let expected = [
        Problem::Unsent(CueId(3), Fault::Malformed),
        Problem::Unsent(CueId(4), Fault::Unknown),
        Problem::Unsent(CueId(5), Fault::Unreachable),
    ];
    assert_eq!(found, expected);
    assert!(expected[0].fails());
}

#[test]
fn a_destination_of_a_damaged_configuration_is_mended() {
    let mut config = fl_model::Config {
        control: control(),
        ..fl_model::Config::default()
    };
    config.control.destinations[0].address = Address::Osc {
        host: "10.0.0.7".into(),
        port: 70_000,
    };
    assert_eq!(config.clamp(), ["control.destinations"]);
    let Address::Osc { port, .. } = &config.control.destinations[0].address else {
        panic!()
    };
    assert_eq!(*port, 65_535);
}
