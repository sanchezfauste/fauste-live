//! The link with another device over the local network (spec §4.18). Only who
//! knows the code enters, and nobody here can hold the engine.

mod channel;
mod client;
mod code;
mod server;

use std::time::Duration;

use fl_model::Command;
use serde::{Deserialize, Serialize};

use crate::message::ToInterface;

pub use client::{RemoteClient, RemoteError};
pub use code::{Code, Computer};
pub use server::{RemoteEvent, RemoteServer};

/// Each side says at least this often that it is there.
const BEAT: Duration = Duration::from_millis(250);
/// Without a word for so long, the other side is lost (R69).
const SILENCE: Duration = Duration::from_secs(3);

/// The first words of a device.
#[derive(Debug, Serialize, Deserialize)]
struct Hello {
    version: String,
    /// How the operator knows it.
    name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Answer {
    /// The name of the computer.
    Welcome(String),
    /// The engine is of this other version.
    Version(String),
    /// There are as many devices as it takes.
    Full,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum FromDevice {
    Here,
    Order {
        command: Box<Command>,
        /// It was pressed after this beat…
        beat: u64,
        /// …and so long after it, on the clock of the device (R68). It is
        /// less than zero when it was pressed before the beat arrived.
        after_us: i64,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ToDevice {
    Beat(u64),
    Message(Box<ToInterface>),
}

/// What a device may ask for (R67). A new command is out until it is here.
pub(crate) fn is_allowed(command: &Command) -> bool {
    match command {
        Command::Go { .. }
        | Command::Standby(_)
        | Command::StandbyNext
        | Command::StandbyPrevious
        | Command::FadeStopAll
        | Command::StopCue(_)
        | Command::Play(_)
        | Command::Press(_)
        | Command::Seek { .. }
        | Command::LeaveLoop(_)
        | Command::Repeat { .. }
        | Command::NextIn(_)
        | Command::AcceptTimes
        | Command::CancelTime(_)
        | Command::RestoreTime(_)
        | Command::PauseCue(_)
        | Command::ResumeCue(_)
        | Command::PauseAll
        | Command::ResumeAll
        | Command::Black
        | Command::Panic => true,
        Command::SetMode(_) | Command::Edit(_) | Command::Undo | Command::Redo => false,
    }
}

/// Where this computer can be found in its networks. The one that the system
/// would use to go out is the first: the others are often of virtual ones.
pub fn addresses() -> Vec<String> {
    let all = if_addrs::get_if_addrs().unwrap_or_default();
    let mut all: Vec<String> = all
        .into_iter()
        .filter(|one| !one.is_loopback())
        .filter_map(|one| match one.ip() {
            std::net::IpAddr::V4(ip) if !ip.is_link_local() => Some(ip.to_string()),
            _ => None,
        })
        .collect();
    all.sort();
    all.dedup();
    let main = main_address();
    all.sort_by_key(|one| Some(one) != main.as_ref());
    all
}

/// Nothing is sent: the system only chooses the way to an address that is
/// reserved for examples.
fn main_address() -> Option<String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("192.0.2.1:9").ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

/// Reads what a device may say, for the fuzzing.
pub(crate) fn read_any(bytes: &[u8]) {
    let _ = serde_json::from_slice::<FromDevice>(bytes);
    let _ = serde_json::from_slice::<Hello>(bytes);
}
