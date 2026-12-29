//! The integration tests of `fl-store`, gathered in one binary.
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]

mod config;
mod files;
mod portable;
mod report;
mod saving;
mod shelf;

use std::path::Path;

use fl_model::{AudioCue, CueKind, NewCue, Show};
use fl_store::ShowDoc;

fn doc(files: &[&Path]) -> ShowDoc {
    let mut show = Show::new("Test");
    for file in files {
        let audio = AudioCue::new(file.to_path_buf(), &show);
        show.push(NewCue::new("Music", CueKind::Audio(audio)));
    }
    ShowDoc::new(show)
}
