//! What is projected (spec of phase 9, §4.1). It is a state and not an order:
//! whoever knows the last one knows all.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{CueId, VoiceId};

/// How a picture takes the screen (R126).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// All of it is seen, with black around.
    #[default]
    Whole,
    /// It covers the screen and loses its edges.
    Fill,
}

/// What stays when a video ends by itself (R117).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AtEnd {
    #[default]
    Black,
    /// Its last image.
    Stay,
}

/// How the picture of a video is seen (R116).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picture {
    pub fit: Fit,
    /// How long it takes to enter, and to give way to black. 0 cuts.
    pub fade_ms: u32,
    pub at_end: AtEnd,
}

/// Where a text is on the screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextPlace {
    Top,
    #[default]
    Middle,
    Bottom,
}

/// Words on the screen (R145).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScreenText {
    pub text: String,
    /// The height of its letters, in hundredths of that of the screen (R146).
    pub size: u32,
    pub place: TextPlace,
}

impl ScreenText {
    /// The sizes that can be read and that leave room for a line.
    pub const SIZES: std::ops::RangeInclusive<u32> = 2..=50;

    /// Its size as a part of the height of the screen.
    pub fn part(&self) -> f32 {
        self.size.clamp(*Self::SIZES.start(), *Self::SIZES.end()) as f32 / 100.0
    }
}

impl Default for ScreenText {
    fn default() -> Self {
        Self {
            text: String::new(),
            size: 10,
            place: TextPlace::default(),
        }
    }
}

/// Puts a picture or a text on the screen, or black (R115, R145).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StillCue {
    /// `None`: a text or black.
    #[serde(with = "crate::file_name::option", default)]
    pub file: Option<PathBuf>,
    #[serde(default)]
    pub fit: Fit,
    #[serde(default)]
    pub fade_ms: u32,
    /// Only without a file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<ScreenText>,
}

impl StillCue {
    /// The text that it puts.
    pub fn words(&self) -> Option<&ScreenText> {
        self.text.as_ref().filter(|_| self.file.is_none())
    }

    pub fn is_black(&self) -> bool {
        self.file.is_none() && self.text.is_none()
    }
}

/// What is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    pub cue: CueId,
    /// The one that a video follows. `None` in a video: its last image.
    pub voice: Option<VoiceId>,
}

/// What must be on the screen now (R114).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Screen {
    /// Another one each time that it changes.
    pub serial: u64,
    /// How long it takes to change to this.
    pub fade_ms: u32,
    /// `None`: black.
    pub shown: Option<Shown>,
}

impl Screen {
    pub(crate) fn show(&mut self, shown: Shown, fade_ms: u32) {
        self.serial += 1;
        self.fade_ms = fade_ms;
        self.shown = Some(shown);
    }

    /// Returns whether there was something else.
    pub(crate) fn black(&mut self, fade_ms: u32) -> bool {
        let was = self.shown.take().is_some();
        if was {
            self.serial += 1;
            self.fade_ms = fade_ms;
        }
        was
    }
}
