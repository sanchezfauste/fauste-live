use fl_control::Order;
use fl_control::osc::{LONGEST, orders};
use fl_model::{ControlAction, Level, Strip};
use rosc::{OscBundle, OscMessage, OscPacket, OscTime, OscType, encoder};

pub fn message(addr: &str, args: Vec<OscType>) -> Vec<u8> {
    encoder::encode(&packet(addr, args)).unwrap()
}

fn packet(addr: &str, args: Vec<OscType>) -> OscPacket {
    let addr = addr.to_owned();
    OscPacket::Message(OscMessage { addr, args })
}

#[test]
fn r63_every_address() {
    for (address, action) in [
        ("/fauste/go", ControlAction::Go),
        ("/fauste/stop", ControlAction::FadeStopAll),
        ("/fauste/panic", ControlAction::Panic),
        ("/fauste/pause", ControlAction::Pause),
        ("/fauste/resume", ControlAction::Resume),
        ("/fauste/black", ControlAction::Black),
        ("/fauste/next", ControlAction::Next),
        ("/fauste/previous", ControlAction::Previous),
        ("/fauste/panel/12", ControlAction::Panel(12)),
    ] {
        let order = [Order::Do(action)];
        assert_eq!(orders(&message(address, vec![])), order);
        assert_eq!(orders(&message(address, vec![OscType::Float(1.0)])), order);
    }
    let number = OscType::String("2.1".into());
    let standby = orders(&message("/fauste/standby", vec![number]));
    assert_eq!(standby, [Order::Standby("2.1".into())]);
    let standby = orders(&message("/fauste/standby", vec![OscType::Int(0)]));
    assert_eq!(standby, [Order::Standby("0".into())]);
}

#[test]
fn r63_a_release_does_nothing() {
    for release in [
        OscType::Int(0),
        OscType::Long(0),
        OscType::Float(0.0),
        OscType::Double(0.0),
        OscType::Bool(false),
    ] {
        assert_eq!(orders(&message("/fauste/go", vec![release])), []);
    }
}

#[test]
fn r163_the_strip_of_an_output() {
    let of = |what: &str, args: Vec<OscType>| {
        let address = format!("/fauste/output/2/{what}");
        orders(&message(&address, args))
    };
    let change = |change| vec![Order::Output { place: 2, change }];
    let level = |db| change(Strip::Level(Level::new(db)));
    assert_eq!(of("level", vec![OscType::Float(-6.0)]), level(-6.0));
    // Here a 0 is a value and not a release.
    assert_eq!(of("level", vec![OscType::Int(0)]), level(0.0));
    let silence = change(Strip::Level(Level::OFF));
    for low in [-60.0, -500.0, f32::NEG_INFINITY] {
        assert_eq!(of("level", vec![OscType::Float(low)]), silence);
    }
    assert_eq!(of("fader", vec![OscType::Float(0.0)]), silence);
    assert_eq!(of("fader", vec![OscType::Float(7.0)]), level(12.0));
    assert_eq!(of("mute", vec![]), change(Strip::TurnMute));
    assert_eq!(
        of("mute", vec![OscType::Int(1)]),
        change(Strip::Muted(true))
    );
    assert_eq!(
        of("mute", vec![OscType::Bool(false)]),
        change(Strip::Muted(false))
    );
    for wrong in ["level", "fader", "", "x"] {
        assert_eq!(of(wrong, vec![]), []);
    }
    assert_eq!(of("level", vec![OscType::Float(f32::NAN)]), []);
    assert_eq!(orders(&message("/fauste/output/x/mute", vec![])), []);
}

#[test]
fn r65_what_is_not_understood_is_ignored() {
    for address in [
        "/go",
        "/fauste",
        "/fauste/",
        "/fauste/gone",
        "/fauste/panel/",
        "/fauste/panel/x",
        "/fauste/panel/-1",
        "/fauste/standby",
    ] {
        assert_eq!(orders(&message(address, vec![])), [], "{address}");
    }
    let good = message("/fauste/go", vec![OscType::Int(1)]);
    for cut in 0..good.len() {
        let _ = orders(&good[..cut]);
    }
    assert_eq!(orders(&[0; LONGEST]), []);
    assert_eq!(orders(&[0xFF; LONGEST + 1]), []);
}

#[test]
fn r63_a_bundle_is_done_in_its_order_and_a_deep_one_breaks_nothing() {
    let bundle = |content| {
        let timetag = OscTime {
            seconds: 0,
            fractional: 1,
        };
        OscPacket::Bundle(OscBundle { timetag, content })
    };
    let two = bundle(vec![
        packet("/fauste/next", vec![]),
        packet("/fauste/go", vec![]),
    ]);
    let done = orders(&encoder::encode(&two).unwrap());
    let next = Order::Do(ControlAction::Next);
    assert_eq!(done, [next, Order::Do(ControlAction::Go)]);
    let mut deep = packet("/fauste/go", vec![]);
    let mut datagram = encoder::encode(&deep).unwrap();
    while datagram.len() <= LONGEST {
        assert_eq!(orders(&datagram).len(), 1);
        deep = bundle(vec![deep]);
        datagram = encoder::encode(&deep).unwrap();
    }
    assert_eq!(orders(&datagram), []);
}
