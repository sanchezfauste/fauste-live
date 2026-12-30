use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fl_control::Status;
use fl_engine::director::{EngineNotice, State};
use fl_model::{
    Command, Config, CueId, DeviceRef, MessageCue, OutputId, Patch, Show, Strip, Trigger,
};
use fl_store::{OpenError, SaveEvent};
use serde::{Deserialize, Serialize};

use crate::remote::Code;

/// Both processes are the same program (P8).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What an interface is, so that the engine starts again one like it (P3).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    #[default]
    Window,
    /// For terminals and tests.
    Text,
}

/// The file of a show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowFile(#[serde(with = "fl_model::file_name")] pub PathBuf);

/// From the interface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToEngine {
    /// The first one.
    Hello {
        version: String,
        token: String,
        #[serde(default)]
        kind: Kind,
        /// The show with which the operator started the application (S8). It
        /// is opened even if another interface is already there.
        #[serde(default)]
        opens: Option<ShowFile>,
    },
    Pong(u64),
    /// Goodbye: the interface leaves and the engine stays.
    Leave,
    Command {
        command: Box<Command>,
        /// How long ago the operator did it: clocks are not shared.
        age_us: u64,
    },
    Select(Option<CueId>),
    SetPatch(Patch),
    /// The fader or the mute of an output (R162).
    Strip(OutputId, Strip),
    /// Tries an output with a tone, or ends it (R77).
    Tone(Option<OutputId>),
    /// In the headphones of the operator (R58). `None`: nothing more.
    Listen {
        cue: Option<CueId>,
        /// From this moment of its file; its start if there is none.
        from_secs: Option<f64>,
    },
    SendElsewhere {
        lost: DeviceRef,
        to: DeviceRef,
        channels: u16,
    },
    NewShow {
        name: String,
    },
    Open(#[serde(with = "fl_model::file_name")] PathBuf),
    SaveAs(#[serde(with = "fl_model::file_name")] PathBuf),
    /// It is saved and takes effect at once.
    SetConfig(Box<Config>),
    /// The next press of a controller is only told (R62), or no longer.
    Learn(bool),
    /// Sends a message without the list, in Rehearsal (U34).
    SendNow {
        cue: CueId,
        message: MessageCue,
    },
    /// Another code for the devices that control this one (R66).
    RenewCode,
    /// Asks for the devices of the computer.
    Devices,
    /// Ends both processes. Without `stop`, only when nothing sounds (P5).
    Close {
        stop: bool,
    },
}

impl ToEngine {
    /// The operator did it at `asked`.
    pub fn command(command: Command, asked: Instant) -> Self {
        let age_us = u64::try_from(asked.elapsed().as_micros()).unwrap_or(u64::MAX);
        Self::Command {
            command: Box::new(command),
            age_us,
        }
    }
}

/// When the operator did something, on the clock of the engine.
pub fn asked(age_us: u64) -> Instant {
    let now = Instant::now();
    now.checked_sub(Duration::from_micros(age_us))
        .unwrap_or(now)
}

/// From the engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToInterface {
    Welcome,
    Refused(Refusal),
    Show(ShowView),
    State(Arc<State>),
    Notice(LinkNotice),
    Devices(Vec<Device>),
    /// The one in use, corrected.
    Config(Box<Config>),
    /// The press that was asked for.
    Learnt(Trigger),
    /// What is heard from outside (R61).
    Control(Status),
    /// The MIDI outputs that are connected (R135).
    MidiOutputs(Vec<String>),
    /// How another device can control this one.
    Remote(RemoteStatus),
    /// What is projected, and where (R122).
    Projection(ProjectionStatus),
    /// What is known of the files of the show. The others are being looked at.
    Files(Vec<FileInfo>),
    /// Somebody started the application again: come to the front.
    Raise,
    /// To be answered from the thread that draws.
    Ping(u64),
    /// Something sounds: `Close { stop: true }` closes anyway (P5).
    ConfirmClose,
    Bye(Bye),
}

/// The show, sent when it changes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShowView {
    /// What ties the show to its patch on each computer.
    pub id: String,
    pub show: Arc<Show>,
    pub patch: Arc<Patch>,
    /// `None` until it is given a place.
    #[serde(with = "fl_model::file_name::option")]
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkNotice {
    Engine(EngineNotice),
    Save(SaveEvent),
    /// The show was not opened, and the one before stays.
    NotOpened {
        #[serde(with = "fl_model::file_name")]
        path: PathBuf,
        error: OpenError,
    },
    /// The file is damaged and an earlier version was opened.
    FromBackup(u32),
    /// Values of the show that took their default.
    Repaired(Vec<String>),
    /// Another show cannot be opened while something sounds.
    StillSounding,
    /// The system refused to keep the computer awake (A1).
    MaySleep,
    /// Another application took the sound of the device (N4).
    SoundTaken,
    /// A controller was unplugged, or is there again (R65).
    Input {
        name: String,
        lost: bool,
    },
    /// The MIDI output of a destination was unplugged, or is there again
    /// (R135).
    Destination {
        name: String,
        lost: bool,
    },
    /// It is not seen, and why (R120).
    NotSeen {
        #[serde(with = "fl_model::file_name")]
        file: PathBuf,
        why: String,
    },
    /// Why OSC is not heard.
    OscRefused(String),
    /// A device controls this one, or no longer (R69).
    Device {
        name: String,
        lost: bool,
    },
    /// The order took too long to arrive and was not done (R68).
    TooLate,
    /// The engine fell and another one started (P6). It is said by the
    /// interface itself.
    AnotherEngine,
    /// What the operator chose is of no use, and why. It is said by the
    /// interface itself.
    Refused(String),
}

/// How the projection is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectionStatus {
    /// It is there, or it should be.
    pub on: bool,
    /// Its screen is not there (R124).
    pub lost: bool,
    /// It fell too many times and is not started again.
    pub fallen: bool,
    /// Videos can be read: `ffmpeg` is there (R127).
    pub video: bool,
}

/// What the operator needs to know to control this one from another device.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteStatus {
    pub addresses: Vec<String>,
    /// `None`: it is off, or it cannot be on.
    pub code: Option<Code>,
    /// Why nobody can enter, when it is on.
    pub error: Option<String>,
    /// Those that are connected.
    pub devices: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileInfo {
    pub cue: CueId,
    /// How long it is. `None`: the file does not say.
    pub secs: Option<f64>,
    /// How many channels it has. `None`: the file does not say.
    pub channels: Option<u16>,
    /// Why it cannot sound.
    pub error: Option<String>,
    /// Another one when the file changes on the disk (R78).
    #[serde(default)]
    pub stamp: Option<Stamp>,
}

/// The size of a file and the time of its last change, in nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Stamp {
    pub bytes: u64,
    pub changed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub device: DeviceRef,
    pub name: String,
    pub detail: Option<String>,
    pub channels: u16,
    /// The one the system uses by default.
    pub default: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    /// The engine that runs is of this other version.
    Version(String),
    Token,
    /// Another interface is open and answers. It was brought to the front.
    AlreadyOpen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bye {
    /// The engine ends, with everything saved.
    Closed,
    /// It did not answer and another interface took its place.
    Replaced,
}
