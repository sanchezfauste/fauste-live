//! The side of the engine. One interface at a time.

use std::collections::VecDeque;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, Sender, unbounded};
use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{Listener, ListenerOptions, Stream};

use crate::endpoint::Endpoint;
use crate::frame;
use crate::message::{Bye, Kind, Refusal, ToEngine, ToInterface, VERSION};

/// Messages of each kind that wait for a slow interface. The oldest are lost.
const WAITING: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub enum ServerEvent {
    /// A new interface: it knows nothing yet.
    Connected(Kind),
    Message(Box<ToEngine>),
    /// `goodbye`: it left on purpose.
    Gone {
        goodbye: bool,
    },
}

pub struct Server {
    shared: Arc<Shared>,
    events: Receiver<ServerEvent>,
}

struct Shared {
    token: String,
    unresponsive: Duration,
    current: Mutex<Option<Arc<Connection>>>,
    /// Interfaces that arrive are attended to one by one.
    door: Mutex<()>,
    events: Sender<ServerEvent>,
    next_ping: AtomicU64,
}

struct Connection {
    outbox: Mutex<Outbox>,
    changed: Condvar,
    answered: Mutex<u64>,
    answer: Condvar,
}

/// What waits for the interface. Of the show and the state, only the last
/// ones matter (P7).
#[derive(Default)]
struct Outbox {
    first: VecDeque<ToInterface>,
    show: Option<ToInterface>,
    notices: VecDeque<ToInterface>,
    state: Option<ToInterface>,
    /// The state names cues of the show, so it waits for the first one.
    knows_show: bool,
    /// Nothing else is written after this.
    bye: Option<Bye>,
    ended: bool,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Outbox {
    fn put(&mut self, message: ToInterface) {
        let queue = match message {
            ToInterface::Show(_) => {
                self.show = Some(message);
                self.knows_show = true;
                return;
            }
            ToInterface::State(_) => {
                self.state = Some(message);
                return;
            }
            ToInterface::Bye(bye) => {
                self.bye = Some(bye);
                return;
            }
            ToInterface::Notice(_) => &mut self.notices,
            _ => &mut self.first,
        };
        if queue.len() == WAITING {
            queue.pop_front();
        }
        queue.push_back(message);
    }

    fn next(&mut self) -> Option<ToInterface> {
        let first = self.first.pop_front().or_else(|| self.show.take());
        first
            .or_else(|| self.notices.pop_front())
            .or_else(|| self.state.take_if(|_| self.knows_show))
            .or_else(|| self.bye.map(ToInterface::Bye))
    }
}

impl Connection {
    fn put(&self, message: ToInterface) {
        lock(&self.outbox).put(message);
        self.changed.notify_all();
    }

    /// Writes until the connection ends. This thread may wait for ever for a
    /// frozen interface, and nobody waits for it.
    fn write_all(&self, stream: &Stream) {
        let mut outbox = lock(&self.outbox);
        while !outbox.ended {
            let Some(message) = outbox.next() else {
                let wait = self.changed.wait(outbox);
                outbox = wait.unwrap_or_else(PoisonError::into_inner);
                continue;
            };
            drop(outbox);
            let last = matches!(message, ToInterface::Bye(_));
            let written = frame::write(stream, &message);
            outbox = lock(&self.outbox);
            if last || written.is_err() {
                outbox.ended = true;
            }
        }
        drop(outbox);
        self.changed.notify_all();
    }

    /// A goodbye that waits is still written: its thread ends after it.
    fn end(&self) {
        let mut outbox = lock(&self.outbox);
        if outbox.bye.is_none() {
            outbox.ended = true;
        }
        drop(outbox);
        self.changed.notify_all();
        self.answer.notify_all();
    }

    /// Waits until everything is written, or for `limit`.
    fn wait_end(&self, limit: Duration) {
        let outbox = lock(&self.outbox);
        let _ = self.changed.wait_timeout_while(outbox, limit, |o| !o.ended);
    }

    /// Whether the interface answers a ping in time.
    fn answers(&self, ping: u64, limit: Duration) -> bool {
        self.put(ToInterface::Ping(ping));
        let until = Instant::now() + limit;
        let mut answered = lock(&self.answered);
        while *answered < ping {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() || lock(&self.outbox).ended {
                return false;
            }
            let wait = self.answer.wait_timeout(answered, left);
            answered = wait.unwrap_or_else(PoisonError::into_inner).0;
        }
        true
    }
}

impl Server {
    /// Listens for the interface. The caller makes sure that no other engine
    /// uses `folder`.
    pub fn start(folder: &Path, unresponsive: Duration) -> io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let endpoint = Endpoint::new(folder)?;
        // An engine that fell leaves its socket behind.
        let options = ListenerOptions::new().name(endpoint.name()?);
        let listener = options.try_overwrite(true).create_sync()?;
        endpoint.save(folder)?;
        let (events_out, events) = unbounded();
        let shared = Arc::new(Shared {
            token: endpoint.token,
            unresponsive,
            current: Mutex::new(None),
            door: Mutex::new(()),
            events: events_out,
            next_ping: AtomicU64::new(1),
        });
        let door = shared.clone();
        std::thread::Builder::new()
            .name("fl-link".to_owned())
            .spawn(move || accept(&listener, &door))?;
        Ok(Self { shared, events })
    }

