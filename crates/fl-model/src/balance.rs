use serde::{Deserialize, Serialize};

/// Between left and right, from -1 to 1 (R141). It only lowers: at one end
/// the other side is silent, and the side of that end is as it was.
#[derive(Default, Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(from = "f32")]
pub struct Balance(f32);

impl Balance {
    /// Both sides as they are.
    pub const CENTRE: Self = Self(0.0);

    /// The nearest one in range; the centre for a value that is not a number.
    pub const fn new(side: f32) -> Self {
        if side.is_nan() {
            Self::CENTRE
        } else {
            Self(side.clamp(-1.0, 1.0))
        }
    }

    pub fn side(self) -> f32 {
        self.0
    }

    pub fn is_centre(&self) -> bool {
        self.0 == 0.0
    }

    /// The factors of left and right.
    pub fn gains(self) -> [f32; 2] {
        [(1.0 - self.0).min(1.0), (1.0 + self.0).min(1.0)]
    }
}

impl From<f32> for Balance {
    fn from(side: f32) -> Self {
        Self::new(side)
    }
}
