use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::{Address, ControlConfig, RemoteConfig, Route};

/// Every value of the rules that a user may change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub go: GoConfig,
    pub stop: StopConfig,
    pub pause: PauseConfig,
    pub clock: ClockConfig,
    pub engine: EngineConfig,
    pub edit: EditConfig,
    pub output: OutputConfig,
    pub preload: PreloadConfig,
    pub panel: PanelConfig,
    pub projection: ProjectionConfig,
    pub listen: ListenConfig,
    pub control: ControlConfig,
    pub remote: RemoteConfig,
    pub store: StoreConfig,
    pub report: ReportConfig,
    pub analysis: AnalysisConfig,
    pub interface: InterfaceConfig,
}

/// The headphones of the operator (R59).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ListenConfig {
    /// `None`: there is no pre-listen.
    pub route: Option<Route>,
}

/// Where the pictures and videos of the show are seen (R122).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectionConfig {
    pub place: Place,
    /// A video is read with these lines at most. More ask more of the computer.
    pub max_height: u32,
}

impl Default for ProjectionConfig {
    fn default() -> Self {
        Self {
            place: Place::None,
            max_height: 1080,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// Nothing is projected.
    #[default]
    None,
    /// To rehearse on a computer with one screen.
    Window,
    Screen(ScreenRef),
}

/// A screen of the system, by its name and where it is on the desktop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenRef {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

/// The cues that are fired freely (R48).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PanelConfig {
    /// How many of its cues, from the first one, are kept ready.
    pub ready: u32,
}

impl Default for PanelConfig {
    fn default() -> Self {
        Self { ready: 32 }
    }
}

/// What is written of each show (spec §9.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReportConfig {
    /// How many reports, from the last one, are kept.
    pub kept: u32,
}

impl Default for ReportConfig {
    fn default() -> Self {
        Self { kept: 100 }
    }
}

/// What the files are like, and what is proposed from it (spec §4.19).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AnalysisConfig {
    /// What is kept on disk may take this much. 0: nothing is kept.
    pub cache_mb: u32,
    /// What is this far below full scale, or more, is silence (R73).
    pub silence_db: u32,
    /// What is left of the silence at each side.
    pub margin_ms: u32,
    /// The loudness that a cue is brought to, below full scale (R74).
    pub loudness_db: u32,
    /// How far below full scale the true peak stays.
    pub peak_db: u32,
    /// An audio that enters the show is brought to that loudness (R156).
    pub match_new: bool,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            cache_mb: 512,
            silence_db: 60,
            margin_ms: 20,
            loudness_db: 16,
            peak_db: 1,
            match_new: true,
        }
    }
}

/// How the show is saved (spec §6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoreConfig {
    /// Edits closer than this are saved together.
    pub save_debounce_ms: u32,
    /// How many earlier versions of a show are kept.
    pub backups: u32,
}

/// How the engine looks after the interface (spec §3.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InterfaceConfig {
    /// An interface that falls more times than this within the window is not
    /// started again.
    pub max_restarts: u32,
    pub restart_window_secs: u32,
    /// Without an answer for this long, another interface takes its place.
    pub unresponsive_ms: u32,
    /// The language of the texts, such as `es-ES`. Empty: that of the system.
    pub language: String,
    /// The end of a cue is told this long before (U21). 0 turns it off.
    pub end_warning_secs: u32,
    /// How long a meter holds its highest peak (U22). 0 turns it off.
    pub peak_hold_ms: u32,
    /// The width of the panel beside the list (U24), in points. 0: the one
    /// that suits the window.
    pub panel_width: u32,
    pub keys: KeysConfig,
}

/// The keys of the show (U1), by the names that the interface knows. One that
/// it does not know does nothing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeysConfig {
    pub go: String,
    /// **Fade stop all**, and a panic when it is pressed again.
    pub stop: String,
    pub next: String,
    pub previous: String,
    /// Pauses everything, and makes it go on (U27).
    pub pause: String,
    /// They turn the pages of the panel (U54).
    pub page_next: String,
    pub page_previous: String,
}

