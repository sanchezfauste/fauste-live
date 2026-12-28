//! The part of a file that a cue plays (spec §4.9).

use serde::{Deserialize, Serialize};

/// The shortest loop, in milliseconds.
pub const SHORTEST_LOOP_MS: u32 = 50;

/// Times are from the start of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub from_ms: u32,
    /// `None`: the end of the file.
    pub to_ms: Option<u32>,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    pub looped: Option<Loop>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loop {
    pub from_ms: u32,
    pub to_ms: u32,
    /// How many times it is heard. `None`: until the operator leaves it.
    #[serde(default)]
    pub times: Option<u32>,
}

impl Part {
    /// This part without the silences at its ends (R73). `sounds`: from where
    /// to where the file sounds. It never gets wider, and never cuts its loop.
    pub fn trimmed(&self, sounds: (u32, u32), length_ms: Option<u32>) -> Self {
        let now = self.valid(length_ms);
        let end = now.to_ms.or(length_ms).unwrap_or(u32::MAX);
        let (mut from, mut to) = (now.from_ms.max(sounds.0), end.min(sounds.1));
        if to <= from {
            // All that it plays is silent.
            return self.clone();
        }
        if let Some(looped) = now.looped {
            from = from.min(looped.from_ms);
            to = to.max(looped.to_ms);
        }
        let mut new = self.clone();
        if from != now.from_ms {
            new.from_ms = from;
        }
        if to != end {
            new.to_ms = Some(to);
        }
        new
    }

    /// This part without what cannot be played (R39). `length_ms`: that of the
    /// file, when it is known.
    pub fn valid(&self, length_ms: Option<u32>) -> Self {
        let inside = |ms: &u32| length_ms.is_none_or(|length| *ms <= length);
        let from_ms = if length_ms.is_some_and(|length| self.from_ms >= length) {
            0
        } else {
            self.from_ms
        };
        let to_ms = self.to_ms.filter(|to| inside(to) && *to > from_ms);
        let looped = self.looped.filter(|l| {
            l.from_ms >= from_ms
                && inside(&l.to_ms)
                && to_ms.is_none_or(|to| l.to_ms <= to)
                && l.to_ms.saturating_sub(l.from_ms) >= SHORTEST_LOOP_MS
                && l.times != Some(0)
        });
        Self {
            from_ms,
            to_ms,
            looped,
            ..*self
        }
    }
}
