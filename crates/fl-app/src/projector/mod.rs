//! The process that shows pictures and videos (spec of phase 9, §4.2). The
//! engine tells it, on its standard input, all that must be on the screen
//! each time that it changes; it answers on its standard output. It decides
//! nothing about the show.

mod follow;
mod layers;
mod load;
pub mod window;

use std::path::PathBuf;

use fl_engine::director::Playing;
use fl_link::{ProjectionStatus, Stamp};
use fl_model::{ControlAction, Fit, KeysConfig, Place, ScreenText};
use serde::{Deserialize, Serialize};

/// The whole of what it must do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    pub place: Place,
    pub max_height: u32,
    pub keys: KeysConfig,
    /// That of [`fl_model::Screen`].
    pub serial: u64,
    pub fade_ms: u32,
    /// `None`: black.
    pub shown: Option<Thing>,
    /// What may come after it.
    pub next: Vec<Thing>,
}

/// A file or a text to be seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    /// Empty for a text.
    #[serde(with = "fl_model::file_name")]
    pub file: PathBuf,
    /// What is seen in place of a file (R145).
    pub text: Option<ScreenText>,
    pub fit: Fit,
    /// Another one when the file changes on the disk.
    pub stamp: Option<Stamp>,
    pub what: What,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Picture,
    Video(Playing),
    /// The last image of a video.
    Last,
}

impl Thing {
    /// Whether what was read for the other serves for this one.
    fn is_same(&self, other: &Self) -> bool {
        let is_video = |thing: &Self| thing.what != What::Picture;
        self.file == other.file
            && self.text == other.text
            && self.fit == other.fit
            && is_video(self) == is_video(other)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToProjector {
    Order(Box<Order>),
    /// The application ends. When the engine falls it says nothing.
    Close,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Told {
    /// Said each second, so that one that hangs is noticed.
    Alive(ProjectionStatus),
    /// Why something is not seen.
    Failed {
        #[serde(with = "fl_model::file_name")]
        file: PathBuf,
        why: String,
    },
    /// The operator closed the window of the rehearsal.
    Closed,
    /// A key of the show, when the system gave it the keyboard (R123).
    Key(ControlAction),
}