    pub fn events(&self) -> &Receiver<ServerEvent> {
        &self.events
    }

    /// Never waits. Without an interface the message is lost: a new one gets
    /// everything when it connects.
    pub fn send(&self, message: ToInterface) {
        if let Some(connection) = &*lock(&self.shared.current) {
            connection.put(message);
        }
    }

    pub fn is_connected(&self) -> bool {
        lock(&self.shared.current).is_some()
    }

    /// Says goodbye, and waits a moment for it to arrive.
    pub fn close(self, limit: Duration) {
        let current = lock(&self.shared.current).take();
        if let Some(connection) = current {
            connection.put(ToInterface::Bye(Bye::Closed));
            connection.wait_end(limit);
        }
    }
}

fn accept(listener: &Listener, shared: &Arc<Shared>) {
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(error) => {
                tracing::warn!(%error, "a connection failed");
                std::thread::sleep(Duration::from_millis(100));
                continue;
            }
        };
        let shared = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("fl-link-reader".to_owned())
            .spawn(move || attend(stream, &shared));
        if let Err(error) = spawned {
            tracing::error!(%error, "no thread for a connection");
        }
    }
}

fn attend(stream: Stream, shared: &Arc<Shared>) {
    let kind = match frame::read(&stream) {
        Ok(ToEngine::Hello {
            version,
            token,
            kind,
        }) => {
            let refusal = if token != shared.token {
                Some(Refusal::Token)
            } else if version != VERSION {
                Some(Refusal::Version(VERSION.to_owned()))
            } else {
                None
            };
            if let Some(refusal) = refusal {
                tracing::warn!(?refusal, "an interface was refused");
                let _ = frame::write(&stream, &ToInterface::Refused(refusal));
                return;
            }
            kind
        }
        Ok(_) | Err(_) => return,
    };

    let connection = Arc::new(Connection {
        outbox: Mutex::default(),
        changed: Condvar::new(),
        answered: Mutex::new(0),
        answer: Condvar::new(),
    });
    let stream = Arc::new(stream);
    {
        let _door = lock(&shared.door);
        if !make_room(shared) {
            let refused = ToInterface::Refused(Refusal::AlreadyOpen);
            let _ = frame::write(&*stream, &refused);
            return;
        }
        connection.put(ToInterface::Welcome);
        let (writer, to) = (connection.clone(), stream.clone());
        let spawned = std::thread::Builder::new()
            .name("fl-link-writer".to_owned())
            .spawn(move || writer.write_all(&to));
        if let Err(error) = spawned {
            tracing::error!(%error, "no thread for a connection");
            return;
        }
        // The event goes first: what the engine sends in answer finds the
        // connection in its place.
        *lock(&shared.current) = Some(connection.clone());
        let _ = shared.events.send(ServerEvent::Connected(kind));
    }

    let goodbye = listen(&stream, &connection, shared);
    connection.end();
    let mut current = lock(&shared.current);
    if current
        .as_ref()
        .is_some_and(|c| Arc::ptr_eq(c, &connection))
    {
        *current = None;
        let _ = shared.events.send(ServerEvent::Gone { goodbye });
    }
}

/// Passes on what the interface says until it ends. Returns whether it said
/// goodbye. An interface whose place was taken is not listened to: a GO that
/// it kept while it was frozen must not sound now.
fn listen(stream: &Stream, connection: &Arc<Connection>, shared: &Shared) -> bool {
    loop {
        let message = match frame::read(stream) {
            Ok(ToEngine::Leave) => return true,
            Ok(message) => message,
            Err(error) => {
                if error.kind() != io::ErrorKind::UnexpectedEof {
                    tracing::warn!(%error, "the interface is not understood");
                }
                return false;
            }
        };
        if let ToEngine::Pong(ping) = message {
            let mut answered = lock(&connection.answered);
            *answered = (*answered).max(ping);
            connection.answer.notify_all();
            continue;
        }
        let current = lock(&shared.current);
        if !current.as_ref().is_some_and(|c| Arc::ptr_eq(c, connection)) {
            return false;
        }
        let _ = shared.events.send(ServerEvent::Message(Box::new(message)));
    }
}

/// Whether a new interface may enter. One that is open and answers stays and
/// comes to the front; one that does not is dropped (P4).
fn make_room(shared: &Shared) -> bool {
    let Some(open) = lock(&shared.current).clone() else {
        return true;
    };
    let ping = shared.next_ping.fetch_add(1, Ordering::Relaxed);
    if open.answers(ping, shared.unresponsive) {
        open.put(ToInterface::Raise);
        return false;
    }
    let mut current = lock(&shared.current);
    if current.as_ref().is_some_and(|c| Arc::ptr_eq(c, &open)) {
        tracing::warn!("the interface does not answer: another takes its place");
        *current = None;
        open.put(ToInterface::Bye(Bye::Replaced));
    }
    true
}
