//! Pictures and videos (spec of phase 9, §5). Pictures are read here. Videos
//! are read by `ffmpeg`, a program of the system that runs apart: one that
//! falls or hangs is only a picture that stops.
#![deny(clippy::indexing_slicing)]

mod frames;
mod probe;
mod still;
mod tools;

use std::path::Path;

pub use frames::{Frame, Frames};
pub use probe::{About, probe};
pub use still::still;
pub use tools::{Tools, find};

pub const VIDEOS: &[&str] = &[
    "3gp", "avi", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "mxf", "ogv",
    "ts", "vob", "webm", "wmv",
];

pub const PICTURES: &[&str] = &["bmp", "gif", "jpeg", "jpg", "png", "tif", "tiff", "webp"];

fn is_one_of(path: &Path, known: &[&str]) -> bool {
    let extension = path.extension().and_then(|e| e.to_str());
    extension.is_some_and(|e| known.iter().any(|known| known.eq_ignore_ascii_case(e)))
}

pub fn is_video(path: &Path) -> bool {
    is_one_of(path, VIDEOS)
}

pub fn is_picture(path: &Path) -> bool {
    is_one_of(path, PICTURES)
}

/// What every image is brought to, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    /// Of an image in RGBA.
    pub fn bytes(self) -> usize {
        self.width as usize * self.height as usize * 4
    }

    /// The same shape, with these lines at most.
    pub fn within(self, height: u32) -> Self {
        if self.height <= height {
            return self;
        }
        let width = u64::from(self.width) * u64::from(height) / u64::from(self.height);
        Self {
            width: u32::try_from(width).unwrap_or(u32::MAX).max(1),
            height,
        }
    }
}
