//! Files that only the user can read.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// The file is never absent nor half written: without that of the engine, an
/// interface understands that the application was closed.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let new = Path::new(&new);
    // The mode only applies to a new file.
    match fs::remove_file(new) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(new)?.write_all(bytes)?;
    fs::rename(new, path)
}
