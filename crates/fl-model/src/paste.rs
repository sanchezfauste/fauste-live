//! The settings of a cue that another one takes (R112).

use crate::{Cue, CueKind, Then};

/// Which of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// Its level, and how much goes to each output.
    pub levels: bool,
    pub fades: bool,
    /// The wait before it and what comes after it.
    pub times: bool,
    /// What it does to the others while it sounds.
    pub others: bool,
    pub colour: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            levels: true,
            fades: true,
            times: false,
            others: false,
            colour: false,
        }
    }
}

impl Cue {
    /// This cue with those settings of another. What one of them does not
    /// have stays as it is.
    pub fn with_settings(&self, from: &Self, what: Settings) -> Self {
        let mut cue = self.clone();
        if what.colour {
            cue.colour = from.colour;
        }
        if what.times && !matches!(cue.kind, CueKind::GoTo(_)) {
            cue.wait_ms = from.wait_ms;
            if cue.kind.takes(from.then) {
                cue.then = from.then;
            }
        }
        match (&mut cue.kind, &from.kind) {
            (CueKind::Audio(own), CueKind::Audio(from)) => {
                if what.levels {
                    own.level = from.level;
                    own.sends.clone_from(&from.sends);
                }
                if what.fades {
                    own.part.fade_in_ms = from.part.fade_in_ms;
                    own.part.fade_out_ms = from.part.fade_out_ms;
                    if let (Some(own), Some(from)) = (&mut own.picture, from.picture) {
                        own.fade_ms = from.fade_ms;
                    }
                }
                if what.others {
                    own.duck = from.duck;
                    own.clears = from.clears;
                }
            }
            (CueKind::Fade(own), CueKind::Fade(from)) => {
                if what.levels {
                    own.level = from.level;
                    own.sends.clone_from(&from.sends);
                }
                if what.fades {
                    own.duration_ms = from.duration_ms;
                    own.curve = from.curve;
                }
            }
            (CueKind::Stop(own), CueKind::Stop(from)) if what.fades => {
                own.fade_ms = from.fade_ms;
            }
            (CueKind::Still(own), CueKind::Still(from)) if what.fades => {
                own.fade_ms = from.fade_ms;
            }
            _ => {}
        }
        cue
    }
}

impl CueKind {
    /// Whether this may come after a cue of this kind.
    pub fn takes(&self, then: Then) -> bool {
        match self {
            Self::GoTo(_) => then == Then::Nothing,
            Self::Audio(_) => true,
            _ => then != Then::AtGo,
        }
    }
}
