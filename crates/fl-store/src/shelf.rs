//! The shows of a device without a file manager of its own (spec §3.4): each
//! one in a folder inside the application, with its media.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::paths::new_id;
use crate::portable::free_name;
use crate::{EXTENSION, Paths, load_show};

/// A show that can be opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shelved {
    /// As it is in the show: it may be empty.
    pub name: String,
    pub path: PathBuf,
    pub changed: SystemTime,
}

fn show_in(folder: &Path) -> Option<PathBuf> {
    let files = fs::read_dir(folder).ok()?.filter_map(Result::ok);
    let mut shows: Vec<PathBuf> = files
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION) && path.is_file())
        .collect();
    shows.sort();
    shows.into_iter().next()
}

/// The shows, the last one that changed first. It reads them all.
pub fn shelf(paths: &Paths) -> Vec<Shelved> {
    let folders = fs::read_dir(paths.shows()).into_iter().flatten();
    let folders = folders.filter_map(Result::ok).map(|entry| entry.path());
    let mut shows: Vec<Shelved> = folders
        .filter_map(|folder| show_in(&folder))
        .map(|path| Shelved {
            // One that is damaged is seen too: opening it says why.
            name: load_show(&path, 0).map_or_else(|_| String::new(), |o| o.doc.show.name),
            changed: fs::metadata(&path)
                .and_then(|of| of.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH),
            path,
        })
        .collect();
    shows.sort_by(|a, b| b.changed.cmp(&a.changed).then(a.path.cmp(&b.path)));
    shows
}

/// Takes a folder that was copied from outside to the shelf, whole. Returns
/// its show.
pub fn adopt_show(folder: &Path, paths: &Paths) -> io::Result<PathBuf> {
    let none = || io::Error::new(io::ErrorKind::NotFound, "the folder has no show");
    show_in(folder).ok_or_else(none)?;
    fs::create_dir_all(paths.shows())?;
    let place = paths.shows().join(new_id());
    fs::rename(folder, &place)?;
    show_in(&place).ok_or_else(none)
}

/// Deletes a show of the shelf with its media, and nothing else.
pub fn delete_show(show: &Path, paths: &Paths) -> io::Result<()> {
    let folder = show.parent().unwrap_or(Path::new(""));
    let known = fs::read_dir(paths.shows())?.filter_map(Result::ok);
    let mut known = known.map(|entry| entry.path());
    if !known.any(|one| one == folder && one.is_dir()) {
        let why = "it is not a show of this application";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, why));
    }
    fs::remove_dir_all(folder)
}

/// Moves a file into the media of a show. One with the same name and content
/// is there only once.
pub fn keep_media(file: &Path, media: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(media)?;
    let mut taken = std::collections::HashSet::new();
    loop {
        let place = media.join(free_name(file, &mut taken));
        if !place.exists() {
            fs::rename(file, &place)?;
            return Ok(place);
        }
        if is_same(file, &place)? {
            fs::remove_file(file)?;
            return Ok(place);
        }
    }
}

fn is_same(a: &Path, b: &Path) -> io::Result<bool> {
    if fs::metadata(a)?.len() != fs::metadata(b)?.len() {
        return Ok(false);
    }
    let (a, b) = (File::open(a)?, File::open(b)?);
    let mut a = io::BufReader::with_capacity(256 * 1024, a).bytes();
    let mut b = io::BufReader::with_capacity(256 * 1024, b).bytes();
    loop {
        match (a.next().transpose()?, b.next().transpose()?) {
            (None, None) => return Ok(true),
            (a, b) if a != b => return Ok(false),
            _ => {}
        }
    }
}
