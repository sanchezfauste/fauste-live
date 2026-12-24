//! The files of Fauste Live (spec §6). Every file is untrusted: a damaged one
//! gives a warning or an error, never a crash.
#![deny(clippy::indexing_slicing)]

mod atomic;
mod config;
mod paths;
mod portable;
mod report;
mod saver;
mod session;
mod show_file;

pub use atomic::backup_path;
pub use config::{load_config, save_config};
pub use paths::{EXTENSION, Paths};
pub use portable::{CopyError, Portable, file_name, save_portable};
pub use report::Reporter;
pub use saver::{Flusher, SaveEvent, Saver};
pub use session::{
    Session, load_audio_folder, load_patch, load_session, save_audio_folder, save_patch,
    save_session,
};
pub use show_file::{OpenError, Opened, ShowDoc, load_show, read_show, save_show};
