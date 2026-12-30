use std::path::{Path, PathBuf};

use directories::ProjectDirs;

/// Where the application keeps its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub logs: PathBuf,
    /// Whether each show lives in a folder of its own in here (N5).
    shelf: bool,
}

impl Paths {
    /// The folders of the system, or the one in `FAUSTE_LIVE_HOME` (S6).
    pub fn system() -> Option<Self> {
        match std::env::var_os("FAUSTE_LIVE_HOME").filter(|home| !home.is_empty()) {
            Some(home) => std::path::absolute(home)
                .ok()
                .map(|home| Self::under(&home)),
            None => {
                let dirs = ProjectDirs::from("org", "Fauste", "Fauste Live")?;
                Some(Self {
                    config: dirs.config_dir().to_path_buf(),
                    data: dirs.data_local_dir().to_path_buf(),
                    logs: dirs.data_local_dir().join("logs"),
                    shelf: false,
                })
            }
        }
    }

    pub fn under(home: &Path) -> Self {
        Self {
            config: home.join("config"),
            data: home.join("data"),
            logs: home.join("logs"),
            shelf: false,
        }
    }

    pub fn with_shelf(self) -> Self {
        Self {
            shelf: true,
            ..self
        }
    }

    pub fn has_shelf(&self) -> bool {
        self.shelf
    }

    pub fn shows(&self) -> PathBuf {
        self.data.join("shows")
    }

    /// Where the audio files of a show are kept, on a device with a shelf.
    pub fn media(&self, show: &str, file: Option<&Path>) -> Option<PathBuf> {
        let file = file.map(Path::to_owned).or_else(|| self.draft_file(show))?;
        self.shelf.then(|| file.with_file_name("media"))
    }

    pub fn config_file(&self) -> PathBuf {
        self.config.join("config.json")
    }

    pub fn session_file(&self) -> PathBuf {
        self.data.join("session.json")
    }

    /// What was found out of the audio files. It can be deleted.
    pub fn analysis(&self) -> PathBuf {
        self.data.join("analysis")
    }

    /// Where the last audio files were chosen.
    pub fn audio_folder_file(&self) -> PathBuf {
        self.data.join("audio-folder.json")
    }

    /// `None` for an id that this application did not make: ids come from
    /// show files, and must not name other files.
    pub fn patch_file(&self, show: &str) -> Option<PathBuf> {
        is_id(show).then(|| self.data.join("patches").join(format!("{show}.json")))
    }

    /// Where a show lives until it is given a place (S3).
    pub fn draft_file(&self, show: &str) -> Option<PathBuf> {
        is_id(show).then(|| {
            let file = match self.shelf {
                true => self.shows().join(show).join("show"),
                false => self.data.join("drafts").join(show),
            };
            let (file, old) = (
                file.with_extension(EXTENSION),
                file.with_extension(OLD_EXTENSION),
            );
            // One of an earlier version stays where it is.
            if old.is_file() && !file.is_file() {
                old
            } else {
                file
            }
        })
    }

    /// The copy of a show whose own file cannot be written (S4).
    pub fn rescue_file(&self, show: &str) -> Option<PathBuf> {
        is_id(show).then(|| {
            self.data
                .join("rescued")
                .join(format!("{show}.{EXTENSION}"))
        })
    }

    /// What happened in each show (I1).
    pub fn reports(&self) -> PathBuf {
        self.data.join("reports")
    }

    /// Held by the engine while it runs.
    pub fn lock_file(&self) -> PathBuf {
        self.data.join("engine.lock")
    }
}

/// The extension of a show file (S8).
pub const EXTENSION: &str = "fshow";
/// The one that it had until 0.2.0.
pub const OLD_EXTENSION: &str = "fauste-live";

/// Whether its name is that of a show.
pub fn is_show(file: &Path) -> bool {
    let known = |end| [EXTENSION, OLD_EXTENSION].iter().any(|one| end == *one);
    file.extension().is_some_and(known)
}

pub(crate) fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// A new id for a show.
pub(crate) fn new_id() -> String {
    let mut bytes = [0_u8; 16];
    if getrandom::fill(&mut bytes).is_err() {
        // Without the random source of the system, the time is enough here:
        // an id only tells shows apart.
        let now = std::time::SystemTime::now();
        let since = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        bytes = since.as_nanos().to_le_bytes();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
