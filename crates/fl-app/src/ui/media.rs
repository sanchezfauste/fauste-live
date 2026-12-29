//! Which of the files that were chosen or dropped become cues. It reads
//! folders: only for a thread of its own (U4).

use std::path::{Path, PathBuf};

use fl_model::{AudioCue, CueKind, Picture, Show, StillCue};

pub const EXTENSIONS: &[&str] = &[
    "aac", "adts", "aif", "aifc", "aiff", "ape", "caf", "dff", "dsf", "flac", "m4a", "m4b", "mka",
    "mp1", "mp2", "mp3", "oga", "ogg", "opus", "wav", "wave", "weba", "wv",
];

fn is_audio(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str());
    extension.is_some_and(|e| EXTENSIONS.iter().any(|known| known.eq_ignore_ascii_case(e)))
}

/// Those that become a cue: audio, pictures and videos.
fn is_media(path: &Path) -> bool {
    is_audio(path) || fl_video::is_picture(path) || fl_video::is_video(path)
}

/// The audio files, in their order. A folder is what it has inside, by name,
/// without its own folders.
pub fn audio_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    files(paths, is_audio)
}

/// The same with the pictures and the videos.
pub fn media_files(paths: &[PathBuf]) -> Vec<PathBuf> {
    files(paths, is_media)
}

fn files(paths: &[PathBuf], is_one: fn(&Path) -> bool) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for path in paths {
        if path.is_dir() {
            let inside = std::fs::read_dir(path).into_iter().flatten();
            let inside = inside.filter_map(Result::ok).map(|entry| entry.path());
            let mut inside: Vec<PathBuf> = inside.filter(|p| p.is_file() && is_one(p)).collect();
            inside.sort_by_key(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
            found.extend(inside);
        } else if path.is_file() && is_one(path) {
            found.push(path.clone());
        }
    }
    found
}

/// The cue that a file makes.
pub fn kind_of(file: PathBuf, show: &Show) -> CueKind {
    if fl_video::is_picture(&file) {
        return CueKind::Still(StillCue {
            file: Some(file),
            ..StillCue::default()
        });
    }
    let picture = fl_video::is_video(&file).then(Picture::default);
    CueKind::Audio(AudioCue {
        picture,
        ..AudioCue::new(file, show)
    })
}