impl Default for KeysConfig {
    fn default() -> Self {
        Self {
            go: "Space".to_owned(),
            stop: "Escape".to_owned(),
            next: "Down".to_owned(),
            previous: "Up".to_owned(),
            pause: "P".to_owned(),
            page_next: "PageDown".to_owned(),
            page_previous: "PageUp".to_owned(),
        }
    }
}

impl Default for StoreConfig {
    fn default() -> Self {
        Self {
            save_debounce_ms: 1000,
            backups: 10,
        }
    }
}

impl Default for InterfaceConfig {
    fn default() -> Self {
        Self {
            max_restarts: 3,
            restart_window_secs: 60,
            unresponsive_ms: 3000,
            language: String::new(),
            end_warning_secs: 10,
            peak_hold_ms: 2000,
            panel_width: 0,
            keys: KeysConfig::default(),
        }
    }
}

/// How devices are opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    pub sample_rate: u32,
    pub buffer_frames: u32,
    /// How often a lost device is looked for.
    pub retry_ms: u32,
    /// A device that asks for no sound in this time is lost. 0 turns it off.
    pub stall_ms: u32,
    /// A device that adds more than this to each GO is marked. 0 turns it off.
    pub warn_delay_ms: u32,
    /// How far below full scale the tone that tries an output is (R77).
    pub tone_db: u32,
    /// How long it lasts, on each side.
    pub tone_ms: u32,
}

/// What is kept ready so that GO is immediate (spec §5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PreloadConfig {
    /// How many cues after the standby.
    pub cues: u32,
    /// The start of a long file that is kept in memory.
    pub head_secs: u32,
    /// A file up to this long is kept whole.
    pub whole_secs: u32,
    /// How far ahead of the sound the rest of a file is read.
    pub buffer_secs: u32,
    /// The limit of all of it. The standby cue is always prepared.
    pub memory_mb: u32,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            sample_rate: 48_000,
            buffer_frames: 256,
            retry_ms: 1000,
            stall_ms: 1000,
            warn_delay_ms: 30,
            tone_db: 18,
            tone_ms: 1000,
        }
    }
}

