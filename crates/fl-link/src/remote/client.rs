//! The side of the device that controls another one.

use std::io;
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, TryRecvError, bounded, unbounded};
use fl_model::Command;

use super::channel::{Greeting, WRONG_CODE};
use super::code::Code;
use super::{Answer, BEAT, FromDevice, Hello, SILENCE, ToDevice};
use crate::frame::MAX_FRAME;
use crate::message::{ToInterface, VERSION};

/// Messages read ahead of the screen. When it does not take them, the engine
/// keeps only the last ones.
const AHEAD: usize = 16;

/// Why there is no connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteError {
    /// It is not an address.
    Address,
    /// Nobody answers there.
    NoAnswer,
    Code,
    /// The other side is of this version.
    Version(String),
    Full,
}

impl RemoteError {
    /// Whether it is of no use to try again without the operator.
    pub fn is_final(&self) -> bool {
        matches!(self, Self::Address | Self::Code | Self::Version(_))
    }
}

pub struct RemoteClient {
    /// The name of the other side.
    pub name: String,
    out: Option<Sender<FromDevice>>,
    inbox: Receiver<ToInterface>,
    connected: bool,
    stream: Arc<TcpStream>,
    /// The last beat, and when it arrived.
    beat: Arc<Mutex<(u64, Instant)>>,
    /// Closes when everything is written.
    written: Receiver<()>,
}

/// `address`: a name or a number, with its port or without it.
fn reach(address: &str, port: u16) -> Result<TcpStream, RemoteError> {
    let address = address.trim();
    if address.is_empty() {
        return Err(RemoteError::Address);
    }
    let with_port = address
        .rsplit_once(':')
        .is_some_and(|(_, port)| port.parse::<u16>().is_ok());
    let all: io::Result<Vec<_>> = match with_port {
        true => address.to_socket_addrs().map(Iterator::collect),
        false => (address, port).to_socket_addrs().map(Iterator::collect),
    };
    let all = all.map_err(|_| RemoteError::Address)?;
    let mut streams = all
        .iter()
        .map(|one| TcpStream::connect_timeout(one, SILENCE));
    let stream = streams.find_map(Result::ok);
    stream.ok_or(RemoteError::NoAnswer)
}

impl RemoteClient {
    /// It takes a while. `name`: of this device. `wake` is called from another
    /// thread when something arrives.
    pub fn connect(
        address: &str,
        port: u16,
        code: &Code,
        name: &str,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, RemoteError> {
        let stream = reach(address, port)?;
        let no_answer = |_: io::Error| RemoteError::NoAnswer;
        stream.set_nodelay(true).map_err(no_answer)?;
        stream.set_read_timeout(Some(SILENCE)).map_err(no_answer)?;
        stream.set_write_timeout(Some(SILENCE)).map_err(no_answer)?;
        let mut greeting = Greeting::first(&stream, code).map_err(no_answer)?;
        let hello = Hello {
            version: VERSION.to_owned(),
            name: name.to_owned(),
        };
        greeting.say(&hello).map_err(no_answer)?;
        let answer = greeting.hear().map_err(|error| match error.kind() {
            WRONG_CODE => RemoteError::Code,
            _ => RemoteError::NoAnswer,
        })?;
        let name = match answer {
            Answer::Welcome(name) => name,
            Answer::Version(version) => return Err(RemoteError::Version(version)),
            Answer::Full => return Err(RemoteError::Full),
        };
        let keys = greeting.done().map_err(no_answer)?;
        keys.write(&stream, &FromDevice::Here).map_err(no_answer)?;
        // The first beat: before it, no order would have an age.
        let first = keys.read(&stream, MAX_FRAME as usize);
        let Ok(ToDevice::Beat(first)) = first else {
            return Err(RemoteError::NoAnswer);
        };

        let beat = Arc::new(Mutex::new((first, Instant::now())));
        let stream = Arc::new(stream);
        let (inbox_in, inbox) = bounded(AHEAD);
        let (from, theirs, last) = (stream.clone(), keys.clone(), beat.clone());
        let reader = move || {
            loop {
                match theirs.read(&from, MAX_FRAME as usize) {
                    Ok(ToDevice::Beat(n)) => {
                        *last.lock().unwrap_or_else(PoisonError::into_inner) = (n, Instant::now());
                    }
                    Ok(ToDevice::Message(message)) => {
                        if inbox_in.send(*message).is_err() {
                            return;
                        }
                        wake();
                    }
                    Err(error) => {
                        tracing::info!(%error, "the other device is gone");
                        break;
                    }
                }
            }
            // What was not sent is not sent any more.
            let _ = from.shutdown(Shutdown::Both);
            drop(inbox_in);
            wake();
        };
        let (out, outbox) = unbounded::<FromDevice>();
        let (writing, written) = bounded::<()>(0);
        let to = stream.clone();
        let writer = move || {
            let _writing = writing;
            loop {
                let words = match outbox.recv_timeout(BEAT) {
                    Ok(order) => order,
                    Err(RecvTimeoutError::Timeout) => FromDevice::Here,
                    Err(RecvTimeoutError::Disconnected) => return,
                };
                if keys.write(&to, &words).is_err() {
                    let _ = to.shutdown(Shutdown::Both);
                    return;
                }
            }
        };
        let thread = |name: &str| std::thread::Builder::new().name(name.to_owned());
        thread("fl-remote-in").spawn(reader).map_err(no_answer)?;
        thread("fl-remote-out").spawn(writer).map_err(no_answer)?;
        Ok(Self {
            name,
            out: Some(out),
            inbox,
            connected: true,
            stream,
            beat,
            written,
        })
    }

    /// The operator did it at `asked`. It never waits, and it is not kept for
    /// another connection (R68).
    pub fn order(&self, command: Command, asked: Instant) {
        let (beat, at) = *self.beat.lock().unwrap_or_else(PoisonError::into_inner);
        let micros =
            |time: std::time::Duration| i64::try_from(time.as_micros()).unwrap_or(i64::MAX);
        let after_us = match asked.checked_duration_since(at) {
            Some(after) => micros(after),
            None => -micros(at.duration_since(asked)),
        };
        if let Some(out) = &self.out {
            let _ = out.send(FromDevice::Order {
                command: Box::new(command),
                beat,
                after_us,
            });
        }
    }

    /// What has arrived.
    pub fn poll(&mut self) -> Vec<ToInterface> {
        let mut messages = Vec::new();
        loop {
            match self.inbox.try_recv() {
                Ok(message) => messages.push(message),
                Err(TryRecvError::Empty) => return messages,
                Err(TryRecvError::Disconnected) => {
                    self.connected = false;
                    return messages;
                }
            }
        }
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

/// A stop that was just pressed still arrives.
impl Drop for RemoteClient {
    fn drop(&mut self) {
        self.out = None;
        let _ = self.written.recv_timeout(BEAT * 2);
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}
