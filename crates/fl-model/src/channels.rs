//! The channels of a file that a cue plays (spec §4.12).

use serde::{Deserialize, Serialize};

/// Which channels go to each side, each at its own level. Their places in the
/// file, from 0.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Channels {
    pub left: Vec<u16>,
    pub right: Vec<u16>,
}

impl Default for Channels {
    fn default() -> Self {
        Self {
            left: vec![0],
            right: vec![1],
        }
    }
}

impl Channels {
    /// This choice without what a file of so many channels does not have.
    /// `None`: nothing is left of it, and the file is played as in R3, never in
    /// silence. `count`: `None` when it is not known.
    pub fn valid(&self, count: Option<u16>) -> Option<Self> {
        // Stereo and mono have nothing to choose.
        if count.is_some_and(|count| count <= 2) {
            return None;
        }
        let there = |side: &[u16]| -> Vec<u16> {
            let there = |place: &&u16| count.is_none_or(|count| **place < count);
            side.iter().filter(there).copied().collect()
        };
        let (left, right) = (there(&self.left), there(&self.right));
        (!left.is_empty() || !right.is_empty()).then_some(Self { left, right })
    }
}
