use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Level, OutputId};

/// A device of this computer, by the ids that its audio system gives.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceRef {
    pub backend: String,
    pub device: String,
}

/// Where an output leaves: one device channel for each of its own, from 0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Route {
    pub device: DeviceRef,
    pub channels: Vec<u16>,
}

/// What this computer says of an output.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "Stored", into = "Stored")]
struct Entry {
    route: Option<Route>,
    level: Level,
    muted: bool,
}

/// How it is in the file: a route as in the patches of before there were
/// levels, and what is not there has its default.
#[derive(Serialize, Deserialize)]
struct Stored {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    device: Option<DeviceRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    channels: Vec<u16>,
    #[serde(default)]
    level: Level,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    muted: bool,
}

impl From<Stored> for Entry {
    fn from(stored: Stored) -> Self {
        let Stored {
            device,
            channels,
            level,
            muted,
        } = stored;
        Self {
            route: device.map(|device| Route { device, channels }),
            level,
            muted,
        }
    }
}

impl From<Entry> for Stored {
    fn from(entry: Entry) -> Self {
        let (device, channels) = match entry.route {
            Some(route) => (Some(route.device), route.channels),
            None => (None, Vec::new()),
        };
        Self {
            device,
            channels,
            level: entry.level,
            muted: entry.muted,
        }
    }
}

/// Which device channels each output uses on this computer (R18), and its
/// level there (R76). It is kept apart from the show.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Patch(BTreeMap<OutputId, Entry>);

impl Patch {
    /// The route of an output. `None`: it is not assigned, and plays on the
    /// default device (R19).
    pub fn route(&self, output: OutputId) -> Option<&Route> {
        self.0.get(&output)?.route.as_ref()
    }

    /// Assigns an output, or leaves it unassigned with `None`.
    pub fn set(&mut self, output: OutputId, route: Option<Route>) {
        self.change(output, |entry| entry.route = route);
    }

    /// The level of an output, over that of every cue that goes to it (R76).
    pub fn level(&self, output: OutputId) -> Level {
        self.0
            .get(&output)
            .map_or(Level::UNITY, |entry| entry.level)
    }

    pub fn set_level(&mut self, output: OutputId, level: Level) {
        self.change(output, |entry| entry.level = level);
    }

    /// It is silent and keeps its level (R162).
    pub fn is_muted(&self, output: OutputId) -> bool {
        self.0.get(&output).is_some_and(|entry| entry.muted)
    }

    pub fn set_muted(&mut self, output: OutputId, muted: bool) {
        self.change(output, |entry| entry.muted = muted);
    }

    /// What the samples of an output are multiplied by.
    pub fn gain(&self, output: OutputId) -> f32 {
        match self.is_muted(output) {
            true => 0.0,
            false => self.level(output).gain(),
        }
    }

    fn change(&mut self, output: OutputId, change: impl FnOnce(&mut Entry)) {
        let entry = self.0.entry(output).or_default();
        change(entry);
        // Two patches that say the same are equal.
        if *entry == Entry::default() {
            self.0.remove(&output);
        }
    }

    /// The outputs assigned to a device (R23).
    pub fn affected(&self, lost: &DeviceRef) -> Vec<OutputId> {
        let on_it = |entry: &Entry| entry.route.as_ref().is_some_and(|r| r.device == *lost);
        let on_it = self.0.iter().filter(|(_, entry)| on_it(entry));
        on_it.map(|(output, _)| *output).collect()
    }

    /// Moves the outputs of a lost device to another one with `channels`
    /// channels (R25): to the same channels, or to the first ones when the
    /// new device lacks any of them.
    pub fn send_elsewhere(&mut self, lost: &DeviceRef, to: &DeviceRef, channels: u16) {
        let last = channels.saturating_sub(1);
        let routes = self.0.values_mut().filter_map(|entry| entry.route.as_mut());
        for route in routes.filter(|route| route.device == *lost) {
            route.device = to.clone();
            if route.channels.iter().any(|channel| *channel > last) {
                for (channel, first) in route.channels.iter_mut().zip(0..) {
                    *channel = last.min(first);
                }
            }
        }
    }
}
