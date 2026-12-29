//! From the messages of OSC to orders.

use fl_model::ControlAction;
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
