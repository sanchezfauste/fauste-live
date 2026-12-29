//! The part of a file that a cue plays (spec §4.9).

use serde::{Deserialize, Deserializer, Serialize};

use crate::Level;

/// The shortest loop, in milliseconds.
pub const SHORTEST_LOOP_MS: u32 = 50;

/// The loops of a part that are played: each one keeps its file open, and a
/// show file may say any number.
pub const MOST_LOOPS: usize = 16;

/// Times are from the start of the file.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub from_ms: u32,
    /// `None`: the end of the file.
    pub to_ms: Option<u32>,
    pub fade_in_ms: u32,
    pub fade_out_ms: u32,
    /// One after another (R147). There was only one before.
    #[serde(alias = "looped", deserialize_with = "one_or_many")]
    pub loops: Vec<Loop>,
    /// The level drawn over the waveform (R143). None: as it is.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<Point>,
}

/// The level at a moment of the file (R143).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub at_ms: u32,
    /// From silence to 0 dB: it only lowers (R144).
    pub level: Level,
}

/// Where a level that is drawn is already silence, in decibels.
pub const DRAWN_SILENCE_DB: f32 = -60.0;

/// The gain of a point.
fn drawn(level: Level) -> f32 {
    level.db().clamp(DRAWN_SILENCE_DB, 0.0)
}

/// The level drawn by `points`, in decibels, at a moment of the file in
/// milliseconds: a straight line between two of them, and that of the nearest
/// one before the first and after the last (R143).
pub fn drawn_db(points: &[Point], at_ms: f64) -> f32 {
    let next = points.partition_point(|point| f64::from(point.at_ms) <= at_ms);
    let after = points.get(next);
    let before = next.checked_sub(1).and_then(|index| points.get(index));
    match (before, after) {
        (Some(before), Some(after)) => {
            let (from, to) = (f64::from(before.at_ms), f64::from(after.at_ms));
            let t = ((at_ms - from) / (to - from)) as f32;
            let (low, high) = (drawn(before.level), drawn(after.level));
            low + (high - low) * t
        }
        (Some(only), None) | (None, Some(only)) => drawn(only.level),
        (None, None) => 0.0,
    }
}

/// The factor of [`drawn_db`].
pub fn drawn_gain(points: &[Point], at_ms: f64) -> f32 {
    let db = drawn_db(points, at_ms);
    if db <= DRAWN_SILENCE_DB {
        0.0
    } else {
        10_f32.powf(db / 20.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loop {
    pub from_ms: u32,
    pub to_ms: u32,
    /// How many times it is heard. `None`: until the operator leaves it.
    #[serde(default)]
    pub times: Option<u32>,
}

fn one_or_many<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Loop>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Read {
        Many(Vec<Loop>),
        One(Option<Loop>),
    }
    Ok(match Read::deserialize(from)? {
        Read::Many(loops) => loops,
        Read::One(looped) => looped.into_iter().collect(),
    })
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
        for looped in &now.loops {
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

    /// Whether the other is this one with nothing but its levels changed.
    pub(crate) fn only_levels(&self, other: &Self) -> bool {
        let mut like = other.clone();
        for (point, own) in like.points.iter_mut().zip(&self.points) {
            point.level = own.level;
        }
        like == *self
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
        let can_be = |l: &Loop| {
            l.from_ms >= from_ms
                && inside(&l.to_ms)
                && to_ms.is_none_or(|to| l.to_ms <= to)
                && l.to_ms.saturating_sub(l.from_ms) >= SHORTEST_LOOP_MS
                && l.times != Some(0)
        };
        let mut loops: Vec<Loop> = self.loops.iter().copied().filter(can_be).collect();
        loops.sort_by_key(|l| l.from_ms);
        // One over another is not there (R147).
        let mut free = 0;
        loops.retain(|l| {
            let fits = l.from_ms >= free;
            if fits {
                free = l.to_ms;
            }
            fits
        });
        loops.truncate(MOST_LOOPS);
        let mut points = self.points.clone();
        points.sort_by_key(|point| point.at_ms);
        Self {
            from_ms,
            to_ms,
            loops,
            points,
            ..*self
        }
    }
}
