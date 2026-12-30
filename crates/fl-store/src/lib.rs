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
mod shelf;
mod show_file;

pub use atomic::backup_path;
pub use config::{load_config, save_config};
pub use paths::{EXTENSION, OLD_EXTENSION, Paths, is_show};
pub use portable::{CopyError, Portable, file_name, save_portable};
pub use report::{Reporter, table_row};
pub use saver::{Flusher, SaveEvent, Saver};
pub use session::{
    Session, load_audio_folder, load_patch, load_session, save_audio_folder, save_patch,
    save_session,
};
pub use shelf::{Shelved, adopt_show, delete_show, keep_media, shelf};
pub use show_file::{OpenError, Opened, ShowDoc, load_show, read_show, save_show};
