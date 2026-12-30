//! What the window asks of the system where it runs.

use std::path::{Path, PathBuf};

use egui::{RawInput, Rect};
use fl_store::CopyError;

/// What the operator is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted {
    Audio {
        many: bool,
        /// Where a copy is kept, on a device whose files may go away (N5).
        media: Option<PathBuf>,
    },
    /// Pictures and videos, by the ends of their names.
    Seen {
        many: bool,
        kinds: Vec<&'static str>,
    },
    Show,
    /// Where to save a show, with the name that it has.
    ShowPlace(String),
    /// Where to save the cue list: the name that it has, and what it ends in.
    SheetPlace(String, &'static str),
    /// A folder for a copy of the show with its media.
    Folder,
}

/// Everything else is the same on every system.
pub trait System: Send + Sync {
    /// Asks, starting at a folder. It takes as long as the operator does:
    /// only for a thread of its own (U4). Nothing: they left it.
    fn choose(&self, wanted: &Wanted, start: Option<PathBuf>) -> Result<Vec<PathBuf>, String>;

    /// Shows a file or a folder with the application that is for it. It may
    /// take long.
    fn open(&self, path: &Path) -> std::io::Result<()>;

    /// Takes a finished copy to where the operator wants it, if it is not
    /// there. Returns where it is.
    fn deliver(&self, folder: &Path) -> Result<PathBuf, CopyError> {
        Ok(folder.to_owned())
    }

    /// Whether it is used with fingers.
    fn is_touched(&self) -> bool {
        false
    }

    /// Whether the operator asked to go back since the last call.
    fn goes_back(&self) -> bool {
        false
    }

    /// The application was closed: the window goes. A desktop needs nothing.
    fn leave(&self) {}

    /// Leaves the window behind the others, with the show going on.
    fn hide(&self) {}

    /// Whether the show needs the screen on.
    fn keep_on(&self, _on: bool) {}

    /// Adds what the window library does not give.
    fn input(&self, _ctx: &egui::Context, _raw: &mut RawInput) {}

    /// The part of the screen, in points, that nothing covers.
    fn room(&self, screen: Rect, _pixels_per_point: f32) -> Rect {
        screen
    }
}

#[cfg(not(target_os = "android"))]
pub use desktop::Desktop;

#[cfg(not(target_os = "android"))]
mod desktop {
    use std::path::{Path, PathBuf};

    use fl_store::{EXTENSION, OLD_EXTENSION};
    use pollster::block_on as wait;

    use super::{System, Wanted};
    use crate::ui::media::EXTENSIONS;

    /// A computer, with its dialogs.
    pub struct Desktop;

    impl System for Desktop {
        fn choose(&self, wanted: &Wanted, start: Option<PathBuf>) -> Result<Vec<PathBuf>, String> {
            let mut dialog = rfd::AsyncFileDialog::new();
            if let Some(folder) = start {
                dialog = dialog.set_directory(folder);
            }
            let path = |file: rfd::FileHandle| file.path().to_path_buf();
            let shows = |dialog: rfd::AsyncFileDialog| {
                dialog.add_filter("Fauste Live", &[EXTENSION, OLD_EXTENSION])
            };
            let one = match wanted {
                Wanted::Audio { many, .. } => {
                    let dialog = dialog.add_filter("Audio", EXTENSIONS);
                    if *many {
                        let files = wait(dialog.pick_files()).unwrap_or_default();
                        return Ok(files.into_iter().map(path).collect());
                    }
                    wait(dialog.pick_file())
                }
                Wanted::Seen { many, kinds } => {
                    let dialog = dialog.add_filter("Media", kinds);
                    if *many {
                        let files = wait(dialog.pick_files()).unwrap_or_default();
                        return Ok(files.into_iter().map(path).collect());
                    }
                    wait(dialog.pick_file())
                }
                Wanted::Show => wait(shows(dialog).pick_file()),
                Wanted::ShowPlace(name) => wait(
                    dialog
                        .add_filter("Fauste Live", &[EXTENSION])
                        .set_file_name(name)
                        .save_file(),
                ),
                Wanted::SheetPlace(name, end) => wait(
                    dialog
                        .add_filter(*end, &[*end])
                        .set_file_name(name)
                        .save_file(),
                ),
                Wanted::Folder => wait(dialog.pick_folder()),
            };
            Ok(one.into_iter().map(path).collect())
        }

        fn open(&self, path: &Path) -> std::io::Result<()> {
            let opener = if cfg!(target_os = "windows") {
                "explorer"
            } else if cfg!(target_os = "macos") {
                "open"
            } else {
                "xdg-open"
            };
            std::process::Command::new(opener)
                .arg(path)
                .status()
                .map(drop)
        }
    }
}
