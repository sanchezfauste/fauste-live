//! The side of the engine: any number of devices, each with its threads.

use std::collections::VecDeque;
use std::io;
use std::net::{Ipv4Addr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, bounded};
use fl_model::Command;

use super::channel::{Greeting, Keys, WRONG_CODE};
use super::code::Code;
use super::{Answer, BEAT, FromDevice, Hello, SILENCE, ToDevice, is_allowed};
use crate::message::{ToInterface, VERSION};
use crate::outbox::Outbox;

/// Connections that have not shown the code yet. More are a flood.
const STRANGERS: usize = 16;
/// Orders that wait for the host.
const QUEUE: usize = 256;
/// The longest order.
const LONGEST: usize = 16 * 1024;
/// Beats that are remembered. An order of an older one is not done.
const REMEMBERED: usize = 64;
/// How often somebody new is looked for.
const LOOK: Duration = Duration::from_millis(50);
/// The longest name of a device that is shown.
const NAME: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub enum RemoteEvent {
    /// It knows nothing yet.
    Connected {
        id: u64,
        name: String,
    },
    Order {
        id: u64,
        command: Box<Command>,
        /// When it was pressed, or before (R68).
        asked: Instant,
    },
    Gone {
        id: u64,
        name: String,
    },
}

/// It listens until it is dropped.
pub struct RemoteServer {
    shared: Arc<Shared>,
    events: Receiver<RemoteEvent>,
    thread: Option<JoinHandle<()>>,
}

struct Shared {
    code: Code,
    /// Of this computer.
    name: String,
    most: usize,
    devices: Mutex<Vec<Arc<Device>>>,
    strangers: AtomicU64,
    next: AtomicU64,
    events: Sender<RemoteEvent>,
    ends: AtomicBool,
}

struct Device {
    id: u64,
    name: String,
    stream: TcpStream,
    keys: Keys,
    outbox: Mutex<Outbox>,
    changed: Condvar,
    /// When each beat was sent.
    beats: Mutex<VecDeque<(u64, Instant)>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl RemoteServer {
    /// Port 0 takes a free one. `most`: devices at once.
    pub fn start(port: u16, code: Code, name: &str, most: usize) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let (send, events) = bounded(QUEUE);
        let shared = Arc::new(Shared {
            code,
            name: name.to_owned(),
            most,
            devices: Mutex::default(),
            strangers: AtomicU64::new(0),
            next: AtomicU64::new(1),
            events: send,
            ends: AtomicBool::new(false),
        });
        let door = shared.clone();
        let thread = std::thread::Builder::new()
            .name("fl-remote".to_owned())
            .spawn(move || accept(&listener, &door))?;
        tracing::info!(port, "other devices may enter");
        Ok(Self {
            shared,
            events,
            thread: Some(thread),
        })
    }

    pub fn events(&self) -> &Receiver<RemoteEvent> {
        &self.events
    }

    /// To every device. It never waits.
    pub fn send(&self, message: &ToInterface) {
        for device in &*lock(&self.shared.devices) {
            device.put(message.clone());
        }
    }

    pub fn send_to(&self, id: u64, message: ToInterface) {
        let devices = lock(&self.shared.devices);
        if let Some(device) = devices.iter().find(|device| device.id == id) {
            device.put(message);
        }
    }

    pub fn names(&self) -> Vec<String> {
        let devices = lock(&self.shared.devices);
        devices.iter().map(|device| device.name.clone()).collect()
    }
}

impl Drop for RemoteServer {
    /// The port is free after it.
    fn drop(&mut self) {
        self.shared.ends.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        for device in lock(&self.shared.devices).drain(..) {
            device.end();
        }
    }
}

impl Device {
    fn put(&self, message: ToInterface) {
        lock(&self.outbox).put(message);
        self.changed.notify_all();
    }

    fn end(&self) {
        lock(&self.outbox).ended = true;
        self.changed.notify_all();
        let _ = self.stream.shutdown(Shutdown::Both);
    }

    /// Writes what waits, and a beat from time to time. Nobody waits for it.
    fn write_all(&self) {
        let mut next = Instant::now();
        let mut beat = 0;
        loop {
            let left = next.saturating_duration_since(Instant::now());
            let words = if left.is_zero() {
                beat += 1;
                next = Instant::now() + BEAT;
                let mut beats = lock(&self.beats);
                if beats.len() == REMEMBERED {
                    beats.pop_front();
                }
                // Before it is written: it can only look older.
                beats.push_back((beat, Instant::now()));
                ToDevice::Beat(beat)
            } else {
                let mut outbox = lock(&self.outbox);
                if outbox.ended {
                    return;
                }
                let Some(message) = outbox.next() else {
                    drop(self.changed.wait_timeout(outbox, left));
                    continue;
                };
                ToDevice::Message(Box::new(message))
            };
            if let Err(error) = self.keys.write(&self.stream, &words) {
                tracing::debug!(%error, "a device does not listen");
                self.end();
                return;
            }
        }
    }

