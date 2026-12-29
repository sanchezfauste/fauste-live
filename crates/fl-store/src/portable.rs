//! A show with a copy of its media, in one folder that works on any computer
//! (S7).

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use crate::EXTENSION;
use crate::show_file::{ShowDoc, change_files, save_show};

/// Where the media goes, inside the folder.
const MEDIA: &str = "media";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Portable {
    /// The new show file.
    pub show: PathBuf,
    /// The files that are not in the copy, because they could not be read.
    pub missing: Vec<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyError {
    Stopped,
    Io(String),
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stopped => f.write_str("it was stopped"),
            Self::Io(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for CopyError {}

impl From<io::Error> for CopyError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Makes a new folder in `place`, with the show and all its media. `goes_on`
/// gets the bytes done and their total, and says whether to continue. If it
/// does not end, nothing of it is left.
pub fn save_portable(
    doc: &ShowDoc,
    place: &Path,
    goes_on: impl Fn(u64, u64) -> bool,
) -> Result<Portable, CopyError> {
    let name = file_name(&doc.show.name, "show");
    let folder = new_folder(place, &name)?;
    let done = fill(doc, &folder, &name, &goes_on);
    // It was made here and only has what was copied.
    if done.is_err()
        && let Err(error) = fs::remove_dir_all(&folder)
    {
        tracing::warn!(folder = %folder.display(), %error, "a copy that did not end is left");
    }
    done
}

fn fill(
    doc: &ShowDoc,
    folder: &Path,
    name: &str,
    goes_on: &impl Fn(u64, u64) -> bool,
) -> Result<Portable, CopyError> {
    let media = folder.join(MEDIA);
    fs::create_dir(&media)?;
    let mut taken = HashSet::new();
    let mut places: HashMap<&Path, PathBuf> = HashMap::new();
    // In the order of the show.
    let mut files = Vec::new();
    for file in doc.show.all_cues().filter_map(|cue| cue.source()) {
        if !places.contains_key(file.as_path()) {
            places.insert(file, media.join(free_name(file, &mut taken)));
            files.push(file.as_path());
        }
    }
    let size = |file: &Path| fs::metadata(file).map_or(0, |of| of.len());
    let total = files.iter().map(|file| size(file)).sum();
    let mut done = 0;
    let mut missing = Vec::new();
    for file in files {
        let Some(to) = places.get(file) else { continue };
        // Only a file: anything else could be read for ever.
        let source = fs::metadata(file).and_then(|of| {
            if of.is_file() {
                File::open(file)
            } else {
                Err(io::ErrorKind::InvalidInput.into())
            }
        });
        let Ok(source) = source else {
            missing.push(file.to_owned());
            continue;
        };
        if !copy(source, to, &mut done, total, goes_on)? {
            missing.push(file.to_owned());
        }
    }
    let mut copy = doc.clone();
    change_files(&mut copy.show, |file| {
        places.get(file).cloned().unwrap_or_else(|| file.to_owned())
    });
    // The last one: a folder with a show is whole.
    let show = folder.join(format!("{name}.{EXTENSION}"));
    save_show(&show, &copy, 0)?;
    Ok(Portable { show, missing })
}

/// Returns whether the whole file could be read. What was copied of one that
/// could not is removed.
fn copy(
    mut from: File,
    to: &Path,
    done: &mut u64,
    total: u64,
    goes_on: &impl Fn(u64, u64) -> bool,
) -> Result<bool, CopyError> {
    let mut out = File::create_new(to)?;
    let mut buffer = vec![0; 256 * 1024];
    loop {
        if !goes_on(*done, total) {
            return Err(CopyError::Stopped);
        }
        let read = match from.read(&mut buffer) {
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => {
                tracing::warn!(to = %to.display(), %error, "a file was not copied");
                drop(out);
                fs::remove_file(to)?;
                return Ok(false);
            }
        };
        if read == 0 {
            break;
        }
        out.write_all(buffer.get(..read).unwrap_or_default())?;
        *done += read as u64;
    }
    out.sync_all()?;
    Ok(true)
}

/// A folder that was not there.
fn new_folder(place: &Path, name: &str) -> io::Result<PathBuf> {
    let mut n = 1_u32;
    loop {
        let folder = place.join(match n {
            1 => name.to_owned(),
            n => format!("{name} ({n})"),
        });
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && n < 10_000 => n += 1,
            Err(error) => return Err(error),
        }
    }
}

/// The name of a file for the copy, unlike the others even where capitals do
/// not count.
pub(crate) fn free_name(file: &Path, taken: &mut HashSet<String>) -> String {
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let name = file_name(&name, "audio");
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name.as_str(), String::new()),
    };
    let mut free = name.clone();
    let mut n = 2_u32;
    while !taken.insert(free.to_lowercase()) {
        free = format!("{stem} ({n}){extension}");
        n += 1;
    }
    free
}

/// A text as the name of a file on every system.
pub fn file_name(text: &str, empty: &str) -> String {
    let clean = |c: char| match c {
        '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
        c if c.is_control() => '-',
        c => c,
    };
    let name: String = text.trim().chars().map(clean).collect();
    let name = name.trim_end_matches(['.', ' ']);
    if name.is_empty() {
        return empty.to_owned();
    }
    // Names that Windows keeps for devices, whatever their extension.
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let stem = stem.to_ascii_lowercase();
    let of_port = |port: &str| {
        let number = stem.strip_prefix(port);
        number.is_some_and(|n| n.len() == 1 && n.chars().all(|c| c.is_ascii_digit()))
    };
    let device = ["con", "prn", "aux", "nul"].contains(&stem.as_str());
    if device || of_port("com") || of_port("lpt") {
        return format!("_{name}");
    }
    name.to_owned()
}
