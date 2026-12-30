//! The thread of the director. Whoever talks to it never waits.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, unbounded};
use fc_decode::priority::{Priority, set_current};
use fl_model::{Command, Config, CueId, DeviceRef, KeptTimes, OutputId, Patch, Show, Strip};

use crate::director::{Director, EngineNotice, Record, State};

/// How often the thread looks at what moves by itself. A GO does not wait
/// for it: a message wakes the thread at once.
const BUSY: Duration = Duration::from_millis(10);
const IDLE: Duration = Duration::from_millis(250);

#[derive(Debug, Clone)]
pub enum Message {
    /// `asked`: when the operator did it.
    Command {
        command: Box<Command>,
        asked: Instant,
    },
    Select(Option<CueId>),
    /// Tries an output, or ends the tone that is heard (R77).
    Tone(Option<OutputId>),
    SetPatch(Patch),
    /// The fader or the mute of an output, over what the others do.
    Strip(OutputId, Strip),
    /// In the headphones (R58). `None`: nothing more.
    Listen {
        cue: Option<CueId>,
        from_secs: Option<f64>,
    },
    SetConfig(Box<Config>),
    /// It could not be read, and now it can.
    FileChanged(PathBuf),
    SendElsewhere {
        lost: DeviceRef,
        to: DeviceRef,
        /// The channels of `to`.
        channels: u16,
    },
}

/// What the interface needs to draw.
#[derive(Debug, Clone)]
pub struct View {
    pub show: Arc<Show>,
    pub patch: Arc<Patch>,
    pub state: Arc<State>,
    /// To go on with the times of the day after a failure.
    pub times: KeptTimes,
    /// The picture that returns after a failure (R121).
    pub still: Option<CueId>,
}

/// The last view, and whether somebody has seen it.
struct Shown {
    view: View,
    seen: bool,
}

/// A show that runs on its own thread until it is dropped.
pub struct Engine {
    messages: Option<Sender<Message>>,
    notices: Receiver<EngineNotice>,
    records: Receiver<Record>,
    view: Arc<Mutex<Shown>>,
    thread: Option<JoinHandle<()>>,
}

impl Engine {
    pub fn spawn(director: Director) -> std::io::Result<Self> {
        let (messages, inbox) = unbounded();
        let (notices_out, notices) = unbounded();
        let (records_out, records) = unbounded();
        let first = View {
            show: Arc::new(director.live().show().clone()),
            patch: Arc::new(director.patch().clone()),
            state: Arc::new(director.state(Instant::now())),
            times: director.live().kept_times(),
            still: director.live().still(),
        };
        let view = Arc::new(Mutex::new(Shown {
            view: first,
            seen: false,
        }));
        let shared = view.clone();
        let thread = std::thread::Builder::new()
            .name("fl-director".to_owned())
            .spawn(move || {
                set_current(Priority::AboveNormal, "director");
                run(director, &inbox, &notices_out, &records_out, &shared);
            })?;
        Ok(Self {
            messages: Some(messages),
            notices,
            records,
            view,
            thread: Some(thread),
        })
    }

    pub fn send(&self, message: Message) {
        let messages = self.messages.as_ref();
        if messages.is_none_or(|messages| messages.send(message).is_err()) {
            tracing::error!("the director does not run");
        }
    }

    /// The operator does something now.
    pub fn command(&self, command: Command) {
        self.send(Message::Command {
            command: Box::new(command),
            asked: Instant::now(),
        });
    }

    pub fn view(&self) -> View {
        let mut view = self.view.lock().unwrap_or_else(PoisonError::into_inner);
        view.seen = true;
        view.view.clone()
    }

    pub fn notices(&self) -> Vec<EngineNotice> {
        self.notices.try_iter().collect()
    }

    /// What happened since the last time, for the report of the show.
    pub fn records(&self) -> Vec<Record> {
        self.records.try_iter().collect()
    }

    /// Whether its thread is alive.
    pub fn is_running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.messages = None;
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the director panicked");
        }
    }
}

fn run(
    mut director: Director,
    inbox: &Receiver<Message>,
    notices: &Sender<EngineNotice>,
    records: &Sender<Record>,
    view: &Mutex<Shown>,
) {
    let mut wait = BUSY;
    loop {
        let mut next = match inbox.recv_timeout(wait) {
            Ok(message) => Some(message),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        // All that has arrived, in order, before anything slower.
        while let Some(message) = next {
            handle(&mut director, message);
            next = inbox.try_recv().ok();
        }
        director.tick(Instant::now());
        // The report has what happened before the notice about it.
        for record in director.take_records() {
            let _ = records.send(record);
        }
        for notice in director.take_notices() {
            let _ = notices.send(notice);
        }
        publish(&director, view);
        wait = if director.is_busy() { BUSY } else { IDLE };
        // A wait ends at its moment, not at the next look.
        if let Some(due) = director.next_due(Instant::now()) {
            wait = wait.min(due);
        }
    }
}

fn handle(director: &mut Director, message: Message) {
    let now = Instant::now();
    match message {
        Message::Command { command, asked } => director.apply(*command, asked, now),
        Message::Select(cue) => director.select(cue, now),
        Message::FileChanged(file) => director.file_changed(&file, now),
        Message::SetConfig(config) => director.set_config(*config),
        Message::Listen { cue, from_secs } => director.listen(cue, from_secs, now),
        Message::Tone(output) => director.tone(output),
        Message::Strip(output, change) => director.set_strip(output, change, now),
        Message::SetPatch(patch) => director.set_patch(patch, now),
        Message::SendElsewhere { lost, to, channels } => {
            director.send_elsewhere(&lost, &to, channels, now);
        }
    }
}

/// The lock is only held to swap or copy three pointers.
fn publish(director: &Director, view: &Mutex<Shown>) {
    let mut state = director.state(Instant::now());
    let (last, seen) = {
        let shown = view.lock().unwrap_or_else(PoisonError::into_inner);
        (shown.view.clone(), shown.seen)
    };
    // A peak lasts until somebody sees it.
    if !seen {
        for (new, old) in state.outputs.iter_mut().zip(&last.state.outputs) {
            if new.output == old.output {
                for (new, old) in new.peaks.iter_mut().zip(&old.peaks) {
                    *new = new.max(*old);
                }
            }
        }
        for new in &mut state.voices {
            let mut before = last.state.voices.iter();
            if let Some(old) = before.find(|old| old.voice == new.voice) {
                for (new, old) in new.peaks.iter_mut().zip(old.peaks) {
                    *new = new.max(old);
                }
            }
        }
    }
    let state = Arc::new(state);
    let show = director.live().show();
    let show = if *last.show == *show {
        last.show
    } else {
        Arc::new(show.clone())
    };
    let patch = if *last.patch == *director.patch() {
        last.patch
    } else {
        Arc::new(director.patch().clone())
    };
    let new = View {
        show,
        patch,
        state,
        times: director.live().kept_times(),
        still: director.live().still(),
    };
    *view.lock().unwrap_or_else(PoisonError::into_inner) = Shown {
        view: new,
        seen: false,
    };
}
