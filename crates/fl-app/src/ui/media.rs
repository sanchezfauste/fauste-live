//! Which of the files that were chosen or dropped become cues. It reads
//! folders: only for a thread of its own (U4).

use std::path::{Path, PathBuf};

pub const EXTENSIONS: &[&str] = &[
    "aac", "adts", "aif", "aifc", "aiff", "ape", "caf", "dff", "dsf", "flac", "m4a", "m4b", "mka",
    "mp1", "mp2", "mp3", "oga", "ogg", "opus", "wav", "wave", "weba", "wv",
];

fn is_audio(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str());
    extension.is_some_and(|e| EXTENSIONS.iter().any(|known| known.eq_ignore_ascii_case(e)))
}

/// The audio files, in their order. A folder is what it has inside, by name,
/// without its own folders.
pub fn audio_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in paths {
        if path.is_dir() {
            let inside = std::fs::read_dir(path).into_iter().flatten();
            let inside = inside.filter_map(Result::ok).map(|entry| entry.path());
            let mut inside: Vec<PathBuf> = inside.filter(|p| p.is_file() && is_audio(p)).collect();
            inside.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
            found.extend(inside);
        } else if path.is_file() && is_audio(path) {
            found.push(path.clone());
        }
    }
    found
}