    /// When an order was pressed, on the clock of this computer, or before.
    fn asked(&self, beat: u64, after_us: i64) -> Option<Instant> {
        let beats = lock(&self.beats);
        let (_, sent) = beats.iter().find(|(n, _)| *n == beat)?;
        let after = Duration::from_micros(after_us.unsigned_abs());
        let asked = match after_us < 0 {
            true => sent.checked_sub(after)?,
            false => sent.checked_add(after)?,
        };
        Some(asked.min(Instant::now()))
    }
}

fn accept(listener: &TcpListener, shared: &Arc<Shared>) {
    while !shared.ends.load(Ordering::Acquire) {
        let Ok((stream, _)) = listener.accept() else {
            // Nobody, or one that left already.
            std::thread::sleep(LOOK);
            continue;
        };
        if shared.strangers.load(Ordering::Acquire) >= STRANGERS as u64 {
            tracing::warn!("too many connections at once");
            continue;
        }
        shared.strangers.fetch_add(1, Ordering::AcqRel);
        let theirs = shared.clone();
        let attend = move || {
            let device = enter(stream, &theirs);
            theirs.strangers.fetch_sub(1, Ordering::AcqRel);
            match device {
                Ok(device) => attend(&device, &theirs),
                Err(error) if error.kind() == WRONG_CODE => {
                    tracing::warn!("a device does not have the code");
                }
                Err(error) => tracing::debug!(%error, "a device does not enter"),
            }
        };
        let thread = std::thread::Builder::new().name("fl-remote-in".to_owned());
        if let Err(error) = thread.spawn(attend) {
            shared.strangers.fetch_sub(1, Ordering::AcqRel);
            tracing::error!(%error, "no thread for a device");
        }
    }
}

/// Only who has the code gets out of here.
fn enter(stream: TcpStream, shared: &Arc<Shared>) -> io::Result<Arc<Device>> {
    stream.set_nonblocking(false)?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(SILENCE))?;
    stream.set_write_timeout(Some(SILENCE))?;
    let mut greeting = Greeting::second(&stream, &shared.code)?;
    let hello: Hello = greeting.hear()?;
    let refusal = if hello.version != VERSION {
        Some(Answer::Version(VERSION.to_owned()))
    } else if lock(&shared.devices).len() >= shared.most {
        Some(Answer::Full)
    } else {
        None
    };
    if let Some(refusal) = refusal {
        greeting.say(&refusal)?;
        return Err(io::Error::other(format!("refused: {refusal:?}")));
    }
    greeting.say(&Answer::Welcome(shared.name.clone()))?;
    let keys = greeting.done()?;
    // A greeting that was captured can be sent again, but who does it cannot
    // say anything more: until here nobody has entered.
    let _: FromDevice = keys.read(&stream, LONGEST)?;
    let name: String = hello.name.chars().filter(|c| !c.is_control()).collect();
    let device = Arc::new(Device {
        id: shared.next.fetch_add(1, Ordering::Relaxed),
        name: name.chars().take(NAME).collect(),
        stream,
        keys,
        outbox: Mutex::default(),
        changed: Condvar::new(),
        beats: Mutex::default(),
    });
    let writer = device.clone();
    std::thread::Builder::new()
        .name("fl-remote-out".to_owned())
        .spawn(move || writer.write_all())?;
    let mut devices = lock(&shared.devices);
    if devices.len() >= shared.most || shared.ends.load(Ordering::Acquire) {
        drop(devices);
        device.end();
        return Err(io::Error::other("there is no room"));
    }
    devices.push(device.clone());
    drop(devices);
    Ok(device)
}

/// Passes on what a device asks for until it ends.
fn attend(device: &Arc<Device>, shared: &Shared) {
    let (id, name) = (device.id, device.name.clone());
    let _ = shared.events.send(RemoteEvent::Connected { id, name });
    loop {
        match device.keys.read(&device.stream, LONGEST) {
            Ok(FromDevice::Here) => {}
            Ok(FromDevice::Order { command, .. }) if !is_allowed(&command) => {
                tracing::warn!(id, "a device asked for what it may not do");
            }
            Ok(FromDevice::Order {
                command,
                beat,
                after_us,
            }) => {
                let Some(asked) = device.asked(beat, after_us) else {
                    tracing::warn!(id, "an order of nobody knows when");
                    continue;
                };
                let order = RemoteEvent::Order { id, command, asked };
                if shared.events.try_send(order).is_err() {
                    tracing::warn!("orders arrive faster than they are attended to");
                }
            }
            Err(error) => {
                tracing::debug!(id, %error, "a device is gone");
                break;
            }
        }
    }
    device.end();
    lock(&shared.devices).retain(|other| other.id != id);
    let name = device.name.clone();
    let _ = shared.events.send(RemoteEvent::Gone { id, name });
}
