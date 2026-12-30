//! What may control the show from outside (spec §4.17).

use serde::{Deserialize, Serialize};

use crate::Destination;

/// A message that a controller sends. Channels, notes and the rest count
/// from 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Trigger {
    Note { channel: u8, note: u8 },
    Controller { channel: u8, controller: u8 },
    Program { channel: u8, program: u8 },
}

/// What it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlAction {
    Go,
    FadeStopAll,
    Panic,
    /// Pauses everything (R89).
    Pause,
    /// Everything that is paused goes on.
    Resume,
    /// The screen (R119).
    Black,
    Next,
    Previous,
    /// The button of the panel in this place, from 1.
    Panel(u32),
    /// The fader of the output in this place, from 1 (R164).
    Level(u32),
    /// Its mute (R162).
    Mute(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub trigger: Trigger,
    pub action: ControlAction,
}

/// Both are off until the operator turns them on (R61).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlConfig {
    pub midi: bool,
    pub bindings: Vec<Binding>,
    pub osc: bool,
    pub osc_port: u32,
    /// Also from other devices, without protection (R63).
    pub osc_network: bool,
    /// Where the messages of the shows go (R130).
    pub destinations: Vec<Destination>,
}

impl Default for ControlConfig {
    fn default() -> Self {
        Self {
            midi: false,
            bindings: Vec::new(),
            osc: false,
            osc_port: 9000,
            osc_network: false,
            destinations: Vec::new(),
        }
    }
}

impl ControlConfig {
    pub fn trigger_of(&self, action: ControlAction) -> Option<Trigger> {
        let mut bindings = self.bindings.iter();
        let binding = bindings.find(|binding| binding.action == action)?;
        Some(binding.trigger)
    }

    pub fn action_of(&self, trigger: Trigger) -> Option<ControlAction> {
        let mut bindings = self.bindings.iter();
        let binding = bindings.find(|binding| binding.trigger == trigger)?;
        Some(binding.action)
    }

    /// Gives a message to an action, or none. Whatever it did before, it does
    /// one thing (R62).
    pub fn bind(&mut self, action: ControlAction, trigger: Option<Trigger>) {
        self.bindings
            .retain(|old| old.action != action && Some(old.trigger) != trigger);
        let new = trigger.map(|trigger| Binding { trigger, action });
        self.bindings.extend(new);
    }
}

/// Other devices of the local network (R66). The code is not here: it is
/// secret, and the configuration is written in the log.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RemoteConfig {
    pub on: bool,
    pub port: u32,
    /// How many at once.
    pub devices: u32,
}

impl Default for RemoteConfig {
    fn default() -> Self {
        Self {
            on: false,
            port: 9727,
            devices: 4,
        }
    }
}
