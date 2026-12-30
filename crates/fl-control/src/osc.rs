//! From the messages of OSC to orders.

use fl_model::{Argument, ControlAction, Desk, Level, Strip, osc_arguments};
use rosc::{OscMessage, OscPacket, OscType};

use crate::Order;

/// The longest datagram that is read. It also bounds how deep a bundle can
/// hold others.
pub const LONGEST: usize = 1024;

/// The orders of a datagram, at once and in their order. What cannot be
/// understood is left out (R65).
pub fn orders(datagram: &[u8]) -> Vec<Order> {
    let mut orders = Vec::new();
    if datagram.len() <= LONGEST
        && let Ok((_, packet)) = rosc::decoder::decode_udp(datagram)
    {
        collect(&packet, &mut orders);
    }
    orders
}

fn collect(packet: &OscPacket, orders: &mut Vec<Order>) {
    match packet {
        OscPacket::Message(message) => orders.extend(order(message)),
        OscPacket::Bundle(bundle) => {
            for packet in &bundle.content {
                collect(packet, orders);
            }
        }
    }
}

fn order(message: &OscMessage) -> Option<Order> {
    let what = message.addr.strip_prefix("/fauste/")?;
    let first = message.args.first();
    if what == "standby" {
        return match first? {
            OscType::String(number) => Some(Order::Standby(number.clone())),
            OscType::Int(number) => Some(Order::Standby(number.to_string())),
            _ => None,
        };
    }
    if let Some(output) = what.strip_prefix("output/") {
        let (place, what) = output.split_once('/')?;
        let place = place.parse().ok()?;
        let change = strip(what, first)?;
        return Some(Order::Output { place, change });
    }
    if first.is_some_and(is_release) {
        return None;
    }
    let action = match what {
        "go" => ControlAction::Go,
        "stop" => ControlAction::FadeStopAll,
        "panic" => ControlAction::Panic,
        "next" => ControlAction::Next,
        "previous" => ControlAction::Previous,
        "pause" => ControlAction::Pause,
        "resume" => ControlAction::Resume,
        "black" => ControlAction::Black,
        what => {
            let place = what.strip_prefix("panel/")?.parse().ok()?;
            ControlAction::Panel(place)
        }
    };
    Some(Order::Do(action))
}

/// What a message says of an output (R163). Here a 0 is a value.
fn strip(what: &str, first: Option<&OscType>) -> Option<Strip> {
    match (what, first) {
        ("mute", None) => Some(Strip::TurnMute),
        ("mute", Some(value)) => Some(Strip::Muted(number(value)? != 0.0)),
        ("level", Some(value)) => Some(Strip::Level(match number(value)? {
            db if db <= Desk::LOW => Level::OFF,
            db => Level::new(db),
        })),
        ("fader", Some(value)) => Some(Strip::Level(Desk::OUTPUT.level(number(value)?))),
        _ => None,
    }
}

fn number(argument: &OscType) -> Option<f32> {
    let number = match argument {
        OscType::Int(value) => *value as f32,
        OscType::Long(value) => *value as f32,
        OscType::Float(value) => *value,
        OscType::Double(value) => *value as f32,
        OscType::Bool(value) => f32::from(u8::from(*value)),
        _ => return None,
    };
    // Without an end it is silence, or the top.
    (!number.is_nan()).then_some(number)
}

/// The datagram of a message to another device. `None`: it is not well written.
pub fn datagram(address: &str, arguments: &str) -> Option<Vec<u8>> {
    let arguments = osc_arguments(arguments)?.into_iter();
    let args = arguments.map(|argument| match argument {
        Argument::Int(value) => OscType::Int(value),
        Argument::Float(value) => OscType::Float(value),
        Argument::Bool(value) => OscType::Bool(value),
        Argument::Text(value) => OscType::String(value),
    });
    let message = OscMessage {
        addr: address.to_owned(),
        args: args.collect(),
    };
    rosc::encoder::encode(&OscPacket::Message(message)).ok()
}

/// Many send 1 when a button goes down and 0 when it goes up.
fn is_release(argument: &OscType) -> bool {
    match argument {
        OscType::Int(value) => *value == 0,
        OscType::Long(value) => *value == 0,
        OscType::Float(value) => *value == 0.0,
        OscType::Double(value) => *value == 0.0,
        OscType::Bool(value) => !value,
        _ => false,
    }
}
