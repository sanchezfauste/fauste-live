use serde::{Deserialize, Serialize};

/// A level in decibels, from [`Level::OFF`] to +12.
/// The default is 0 dB.
#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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

    /// The one that brings a sound to its target (R74). `lufs` is its loudness
    /// and `peak` its true peak, and `target_db` and `peak_db` how far below
    /// full scale each one may be. `None`: they are not numbers.
    pub fn to_match(lufs: f64, peak: f64, target_db: u32, peak_db: u32) -> Option<Self> {
        let loud = -f64::from(target_db) - lufs;
        let most = -f64::from(peak_db) - peak;
        // Down to a step of 0.1 dB. A rounding does not take one away.
        let db = (loud.min(most) * 10.0 + 1.0e-6).floor() / 10.0;
        (lufs.is_finite() && peak.is_finite()).then(|| Self::new(db as f32))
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
