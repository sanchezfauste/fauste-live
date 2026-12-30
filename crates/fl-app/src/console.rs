//! An interface of text, for tests and for a terminal.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crossbeam_channel::{Receiver, TryRecvError, unbounded};
use fl_engine::director::State;
use fl_link::{Bye, Client, Kind, ShowView, ToEngine, ToInterface};
use fl_model::{Command, Config, CueId, Edit, Mode, NewCue, NewScene};
use fl_store::Paths;

use crate::launch::{self, Missing};
use crate::logging;
use crate::ui::media::kind_of;

const HELP: &str = "go, next, previous, stop, pause, resume, times, panic, add <file>, scene <name>, undo, redo, status, \
devices, new <name>, open <file>, save <file>, interval <ms>, play <cue id>, press <cue id>, \
seek <cue id> <seconds>, mode rehearsal, mode show, close, close! (also stops the sound), leave";

/// `restarted`: the engine started it, and nobody writes orders.
pub fn run(paths: &Paths, restarted: bool, opens: Option<&Path>) -> Result<(), String> {
    let _log = logging::start(&paths.logs, "console");
    let lines = if restarted { None } else { read_lines() };
    let missing = if restarted {
        Missing::StartIfItDied
    } else {
        Missing::Start
    };
    let connect = |missing, opens| {
        launch::connect(paths, missing, Kind::Text, opens, || {}).map_err(|error| error.to_string())
    };
    let Some(client) = connect(missing, opens)? else {
        return Ok(());
    };
    let mut console = Console {
        client,
        show: None,
        state: None,
        config: Config::default(),
        told: String::new(),
    };
    say("connected");
    loop {
        for message in console.client.poll() {
            if let Some(bye) = console.receive(message) {
                say(&format!("bye {bye:?}"));
                return Ok(());
            }
        }
        if !console.client.is_connected() {
            // The engine died (P6).
            // One that was closing says nothing to the interface that arrives.
            let missing = match console.show {
                Some(_) => Missing::StartIfItDied,
                None => missing,
            };
            let Some(client) = connect(missing, None)? else {
                say("the application was closed");
                return Ok(());
            };
            say("the engine ended: another one started");
            console.client = client;
            say("connected");
        }
        match lines.as_ref().map(Receiver::try_recv) {
            Some(Ok(line)) => {
                if !console.command(line.trim()) {
                    return Ok(());
                }
            }
            Some(Err(TryRecvError::Disconnected)) => return Ok(()),
            Some(Err(TryRecvError::Empty)) | None => {
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn read_lines() -> Option<Receiver<String>> {
    let (out, lines) = unbounded();
    let read = move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            if out.send(line).is_err() {
                return;
            }
        }
    };
    let thread = std::thread::Builder::new().name("fl-stdin".to_owned());
    thread.spawn(read).ok().map(|_| lines)
}

fn say(line: &str) {
    tracing::info!("{line}");
    // Nobody may be reading.
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}").and_then(|()| out.flush());
}

struct Console {
    client: Client,
    show: Option<ShowView>,
    state: Option<State>,
    config: Config,
    /// The last state that was printed.
    told: String,
}

impl Console {
    fn receive(&mut self, message: ToInterface) -> Option<Bye> {
        match message {
            ToInterface::Show(show) => {
                say(&format!(
                    "show {:?} cues={} file={:?}",
                    show.show.name,
                    show.show.cues.len(),
                    show.path
                ));
                self.show = Some(show);
            }
            ToInterface::State(state) => {
                let first = self.state.is_none();
                self.state = Some(State::clone(&state));
                let now = self.describe(false);
                if first {
                    self.status();
                } else if now != self.told {
                    say(&now);
                }
                self.told = now;
            }
            ToInterface::Files(files) => {
                for file in files {
                    let (cue, secs) = (file.cue.0, file.secs.unwrap_or(-1.0));
                    say(&format!(
                        "file cue={cue} secs={secs:.1} error={:?}",
                        file.error
                    ));
                }
            }
            ToInterface::Config(config) => {
                say(&format!("config interval={}", config.go.min_interval_ms));
                self.config = *config;
            }
            ToInterface::Bye(bye) => return Some(bye),
            other => say(&format!("{other:?}")),
        }
        None
    }

    /// `positions`: also what changes all the time.
    fn describe(&self, positions: bool) -> String {
        let Some(state) = &self.state else {
            return "nothing yet".to_owned();
        };
        let voices: Vec<String> = state
            .voices
            .iter()
            .map(|voice| match positions {
                true => format!("{}@{:.3}", voice.cue.0, voice.position_secs),
                false => voice.cue.0.to_string(),
            })
            .collect();
        let timers = state.timers.iter().map(|timer| match positions {
            true => format!("{}@{:.3}", timer.cue.0, timer.left_secs),
            false => timer.cue.0.to_string(),
        });
        let timers: Vec<String> = timers.collect();
        let standby = state.standby.map(|cue| cue.0);
        let media = state.standby.and_then(|cue| {
            let of_cue = state.media.iter().find(|(id, _)| *id == cue);
            of_cue.map(|(_, media)| media)
        });
        let lost = state.outputs.iter().filter(|output| output.lost).count();
        format!(
            "state standby={standby:?} media={media:?} sounding={voices:?} timers={timers:?} lost={lost} mode={:?}",
            state.mode
        )
    }

    fn status(&self) {
        say(&self.describe(true));
    }

    /// Returns whether to go on.
    fn command(&mut self, line: &str) -> bool {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let now = Instant::now();
        let command = match word {
            "" => return true,
            "go" => Command::Go { repeat: false },
            "next" => Command::StandbyNext,
            "previous" => Command::StandbyPrevious,
            "stop" => Command::FadeStopAll,
            "times" => Command::AcceptTimes,
            "pause" => Command::PauseAll,
            "resume" => Command::ResumeAll,
            "panic" => Command::Panic,
            "mode" if rest == "show" => Command::SetMode(Mode::Show),
            "mode" if rest == "rehearsal" => Command::SetMode(Mode::Rehearsal),
            "play" | "seek" | "press" => match cue_and_secs(rest) {
                Some((cue, _)) if word == "play" => Command::Play(cue),
                Some((cue, _)) if word == "press" => Command::Press(cue),
                Some((cue, Some(secs))) => Command::Seek { cue, secs },
                _ => {
                    say(HELP);
                    return true;
                }
            },
            "undo" => Command::Undo,
            "redo" => Command::Redo,
            "scene" => match self.new_scene(rest) {
                Some(edit) => Command::Edit(edit),
                None => return true,
            },
            "add" => match self.new_cue(rest) {
                Some(edit) => Command::Edit(edit),
                None => {
                    say("which file?");
                    return true;
                }
            },
            _ => return self.other(word, rest),
        };
        self.client.send(ToEngine::command(command, now));
        true
    }

    fn other(&mut self, word: &str, rest: &str) -> bool {
        let file = || std::path::absolute(rest).ok();
        let message = match word {
            "leave" => return false,
            "status" => {
                self.status();
                return true;
            }
            "devices" => Some(ToEngine::Devices),
            "new" => Some(ToEngine::NewShow { name: rest.into() }),
            "open" => file().map(ToEngine::Open),
            "save" => file().map(ToEngine::SaveAs),
            "interval" => rest.parse().ok().map(|ms| {
                let mut config = self.config.clone();
                config.go.min_interval_ms = ms;
                ToEngine::SetConfig(Box::new(config))
            }),
            "close" => Some(ToEngine::Close { stop: false }),
            "close!" => Some(ToEngine::Close { stop: true }),
            _ => None,
        };
        match message {
            Some(message) => self.client.send(message),
            None => say(HELP),
        }
        true
    }

    /// A scene of the first level, at the end.
    fn new_scene(&self, name: &str) -> Option<Edit> {
        let show = &self.show.as_ref()?.show;
        Some(Edit::AddScene {
            index: usize::MAX,
            scene: NewScene {
                number: show.next_scene_number(usize::MAX, 0),
                name: name.to_owned(),
                depth: 0,
            },
        })
    }

    fn new_cue(&self, file: &str) -> Option<Edit> {
        let show = &self.show.as_ref()?.show;
        let file: PathBuf = std::path::absolute(file).ok()?;
        let name = file.file_stem()?.to_string_lossy().into_owned();
        let mut cue = NewCue::new(&name, kind_of(file, show));
        cue.number = show.next_cue_number(usize::MAX);
        Some(Edit::AddCue {
            index: usize::MAX,
            cue,
        })
    }
}

fn cue_and_secs(text: &str) -> Option<(CueId, Option<f64>)> {
    let mut words = text.split_whitespace();
    let cue = CueId(words.next()?.parse().ok()?);
    Some((cue, words.next().and_then(|secs| secs.parse().ok())))
}
