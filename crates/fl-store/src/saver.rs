//! The thread that saves. Nobody waits for the disk but it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, bounded, unbounded};
use fl_model::{Config, Patch};
use serde::{Deserialize, Serialize};

use crate::{Paths, Session, ShowDoc, save_patch, save_session, save_show};

/// How long after a failure a file is tried again.
const RETRY: Duration = Duration::from_secs(5);
/// Later than anything pending.
const ALL: Duration = Duration::from_secs(3600 * 24);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaveEvent {
    Saved(#[serde(with = "fl_model::file_name")] PathBuf),
    /// The show goes on, and `copy` has it (S4). It is tried again.
    Failed {
        #[serde(with = "fl_model::file_name")]
        path: PathBuf,
        error: String,
        #[serde(with = "fl_model::file_name::option")]
        copy: Option<PathBuf>,
    },
}

enum Work {
    Show(PathBuf, Box<ShowDoc>),
    Patch(String, Patch),
    Session(Session),
    Flush(Sender<()>),
}

/// Asks a saver to write now what is pending, from any thread.
#[derive(Clone)]
pub struct Flusher(Sender<Work>);

impl Flusher {
    /// Waits for the disk.
    pub fn flush(&self) {
        let (done, written) = bounded(1);
        if self.0.send(Work::Flush(done)).is_ok() {
            let _ = written.recv();
        }
    }
}

pub struct Saver {
    work: Option<Sender<Work>>,
    events: Receiver<SaveEvent>,
    thread: Option<JoinHandle<()>>,
}

impl Saver {
    pub fn spawn(paths: Paths, config: &Config) -> std::io::Result<Self> {
        let (work, inbox) = unbounded();
        let (events_out, events) = unbounded();
        let desk = Desk {
            paths,
            backups: config.store.backups,
            debounce: Duration::from_millis(config.store.save_debounce_ms.into()),
            events: events_out,
            shows: HashMap::new(),
            patches: HashMap::new(),
            session: None,
        };
        let thread = std::thread::Builder::new()
            .name("fl-saver".to_owned())
            .spawn(move || desk.run(&inbox))?;
        Ok(Self {
            work: Some(work),
            events,
            thread: Some(thread),
        })
    }

    pub fn show(&self, path: PathBuf, doc: ShowDoc) {
        self.send(Work::Show(path, Box::new(doc)));
    }

    pub fn patch(&self, show: String, patch: Patch) {
        self.send(Work::Patch(show, patch));
    }

    pub fn session(&self, session: Session) {
        self.send(Work::Session(session));
    }

    fn send(&self, work: Work) {
        if self.work.as_ref().is_none_or(|w| w.send(work).is_err()) {
            tracing::error!("the saver does not run");
        }
    }

    /// It must be dropped before the saver ends.
    pub fn flusher(&self) -> Option<Flusher> {
        self.work.clone().map(Flusher)
    }

    pub fn events(&self) -> &Receiver<SaveEvent> {
        &self.events
    }

    /// Writes what is pending and ends.
    pub fn finish(mut self) -> Vec<SaveEvent> {
        self.end();
        self.events.try_iter().collect()
    }

    fn end(&mut self) {
        self.work = None;
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the saver panicked");
        }
    }
}

impl Drop for Saver {
    fn drop(&mut self) {
        self.end();
    }
}

/// Something to write, and when.
struct Due<T> {
    value: T,
    at: Instant,
}

struct Desk {
    paths: Paths,
    backups: u32,
    debounce: Duration,
    events: Sender<SaveEvent>,
    shows: HashMap<PathBuf, Due<Box<ShowDoc>>>,
    patches: HashMap<String, Due<Patch>>,
    session: Option<Due<Session>>,
}

impl Desk {
    fn run(mut self, inbox: &Receiver<Work>) {
        loop {
            let next = match self.next_due() {
                Some(at) => inbox.recv_deadline(at),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match next {
                Ok(work) => self.note(work),
                Err(RecvTimeoutError::Timeout) => self.write(Instant::now()),
                Err(RecvTimeoutError::Disconnected) => {
                    self.write(Instant::now() + ALL);
                    return;
                }
            }
        }
    }

    fn next_due(&self) -> Option<Instant> {
        let shows = self.shows.values().map(|due| due.at);
        let patches = self.patches.values().map(|due| due.at);
        let session = self.session.iter().map(|due| due.at);
        shows.chain(patches).chain(session).min()
    }

    /// The time counts from the first change, so that edits that never stop
    /// are saved too.
    fn note(&mut self, work: Work) {
        let at = Instant::now() + self.debounce;
        match work {
            Work::Show(path, value) => {
                let at = self.shows.get(&path).map_or(at, |due| due.at.min(at));
                self.shows.insert(path, Due { value, at });
            }
            Work::Patch(show, value) => {
                let at = self.patches.get(&show).map_or(at, |due| due.at.min(at));
                self.patches.insert(show, Due { value, at });
            }
            Work::Flush(done) => {
                self.write(Instant::now() + ALL);
                let _ = done.send(());
            }
            Work::Session(value) => {
                let at = self.session.as_ref().map_or(at, |due| due.at.min(at));
                self.session = Some(Due { value, at });
            }
        }
    }

    fn write(&mut self, now: Instant) {
        let shows: Vec<_> = self.shows.extract_if(|_, due| due.at <= now).collect();
        for (path, due) in shows {
            match save_show(&path, &due.value, self.backups) {
                Ok(()) => {
                    let _ = self.events.send(SaveEvent::Saved(path));
                }
                Err(error) => {
                    tracing::error!(path = %path.display(), %error, "the show was not saved");
                    let rescue = self.paths.rescue_file(&due.value.id);
                    let copied = |copy: &PathBuf| save_show(copy, &due.value, 0).is_ok();
                    let _ = self.events.send(SaveEvent::Failed {
                        path: path.clone(),
                        error: error.to_string(),
                        copy: rescue.filter(copied),
                    });
                    let at = Instant::now() + RETRY;
                    let value = due.value;
                    self.shows.insert(path, Due { value, at });
                }
            }
        }
        let patches: Vec<_> = self.patches.extract_if(|_, due| due.at <= now).collect();
        for (show, due) in patches {
            if let Err(error) = save_patch(&self.paths, &show, &due.value) {
                tracing::error!(%error, "the patch was not saved");
                let at = Instant::now() + RETRY;
                let value = due.value;
                self.patches.insert(show, Due { value, at });
            }
        }
        if let Some(due) = self.session.take_if(|due| due.at <= now)
            && let Err(error) = save_session(&self.paths, &due.value)
        {
            tracing::error!(%error, "the session was not saved");
        }
    }
}
