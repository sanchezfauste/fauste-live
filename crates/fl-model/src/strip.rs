//! The strip of an output in the mixer: what changes in it, and the law of its
//! fader (R76, R162 to R164).

use serde::{Deserialize, Serialize};

use crate::Level;

/// The law of the faders of a desk: `dB = 192 * (travel^(1/8) - 1)` under the
/// top. It is fine near the top and steep near silence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desk {
    /// The top, in decibels.
    pub most: f32,
}

impl Desk {
    /// The lowest level. The end is silence.
    pub const LOW: f32 = -60.0;
    /// The fader of an output.
    pub const OUTPUT: Self = Self { most: 12.0 };
    const SCALE: f32 = 192.0;
    const ROOT: f32 = 8.0;

    fn law(self, db: f32) -> f32 {
        let part = 1.0 + (db - self.most) / Self::SCALE;
        part.clamp(0.0, 1.0).powf(Self::ROOT)
    }

    /// Where the cap is, from 0 to 1.
    pub fn at(self, db: f32) -> f32 {
        let low = self.law(Self::LOW);
        (self.law(db.clamp(Self::LOW, self.most)) - low) / (1.0 - low)
    }

    /// The decibels with the cap there.
    pub fn db(self, at: f32) -> f32 {
        let low = self.law(Self::LOW);
        let part = low + at.clamp(0.0, 1.0) * (1.0 - low);
        let db = self.most + Self::SCALE * (part.powf(1.0 / Self::ROOT) - 1.0);
        db.clamp(Self::LOW, self.most)
    }

    /// The level with the cap there. The end is silence.
    pub fn level(self, at: f32) -> Level {
        match self.db(at) {
            db if db <= Self::LOW => Level::OFF,
            db => Level::new(db),
        }
    }
}

/// A change in the strip of an output.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strip {
    Level(Level),
    Muted(bool),
    /// It is muted, or no longer.
    TurnMute,
    /// The fader of a controller is there, from 0 to 1 (R164).
    Travel(f32),
}

/// A step of a controller.
const STEP: f32 = 1.0 / 127.0;

/// The fader of a controller, which may not be where the level is. It moves
/// the level only from when it passes by it, so nothing jumps (R164).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pickup {
    last: Option<f32>,
    /// The level that it set.
    set: Option<Level>,
}

impl Pickup {
    /// The new level, if it has hold of it. `now`: the one there is.
    pub fn moved(&mut self, to: f32, now: Level) -> Option<Level> {
        let here = Desk::OUTPUT.at(now.db());
        let before = self.last.replace(to);
        let passes = before.is_some_and(|before| (before <= here) != (to <= here));
        let holds = self.set == Some(now) || passes || (to - here).abs() <= 2.0 * STEP;
        // No step of a controller is at 0 dB, and the nearest one must be.
        let is_unity = (to - Desk::OUTPUT.at(0.0)).abs() <= STEP / 2.0;
        self.set = holds.then(|| match is_unity {
            true => Level::UNITY,
            false => Desk::OUTPUT.level(to),
        });
        self.set
    }
}
