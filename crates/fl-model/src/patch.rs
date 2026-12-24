use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::OutputId;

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

/// Which device channels each output uses on this computer (R18). It is
/// kept apart from the show.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch(BTreeMap<OutputId, Route>);

impl Patch {
    /// The route of an output. `None`: it is not assigned, and plays on the
    /// default device (R19).
    pub fn route(&self, output: OutputId) -> Option<&Route> {
        self.0.get(&output)
    }

    /// Assigns an output, or leaves it unassigned with `None`.
    pub fn set(&mut self, output: OutputId, route: Option<Route>) {
        match route {
            Some(route) => {
                self.0.insert(output, route);
            }
            None => {
                self.0.remove(&output);
            }
        }
    }

    /// The outputs assigned to a device (R23).
    pub fn affected(&self, lost: &DeviceRef) -> Vec<OutputId> {
        let on_it = self.0.iter().filter(|(_, route)| route.device == *lost);
        on_it.map(|(output, _)| *output).collect()
    }

    /// Moves the outputs of a lost device to another one with `channels`
    /// channels (R25): to the same channels, or to the first ones when the
    /// new device lacks any of them.
    pub fn send_elsewhere(&mut self, lost: &DeviceRef, to: &DeviceRef, channels: u16) {
        let last = channels.saturating_sub(1);
        for route in self.0.values_mut().filter(|route| route.device == *lost) {
            route.device = to.clone();
            if route.channels.iter().any(|channel| *channel > last) {
                for (channel, first) in route.channels.iter_mut().zip(0..) {
                    *channel = last.min(first);
                }
            }
        }
    }
}
