//! Messages to other devices (spec of phase 10, §4). Nothing here sends: it
//! says what is sent, where, and what is wrong with it.

use std::net::IpAddr;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::{ControlConfig, CueId};

/// Sends one message (R128).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageCue {
    /// The name of its destination, which each computer knows (R130).
    pub to: String,
    pub message: Message,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    Midi(MidiMessage),
    Osc {
        address: String,
        /// As the operator writes them: [`osc_arguments`].
        #[serde(default)]
        arguments: String,
    },
}

/// Channels, notes and the rest count from 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MidiMessage {
    NoteOn {
        channel: u8,
        note: u8,
        velocity: u8,
    },
    NoteOff {
        channel: u8,
        note: u8,
    },
    Controller {
        channel: u8,
        controller: u8,
        value: u8,
    },
    Program {
        channel: u8,
        program: u8,
    },
    /// One whole message, in hexadecimal.
    Bytes(String),
}

/// An argument of OSC.
#[derive(Debug, Clone, PartialEq)]
pub enum Argument {
    Int(i32),
    Float(f32),
    Bool(bool),
    Text(String),
}

/// Where the messages with a name go in this computer (R130).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destination {
    pub name: String,
    pub address: Address,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Address {
    /// The name of an output of the system.
    Midi { port: String },
    /// `host`: an IP address. A name may take seconds to be looked up.
    Osc { host: String, port: u32 },
}

/// Why a message would not arrive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    /// It is not well written (R129).
    Malformed,
    /// This computer has no destination with that name for it.
    Unknown,
    /// Its MIDI output is not connected, or its address is not one.
    Unreachable,
    /// It would control this same show (R134).
    Itself,
}

/// Why a message did not leave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unsent {
    Fault(Fault),
    /// Those before it held it for too long (R132).
    Late,
    /// What the system said.
    Failed(String),
}

/// A message on its way out.
#[derive(Debug, Clone)]
pub struct Outgoing {
    pub cue: CueId,
    pub message: MessageCue,
    /// When it had to leave.
    pub at: Instant,
}

impl Message {
    fn is_whole(&self) -> bool {
        match self {
            Self::Midi(message) => message.bytes().is_some(),
            Self::Osc { address, arguments } => {
                let path = address.strip_prefix('/');
                path.is_some_and(|path| {
                    !path.is_empty() && path.bytes().all(|byte| byte.is_ascii_graphic())
                }) && osc_arguments(arguments).is_some()
            }
        }
    }
}

impl MidiMessage {
    /// What is sent. `None`: a value is out of its range, or the text is not
    /// one message.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        let bytes = match self {
            Self::NoteOn {
                channel,
                note,
                velocity,
            } => vec![status(0x90, *channel)?, *note, *velocity],
            Self::NoteOff { channel, note } => vec![status(0x80, *channel)?, *note, 0],
            Self::Controller {
                channel,
                controller,
                value,
            } => vec![status(0xB0, *channel)?, *controller, *value],
            Self::Program { channel, program } => vec![status(0xC0, *channel)?, *program],
            Self::Bytes(text) => hexadecimal(text)?,
        };
        is_one_message(&bytes).then_some(bytes)
    }
}

fn status(kind: u8, channel: u8) -> Option<u8> {
    (channel < 16).then_some(kind | channel)
}

fn hexadecimal(text: &str) -> Option<Vec<u8>> {
    let digits = text.chars().filter(|c| !c.is_whitespace());
    let digits: Option<Vec<u8>> = digits.map(|c| u8::try_from(c.to_digit(16)?).ok()).collect();
    let digits = digits?;
    let (pairs, rest) = digits.as_chunks::<2>();
    let bytes = pairs.iter().map(|[high, low]| high << 4 | low).collect();
    rest.is_empty().then_some(bytes)
}

