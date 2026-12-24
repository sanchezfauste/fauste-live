//! Writing that leaves the old file or the new one, never a mix.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Larger files are refused: a show is text.
const MAX_BYTES: u64 = 64 * 1024 * 1024;

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(".");
    name.push(suffix);
    name.into()
}

/// The `n`th earlier version of a file, 1 being the newest.
pub fn backup_path(path: &Path, n: u32) -> PathBuf {
    sibling(path, &format!("bak{n}"))
}

/// A name next to `path` that no file has.
pub(crate) fn free_sibling(path: &Path, kind: &str) -> PathBuf {
    let mut n = 1_u32;
    loop {
        let name = sibling(path, &format!("{kind}{n}"));
        if !name.exists() || n == u32::MAX {
            return name;
        }
        n += 1;
    }
}

pub(crate) fn read(path: &Path) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    let file = File::open(path)?;
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "it is too long"));
    }
    Ok(bytes)
}

/// Replaces `path` and keeps up to `backups` earlier versions. A file with
/// the same content is left as it is.
pub(crate) fn write(path: &Path, bytes: &[u8], backups: u32) -> io::Result<()> {
    if read(path).is_ok_and(|now| now == bytes) {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = sibling(path, "tmp");
    let mut file = File::create(&new)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    // A backup that cannot be made does not stop the saving.
    if let Err(error) = rotate(path, backups) {
        tracing::warn!(path = %path.display(), %error, "no backup");
    }
    patiently(|| fs::rename(&new, path))?;
    #[cfg(unix)]
    if let Some(folder) = path
        .parent()
        .filter(|folder| !folder.as_os_str().is_empty())
    {
        File::open(folder)?.sync_all()?;
    }
    Ok(())
}

fn rotate(path: &Path, backups: u32) -> io::Result<()> {
    if backups == 0 || !path.exists() {
        return Ok(());
    }
    for n in (1..backups).rev() {
        let from = backup_path(path, n);
        if from.exists() {
            patiently(|| fs::rename(&from, backup_path(path, n + 1)))?;
        }
    }
    // A copy: the file stays in its place until the new one takes it.
    patiently(|| fs::copy(path, backup_path(path, 1))).map(drop)
}

/// On Windows another program, such as a virus scanner, may hold for a moment
/// a file that was just written.
fn patiently<T>(mut work: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let mut wait = Duration::from_millis(10);
    for _ in 0..4 {
        match work() {
            Err(error)
                if cfg!(windows)
                    && (error.kind() == io::ErrorKind::PermissionDenied
                        || matches!(error.raw_os_error(), Some(32 | 33))) =>
            {
                std::thread::sleep(wait);
                wait *= 2;
            }
            result => return result,
        }
    }
    work()
}
