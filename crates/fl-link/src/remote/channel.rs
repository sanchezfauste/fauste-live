//! Messages through a socket, encrypted with the Noise protocol. The code is
//! the key that both sides have (`psk0`), and each connection has keys of its
//! own, so that what was captured is of no use later.

use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use serde::de::DeserializeOwned;
use snow::{HandshakeState, TransportState};

use super::code::Code;

const PATTERN: &str = "Noise_NNpsk0_25519_ChaChaPoly_BLAKE2s";
/// Part of the keys: who speaks another protocol is not understood.
const NAME: &[u8] = b"fauste-live remote 1";
/// The longest record of the protocol, and what it adds to its content.
const RECORD: usize = 65_535;
const SEAL: usize = 16;
/// The longest greeting. Nobody has shown the code yet.
const GREETING: usize = 1024;

/// The other side does not have the code.
pub(super) const WRONG_CODE: ErrorKind = ErrorKind::PermissionDenied;

fn broken(error: impl ToString) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, error.to_string())
}

fn builder(key: &[u8; 32]) -> io::Result<snow::Builder<'_>> {
    let params = PATTERN.parse().map_err(broken)?;
    let builder = snow::Builder::new(params);
    let builder = builder.prologue(NAME).map_err(broken)?;
    builder.psk(0, key).map_err(broken)
}

fn write_record(mut to: &TcpStream, record: &[u8]) -> io::Result<()> {
    let length = u16::try_from(record.len()).map_err(broken)?;
    let mut all = length.to_be_bytes().to_vec();
    all.extend_from_slice(record);
    to.write_all(&all)
}

fn read_record(mut from: &TcpStream, longest: usize) -> io::Result<Vec<u8>> {
    let mut length = [0; 2];
    from.read_exact(&mut length)?;
    let length = usize::from(u16::from_be_bytes(length));
    if length > longest {
        return Err(broken("too long"));
    }
    let mut record = vec![0; length];
    from.read_exact(&mut record)?;
    Ok(record)
}

/// One side of a connection that is being made.
pub(super) struct Greeting<'a> {
    stream: &'a TcpStream,
    noise: HandshakeState,
}

impl<'a> Greeting<'a> {
    pub fn first(stream: &'a TcpStream, code: &Code) -> io::Result<Self> {
        let noise = builder(&code.key())?.build_initiator().map_err(broken)?;
        Ok(Self { stream, noise })
    }

    pub fn second(stream: &'a TcpStream, code: &Code) -> io::Result<Self> {
        let noise = builder(&code.key())?.build_responder().map_err(broken)?;
        Ok(Self { stream, noise })
    }

    pub fn say(&mut self, words: &impl Serialize) -> io::Result<()> {
        let mut record = vec![0; GREETING];
        let words = serde_json::to_vec(words)?;
        let length = self
            .noise
            .write_message(&words, &mut record)
            .map_err(broken)?;
        record.truncate(length);
        write_record(self.stream, &record)
    }

    pub fn hear<T: DeserializeOwned>(&mut self) -> io::Result<T> {
        let record = read_record(self.stream, GREETING)?;
        let mut words = vec![0; GREETING];
        // An empty record says that the code was not good.
        let read = self.noise.read_message(&record, &mut words);
        let Ok(length) = read else {
            let _ = write_record(self.stream, &[]);
            return Err(WRONG_CODE.into());
        };
        words.truncate(length);
        Ok(serde_json::from_slice(&words)?)
    }

    pub fn done(self) -> io::Result<Keys> {
        let state = self.noise.into_transport_mode().map_err(broken)?;
        Ok(Keys(Arc::new(Mutex::new(state))))
    }
}

/// Those of a connection. One thread reads and another one writes.
#[derive(Clone)]
pub(super) struct Keys(Arc<Mutex<TransportState>>);

impl Keys {
    pub fn write(&self, to: &TcpStream, message: &impl Serialize) -> io::Result<()> {
        let bytes = serde_json::to_vec(message)?;
        let mut parts = bytes.chunks(RECORD - SEAL - 1).peekable();
        while let Some(part) = parts.next() {
            // Whether there is more.
            let mut content = vec![u8::from(parts.peek().is_some())];
            content.extend_from_slice(part);
            let mut record = vec![0; content.len() + SEAL];
            let length = {
                let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                state.write_message(&content, &mut record).map_err(broken)?
            };
            record.truncate(length);
            write_record(to, &record)?;
        }
        Ok(())
    }

    /// Nothing longer than `longest` is taken.
    pub fn read<T: DeserializeOwned>(&self, from: &TcpStream, longest: usize) -> io::Result<T> {
        let mut message = Vec::new();
        loop {
            let record = read_record(from, RECORD)?;
            let mut content = vec![0; record.len()];
            let length = {
                let mut state = self.0.lock().unwrap_or_else(PoisonError::into_inner);
                state.read_message(&record, &mut content).map_err(broken)?
            };
            content.truncate(length);
            let (more, part) = content.split_first().ok_or_else(|| broken("empty"))?;
            if message.len() + part.len() > longest {
                return Err(broken("too long"));
            }
            message.extend_from_slice(part);
            if *more == 0 {
                return Ok(serde_json::from_slice(&message)?);
            }
        }
    }
}
