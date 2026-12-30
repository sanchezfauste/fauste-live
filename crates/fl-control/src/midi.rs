//! From the messages of MIDI to presses.

use std::collections::HashMap;

use fl_model::Trigger;

/// Where a controller goes from released to pressed.
const MIDDLE: u8 = 64;

/// Where a controller is, from 0 to 1, if the message says so (R164).
pub fn travel(message: &[u8]) -> Option<(Trigger, f32)> {
    let [status @ 0xB0..=0xBF, controller @ 0..=127, value @ 0..=127] = *message else {
        return None;
    };
    let channel = status & 0x0F;
    let trigger = Trigger::Controller {
        channel,
        controller,
    };
    Some((trigger, f32::from(value) / 127.0))
}

/// The values that the controllers had.
#[derive(Debug, Default)]
pub struct Presses(HashMap<(u8, u8), u8>);

impl Presses {
    /// The press that a message is, if it is one (R62).
    pub fn press(&mut self, message: &[u8]) -> Option<Trigger> {
        let (status, first) = (*message.first()?, *message.get(1)?);
        let channel = status & 0x0F;
        if first > 127 {
            return None;
        }
        match status & 0xF0 {
            0x90 => {
                // With no force it is a release.
                let force = *message.get(2)?;
                (1..=127).contains(&force).then_some(Trigger::Note {
                    channel,
                    note: first,
                })
            }
            0xB0 => {
                let value = *message.get(2).filter(|value| **value <= 127)?;
                let before = self.0.insert((channel, first), value);
                // Some send the same value at each press, and nothing when
                // they are released.
                let pressed = value >= MIDDLE
                    && before.is_none_or(|before| before < MIDDLE || before == value);
                pressed.then_some(Trigger::Controller {
                    channel,
                    controller: first,
                })
            }
            0xC0 => Some(Trigger::Program {
                channel,
                program: first,
            }),
            _ => None,
        }
    }
}
