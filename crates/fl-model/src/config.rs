use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Every value of the rules that a user may change.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub go: GoConfig,
    pub stop: StopConfig,
    pub engine: EngineConfig,
    pub edit: EditConfig,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GoConfig {
    /// A GO sooner than this after another is ignored (R5). 0 turns it off.
    pub min_interval_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StopConfig {
    /// The fade of **Fade stop all** (R11).
    pub fade_ms: u32,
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
}

impl Default for GoConfig {
    fn default() -> Self {
        Self {
            min_interval_ms: 300,
        }
    }
}

impl Default for StopConfig {
    fn default() -> Self {
        Self { fade_ms: 2000 }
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
        Self { undo_levels: 200 }
    }
}

impl Config {
    /// Brings every value into its range and names those it corrected.
    pub fn clamp(&mut self) -> Vec<&'static str> {
        let fields: [(&'static str, &mut u32, RangeInclusive<u32>); 5] = [
            ("go.min_interval_ms", &mut self.go.min_interval_ms, 0..=2000),
            ("stop.fade_ms", &mut self.stop.fade_ms, 0..=60_000),
            ("engine.max_voices", &mut self.engine.max_voices, 1..=1024),
            ("engine.declick_ms", &mut self.engine.declick_ms, 1..=50),
            ("edit.undo_levels", &mut self.edit.undo_levels, 1..=10_000),
        ];
        let mut corrected = Vec::new();
        for (name, value, range) in fields {
            let valid = (*value).clamp(*range.start(), *range.end());
            if valid != *value {
                *value = valid;
                corrected.push(name);
            }
        }
        corrected
    }
}
