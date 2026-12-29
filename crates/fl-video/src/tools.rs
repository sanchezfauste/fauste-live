//! Where `ffmpeg` is.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The folder where both programs are, before any other.
const FOLDER: &str = "FAUSTE_LIVE_FFMPEG";

/// Where they are often put and that an application opened from the desktop
/// does not have in its path.
const USUAL: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tools {
    pub ffmpeg: PathBuf,
    pub ffprobe: PathBuf,
}

/// `None`: it is not installed. It only looks at a few folders.
pub fn find() -> Option<Tools> {
    if let Some(folder) = std::env::var_os(FOLDER) {
        return in_folder(Path::new(&folder));
    }
    let own = std::env::current_exe().ok();
    let own = own.and_then(|program| program.parent().map(Path::to_owned));
    let path = std::env::var_os("PATH").unwrap_or_default();
    let usual = USUAL.iter().map(PathBuf::from);
    let mut folders = own
        .into_iter()
        .chain(std::env::split_paths(&path))
        .chain(usual);
    folders.find_map(|folder| in_folder(&folder))
}

fn in_folder(folder: &Path) -> Option<Tools> {
    // A relative one would be that of whoever wrote the files of the show.
    let program = |name: &str| {
        let file = folder.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        (folder.is_absolute() && file.is_file()).then_some(file)
    };
    Some(Tools {
        ffmpeg: program("ffmpeg")?,
        ffprobe: program("ffprobe")?,
    })
}

/// Only files are read, whatever the file says: a list of parts may name an
/// address of the network.
pub(crate) const ONLY_FILES: [&str; 2] = ["-protocol_whitelist", "file"];

/// The name of a file as the programs take it: never an option or an address.
pub(crate) fn input(file: &Path) -> std::ffi::OsString {
    let mut name = std::ffi::OsString::from("file:");
    name.push(file);
    name
}

pub(crate) fn command(program: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .args([OsStr::new("-v"), OsStr::new("error")])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
    }
    command
}
