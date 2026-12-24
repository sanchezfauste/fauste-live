use serde::{Deserialize, Serialize};

/// A level in decibels, from [`Level::OFF`] to +12.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "f32")]
pub struct Level(f32);

impl Level {
    /// Silence.
    pub const OFF: Self = Self(-100.0);
    /// The sound as it is.
    pub const UNITY: Self = Self(0.0);
    const MAX: f32 = 12.0;

    /// The nearest level in range; silence for a value that is not a number.
    pub const fn new(db: f32) -> Self {
        if db.is_nan() {
            Self::OFF
        } else {
            Self(db.clamp(Self::OFF.0, Self::MAX))
        }
    }

    pub fn db(self) -> f32 {
        self.0
    }

    /// The factor to multiply samples by.
    pub fn gain(self) -> f32 {
        if self.0 <= Self::OFF.0 {
            0.0
        } else {
            10_f32.powf(self.0 / 20.0)
        }
    }
}

impl From<f32> for Level {
    fn from(db: f32) -> Self {
        Self::new(db)
    }
}
