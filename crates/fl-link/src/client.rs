//! The side of the interface.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, TryRecvError, bounded, unbounded};
use interprocess::local_socket::Stream;
use interprocess::local_socket::prelude::*;

use crate::endpoint::Endpoint;
use crate::frame;
use crate::message::{Kind, Refusal, ShowFile, ToEngine, ToInterface, VERSION};

/// Messages read ahead of the interface. When it does not take them, the
/// engine notices and keeps only the last ones.
const AHEAD: usize = 16;

#[derive(Debug)]
pub enum ConnectError {
    /// No engine listens, or the one that did is ending.
    NotRunning,
    Refused(Refusal),
    Io(io::Error),
}

impl fmt::Display for ConnectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotRunning => f.write_str("the engine does not run"),
            Self::Refused(why) => write!(f, "the engine refused: {why:?}"),
            Self::Io(error) => write!(f, "the engine does not answer: {error}"),
        }
    }
}

impl std::error::Error for ConnectError {}

pub struct Client {
    out: Option<Sender<ToEngine>>,
    inbox: Receiver<ToInterface>,
    connected: bool,
    /// Closes when everything is written.
    written: Receiver<()>,
    /// It ends because of a panic, so the engine must start another one (P3).
    fell: Arc<AtomicBool>,
}

/// How long a goodbye may take.
const GOODBYE: Duration = Duration::from_secs(1);

impl Client {
    /// Waits for the answer of the engine up to `limit`, which must be longer
    /// than the time that it gives to a frozen interface. `wake` is called
    /// from another thread when something arrives.
    pub fn connect(
        folder: &Path,
        limit: Duration,
        kind: Kind,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, ConnectError> {
        Self::connect_with(folder, limit, kind, None, wake)
    }

    /// The same, with a show that is to be opened. If another interface is
    /// already there, this one is refused and that one sees the show.
    pub fn connect_with(
        folder: &Path,
        limit: Duration,
        kind: Kind,
        opens: Option<PathBuf>,
        wake: impl Fn() + Send + 'static,
    ) -> Result<Self, ConnectError> {
        let endpoint = Endpoint::load(folder).map_err(|_| ConnectError::NotRunning)?;
        let name = endpoint.name().map_err(ConnectError::Io)?;
        let stream = Stream::connect(name).map_err(|_| ConnectError::NotRunning)?;
        let stream = Arc::new(stream);
        let hello = ToEngine::Hello {
            version: VERSION.to_owned(),
            token: endpoint.token,
            kind,
            opens: opens.map(ShowFile),
        };
        frame::write(&*stream, &hello).map_err(|_| ConnectError::NotRunning)?;

        let (inbox_in, inbox) = bounded(AHEAD);
        let from = stream.clone();
        let reader = move || {
            while let Ok(message) = frame::read(&*from) {
                if inbox_in.send(message).is_err() {
                    return;
                }
                wake();
            }
            drop(inbox_in);
            wake();
        };
        let (out, outbox) = unbounded::<ToEngine>();
        let (writing, written) = bounded::<()>(0);
        let fell = Arc::new(AtomicBool::new(false));
        let falls = fell.clone();
        let writer = move || {
            let _writing = writing;
            for message in outbox {
                if frame::write(&*stream, &message).is_err() {
                    return;
                }
            }
            // The interface leaves in order. One that falls says nothing.
            if !falls.load(Ordering::Acquire) {
                let _ = frame::write(&*stream, &ToEngine::Leave);
            }
        };
        let thread = |name: &str| std::thread::Builder::new().name(name.to_owned());
        thread("fl-link-reader")
            .spawn(reader)
            .map_err(ConnectError::Io)?;
        thread("fl-link-writer")
            .spawn(writer)
            .map_err(ConnectError::Io)?;

        match inbox.recv_timeout(limit) {
            Ok(ToInterface::Welcome) => Ok(Self {
                out: Some(out),
                inbox,
                connected: true,
                written,
                fell,
            }),
            Ok(ToInterface::Refused(why)) => Err(ConnectError::Refused(why)),
            Ok(_) => Err(ConnectError::Io(io::ErrorKind::InvalidData.into())),
            Err(RecvTimeoutError::Disconnected) => Err(ConnectError::NotRunning),
            Err(RecvTimeoutError::Timeout) => Err(ConnectError::Io(io::ErrorKind::TimedOut.into())),
        }
    }

    /// Never waits.
    pub fn send(&self, message: ToEngine) {
        if let Some(out) = &self.out {
            let _ = out.send(message);
        }
    }

    /// What has arrived. It must be called from the thread that draws, and
    /// often: it also answers the engine that the interface is alive.
    pub fn poll(&mut self) -> Vec<ToInterface> {
        let mut messages = Vec::new();
        loop {
            match self.inbox.try_recv() {
                Ok(ToInterface::Ping(ping)) => self.send(ToEngine::Pong(ping)),
                Ok(message) => messages.push(message),
                Err(TryRecvError::Empty) => return messages,
                Err(TryRecvError::Disconnected) => {
                    self.connected = false;
                    return messages;
                }
            }
        }
    }

    /// `false` once the engine is gone and [`Self::poll`] has given all.
    pub fn is_connected(&self) -> bool {
        self.connected
    }
}

/// Waits for the goodbye to be written. The process may end right after, and
/// without it the engine would start the interface again.
impl Drop for Client {
    fn drop(&mut self) {
        self.fell.store(std::thread::panicking(), Ordering::Release);
        self.out = None;
        let _ = self.written.recv_timeout(GOODBYE);
    }
}
