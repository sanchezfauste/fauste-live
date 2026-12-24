//! What belongs to this computer and not to the show.

use std::io;
use std::path::{Path, PathBuf};

use fl_model::{CueId, Patch};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::{Paths, atomic};

/// What was open, to find it again after a failure (P6).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    #[serde(with = "fl_model::file_name::option")]
    pub show: Option<PathBuf>,
    pub standby: Option<CueId>,
}

pub fn load_session(paths: &Paths) -> Session {
    load(&paths.session_file())
}

pub fn save_session(paths: &Paths, session: &Session) -> io::Result<()> {
    save(&paths.session_file(), session)
}

/// The patch of a show on this computer (R18). Without one, every output is
/// not assigned.
pub fn load_patch(paths: &Paths, show: &str) -> Patch {
    paths
        .patch_file(show)
        .map(|path| load(&path))
        .unwrap_or_default()
}

pub fn save_patch(paths: &Paths, show: &str, patch: &Patch) -> io::Result<()> {
    match paths.patch_file(show) {
        Some(path) => save(&path, patch),
        None => Ok(()),
    }
}

fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let read = atomic::read(path).and_then(|bytes| Ok(serde_json::from_slice(&bytes)?));
    read.unwrap_or_else(|error: io::Error| {
        if error.kind() != io::ErrorKind::NotFound {
            tracing::warn!(path = %path.display(), %error, "a damaged file is ignored");
        }
        T::default()
    })
}

fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    atomic::write(path, &serde_json::to_vec_pretty(value)?, 0)
}