fn is_one_message(bytes: &[u8]) -> bool {
    let Some((status, data)) = bytes.split_first() else {
        return false;
    };
    let long = match status {
        0x80..=0xBF | 0xE0..=0xEF | 0xF2 => 2,
        0xC0..=0xDF | 0xF1 | 0xF3 => 1,
        0xF6 | 0xF8 | 0xFA..=0xFC | 0xFE | 0xFF => 0,
        0xF0 => {
            return data
                .split_last()
                .is_some_and(|(end, data)| *end == 0xF7 && !data.is_empty() && are_data(data));
        }
        _ => return false,
    };
    data.len() == long && are_data(data)
}

fn are_data(bytes: &[u8]) -> bool {
    bytes.iter().all(|byte| *byte < 0x80)
}

/// The arguments in a text, parted by spaces: whole numbers, numbers with a
/// point, `true`, `false`, and texts, between quotes if they have spaces or
/// look like something else. `None`: the quotes are wrong.
pub fn osc_arguments(text: &str) -> Option<Vec<Argument>> {
    let mut arguments = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let after = if let Some(quoted) = rest.strip_prefix('"') {
            let (text, after) = until_quote(quoted)?;
            arguments.push(Argument::Text(text));
            after
        } else {
            let (word, after) = match rest.split_once(char::is_whitespace) {
                Some((word, _)) => rest.split_at(word.len()),
                None => (rest, ""),
            };
            if word.contains('"') {
                return None;
            }
            arguments.push(unquoted(word));
            after
        };
        rest = after.trim_start();
        // Something is stuck to the closing quote.
        if !after.is_empty() && rest.len() == after.len() {
            return None;
        }
    }
    Some(arguments)
}

/// The text before the quote that closes it, and what comes after.
fn until_quote(quoted: &str) -> Option<(String, &str)> {
    let mut text = String::new();
    let mut chars = quoted.chars();
    loop {
        match chars.next()? {
            '"' => return Some((text, chars.as_str())),
            '\\' => text.push(chars.next()?),
            other => text.push(other),
        }
    }
}

fn unquoted(word: &str) -> Argument {
    if let Ok(whole) = word.parse() {
        return Argument::Int(whole);
    }
    let has_point = word.contains('.') && word.contains(|c: char| c.is_ascii_digit());
    match word.parse::<f32>() {
        Ok(number) if has_point && number.is_finite() => return Argument::Float(number),
        _ => {}
    }
    match word {
        "true" => Argument::Bool(true),
        "false" => Argument::Bool(false),
        _ => Argument::Text(word.to_owned()),
    }
}

impl Address {
    /// Whether a message speaks its protocol.
    pub fn takes(&self, message: &Message) -> bool {
        matches!(
            (self, message),
            (Self::Midi { .. }, Message::Midi(_)) | (Self::Osc { .. }, Message::Osc { .. })
        )
    }

    /// Where a datagram goes, if it is a good address.
    pub fn socket(&self) -> Option<(IpAddr, u16)> {
        let Self::Osc { host, port } = self else {
            return None;
        };
        let port = u16::try_from(*port).ok().filter(|port| *port > 0)?;
        Some((host.trim().parse().ok()?, port))
    }
}

impl MessageCue {
    /// Where it goes in this computer, or why it would not arrive.
    /// `outputs`: the MIDI outputs that are connected.
    pub fn way<'a>(
        &self,
        control: &'a ControlConfig,
        outputs: &[String],
    ) -> Result<&'a Destination, Fault> {
        if !self.message.is_whole() {
            return Err(Fault::Malformed);
        }
        let mut destinations = control.destinations.iter();
        let found = destinations.find(|d| d.name == self.to && d.address.takes(&self.message));
        let found = found.ok_or(Fault::Unknown)?;
        match &found.address {
            Address::Midi { port } if !outputs.contains(port) => return Err(Fault::Unreachable),
            Address::Midi { .. } => {}
            Address::Osc { .. } => {
                let (host, port) = found.address.socket().ok_or(Fault::Unreachable)?;
                if control.osc && host.is_loopback() && u32::from(port) == control.osc_port {
                    return Err(Fault::Itself);
                }
            }
        }
        Ok(found)
    }
}