impl Default for PreloadConfig {
    fn default() -> Self {
        Self {
            cues: 8,
            head_secs: 2,
            whole_secs: 30,
            buffer_secs: 5,
            memory_mb: 1024,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GoConfig {
    /// A GO sooner than this after another is ignored (R5). 0 turns it off.
    pub min_interval_ms: u32,
    /// How long a cue that repeats takes to leave when a second GO brings the
    /// next one in before its end (R84).
    pub early_fade_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StopConfig {
    /// The fade of **Fade stop all** (R11).
    pub fade_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PauseConfig {
    /// How long a cue takes to pause, and to go on (R88).
    pub fade_ms: u32,
}

/// Cues at a time of the day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClockConfig {
    /// How long GO is ignored after a time fired the standby cue (R102).
    pub guard_ms: u32,
    /// How late a cue may be fired (R105).
    pub late_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EngineConfig {
    /// How many voices may sound at once (R9).
    pub max_voices: u32,
    /// The ramp of a cut (R12).
    pub declick_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct EditConfig {
    /// How many steps undo keeps (R16).
    pub undo_levels: u32,
    /// Changes of the levels of a cue closer than this are one step. 0 turns
    /// it off.
    pub merge_ms: u32,
}

impl Default for GoConfig {
    fn default() -> Self {
        Self {
            min_interval_ms: 300,
            early_fade_ms: 300,
        }
    }
}

impl Default for StopConfig {
    fn default() -> Self {
        Self { fade_ms: 2000 }
    }
}

impl Default for PauseConfig {
    fn default() -> Self {
        Self { fade_ms: 200 }
    }
}

impl Default for ClockConfig {
    fn default() -> Self {
        Self {
            guard_ms: 2000,
            late_ms: 5000,
        }
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self {
            max_voices: 64,
            declick_ms: 5,
        }
    }
}

impl Default for EditConfig {
    fn default() -> Self {
        Self {
            undo_levels: 200,
            merge_ms: 1000,
        }
    }
}

impl Config {
    /// Brings every value into its range and names those it corrected.
    pub fn clamp(&mut self) -> Vec<&'static str> {
        let fields: [(&'static str, &mut u32, RangeInclusive<u32>); 41] = [
            ("go.min_interval_ms", &mut self.go.min_interval_ms, 0..=2000),
            ("go.early_fade_ms", &mut self.go.early_fade_ms, 0..=60_000),
            ("pause.fade_ms", &mut self.pause.fade_ms, 0..=10_000),
            ("clock.guard_ms", &mut self.clock.guard_ms, 0..=10_000),
            ("clock.late_ms", &mut self.clock.late_ms, 500..=60_000),
            ("stop.fade_ms", &mut self.stop.fade_ms, 0..=60_000),
            ("engine.max_voices", &mut self.engine.max_voices, 1..=1024),
            ("engine.declick_ms", &mut self.engine.declick_ms, 1..=50),
            ("remote.port", &mut self.remote.port, 1024..=65_535),
            ("remote.devices", &mut self.remote.devices, 1..=16),
            (
                "control.osc_port",
                &mut self.control.osc_port,
                1024..=65_535,
            ),
            ("edit.undo_levels", &mut self.edit.undo_levels, 1..=10_000),
            ("edit.merge_ms", &mut self.edit.merge_ms, 0..=10_000),
            (
                "output.sample_rate",
                &mut self.output.sample_rate,
                8000..=384_000,
            ),
            (
                "output.buffer_frames",
                &mut self.output.buffer_frames,
                16..=8192,
            ),
            ("output.retry_ms", &mut self.output.retry_ms, 100..=60_000),
            ("output.stall_ms", &mut self.output.stall_ms, 0..=60_000),
            (
                "output.warn_delay_ms",
                &mut self.output.warn_delay_ms,
                0..=1000,
            ),
            (
                "interface.panel_width",
                &mut self.interface.panel_width,
                0..=10_000,
            ),
            ("output.tone_db", &mut self.output.tone_db, 0..=60),
            ("output.tone_ms", &mut self.output.tone_ms, 100..=10_000),
            (
                "interface.end_warning_secs",
                &mut self.interface.end_warning_secs,
                0..=300,
            ),
            (
                "interface.peak_hold_ms",
                &mut self.interface.peak_hold_ms,
                0..=60_000,
            ),
            (
                "store.save_debounce_ms",
                &mut self.store.save_debounce_ms,
                0..=60_000,
            ),
            ("report.kept", &mut self.report.kept, 1..=10_000),
            ("store.backups", &mut self.store.backups, 0..=100),
            (
                "interface.max_restarts",
                &mut self.interface.max_restarts,
                0..=100,
            ),
            (
                "interface.restart_window_secs",
                &mut self.interface.restart_window_secs,
                1..=3600,
            ),
            (
                "interface.unresponsive_ms",
                &mut self.interface.unresponsive_ms,
                500..=60_000,
            ),
            ("analysis.cache_mb", &mut self.analysis.cache_mb, 0..=65_536),
            (
                "analysis.silence_db",
                &mut self.analysis.silence_db,
                20..=100,
            ),
            ("analysis.margin_ms", &mut self.analysis.margin_ms, 0..=1000),
            (
                "analysis.loudness_db",
                &mut self.analysis.loudness_db,
                6..=36,
            ),
            ("analysis.peak_db", &mut self.analysis.peak_db, 0..=12),
            (
                "projection.max_height",
                &mut self.projection.max_height,
                240..=4320,
            ),
            ("panel.ready", &mut self.panel.ready, 0..=1000),
            ("preload.cues", &mut self.preload.cues, 1..=100),
            ("preload.head_secs", &mut self.preload.head_secs, 1..=30),
            ("preload.whole_secs", &mut self.preload.whole_secs, 0..=600),
            ("preload.buffer_secs", &mut self.preload.buffer_secs, 1..=60),
            (
                "preload.memory_mb",
                &mut self.preload.memory_mb,
                64..=65_536,
            ),
        ];
        let mut corrected = Vec::new();
        for (name, value, range) in fields {
            let valid = (*value).clamp(*range.start(), *range.end());
            if valid != *value {
                *value = valid;
                corrected.push(name);
            }
        }
        for destination in &mut self.control.destinations {
            if let Address::Osc { port, .. } = &mut destination.address
                && !(1..=65_535).contains(port)
            {
                *port = (*port).clamp(1, 65_535);
                corrected.push("control.destinations");
            }
        }
        corrected
    }
}
