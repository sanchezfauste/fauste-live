//! The show and its rules (spec §4), as pure functions: no I/O, no threads
//! and no clock. [`Live`] takes commands and events with the current time and
//! returns what the engine must do.
#![deny(clippy::indexing_slicing)]

mod balance;
mod chain;
mod channels;
mod check;
mod clock;
mod config;
mod control;
mod edit;
pub mod file_name;
mod group;
mod level;
mod live;
mod message;
mod part;
mod paste;
mod patch;
mod scene;
mod screen;
mod show;
mod strip;

pub use balance::Balance;
pub use chain::Waiting;
pub use channels::Channels;
pub use check::{Problem, Seen, check};
pub use clock::{KeptTimes, NextTime, Settled, Wall};
pub use config::{
    AnalysisConfig, ClockConfig, Config, EditConfig, EngineConfig, GoConfig, InterfaceConfig,
    KeysConfig, ListenConfig, OutputConfig, PauseConfig, Place, PreloadConfig, ProjectionConfig,
    ReportConfig, ScreenRef, StopConfig, StoreConfig,
};
pub use control::{Binding, ControlAction, ControlConfig, RemoteConfig, Trigger};
pub use edit::Edit;
pub use level::Level;
pub use live::{
    Action, Command, Entering, Event, Going, Live, Media, Mode, Notice, Voice, VoiceId,
};
pub use message::{
    Address, Argument, Destination, Fault, Message, MessageCue, MidiMessage, Outgoing, Unsent,
    osc_arguments,
};
pub use part::{
    DRAWN_SILENCE_DB, Loop, MOST_LOOPS, Part, Point, SHORTEST_LOOP_MS, drawn_db, drawn_gain,
};
pub use paste::Settings;
pub use patch::{DeviceRef, Patch, Route};
pub use scene::{NewScene, Row, Scene, SceneId};
pub use screen::{AtEnd, Fit, Picture, Screen, ScreenText, Shown, StillCue, TextPlace};
pub use show::{
    Again, AudioCue, Button, Clears, Colour, Cue, CueId, CueKind, Curve, Duck, FadeCue, GoToCue,
    GroupCue, InOrder, Layout, LeaveCue, NewCue, Output, OutputId, Send, Show, StopCue, StopTarget,
    Then, WaitCue,
};
pub use strip::{Desk, Pickup, Strip};
