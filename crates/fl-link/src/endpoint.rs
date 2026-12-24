//! Where the engine listens. A file that only the user can read says it.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use interprocess::local_socket::Name;
use interprocess::local_socket::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Endpoint {
    /// A path, or the name of a pipe on Windows.
    pub address: String,
    /// Whoever knows it can read the files of the user.
    pub token: String,
}

/// `folder`: the data folder of the application.
pub fn endpoint_file(folder: &Path) -> PathBuf {
    folder.join("engine.json")
}

impl Endpoint {
    pub fn new(folder: &Path) -> io::Result<Self> {
        let address = format!("fauste-live-{}", random()?);
        #[cfg(unix)]
        let address = {
            // The system limits the path of a socket to about 100 bytes.
            let near = folder.join("engine.sock");
            let far = std::env::temp_dir().join(address);
            let path = if near.as_os_str().len() < 100 {
                near
            } else {
                far
            };
            path.into_os_string()
                .into_string()
                .map_err(|_| io::Error::other("the folder has a name that is not Unicode"))?
        };
        #[cfg(not(unix))]
        let _ = folder;
        Ok(Self {
            address,
            token: random()?,
        })
    }

    pub fn name(&self) -> io::Result<Name<'_>> {
        #[cfg(unix)]
        return self
            .address
            .as_str()
            .to_fs_name::<interprocess::local_socket::GenericFilePath>();
        #[cfg(not(unix))]
        return self
            .address
            .as_str()
            .to_ns_name::<interprocess::local_socket::GenericNamespaced>();
    }

    pub fn load(folder: &Path) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(endpoint_file(folder))?)?)
    }

    pub fn save(&self, folder: &Path) -> io::Result<()> {
        // The file is never absent nor half written: without it, an interface
        // understands that the application was closed.
        let new = folder.join("engine.json.new");
        // The mode only applies to a new file.
        match fs::remove_file(&new) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        options.open(&new)?.write_all(&serde_json::to_vec(self)?)?;
        fs::rename(new, endpoint_file(folder))
    }
}

fn random() -> io::Result<String> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}
