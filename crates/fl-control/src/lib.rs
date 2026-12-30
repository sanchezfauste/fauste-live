//! What arrives from controllers and other programs, as orders for the show
//! (spec §4.17), and the messages of the show to other devices (spec of phase
//! 10). Nothing here can hold the engine.
#![deny(clippy::indexing_slicing)]

mod inputs;
pub mod midi;
pub mod osc;
mod outlet;
mod outputs;
mod worker;

use std::time::Instant;

use fl_model::{ControlAction, Strip, Trigger};
use serde::{Deserialize, Serialize};

pub use inputs::{Inputs, OnMessage, Port, SystemInputs};
pub use outlet::{Outlet, Told};
pub use outputs::{Outputs, SendBytes, SystemOutputs};
pub use worker::Control;

/// What somebody outside asks for.
#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Do(ControlAction),
    /// The first cue of the list with this number, on standby.
    Standby(String),
    /// The strip of the output in this place, from 1 (R163, R164).
    Output {
        place: u32,
        change: Strip,
    },
}

/// What there is at the other side.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    /// The MIDI inputs that are heard.
    pub inputs: Vec<String>,
    /// Why there is no OSC, when it is on.
    pub osc_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Order {
        order: Order,
        /// When it arrived.
        at: Instant,
    },
    /// It was asked for, and does nothing else.
    Learnt(Trigger),
    Status(Status),
    /// An input was unplugged, or is there again (R65).
    Input {
        name: String,
        lost: bool,
    },
}
