//! File names in JSON. Systems accept names that are not valid Unicode, and
//! one of them must not make a show impossible to save.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Name {
    Text(String),
    /// The bytes or 16-bit units of the system.
    Raw {
        raw: Vec<u16>,
    },
}

pub fn serialize<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
    let name = match path.to_str() {
        Some(text) => Name::Text(text.to_owned()),
        None => Name::Raw { raw: units(path) },
    };
    name.serialize(serializer)
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<PathBuf, D::Error> {
    Ok(match Name::deserialize(deserializer)? {
        Name::Text(text) => PathBuf::from(text),
        Name::Raw { raw } => PathBuf::from(from_units(&raw)),
    })
}

/// The same for a file that may not be there.
pub mod option {
    use super::{Deserialize, Deserializer, Path, PathBuf, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    struct Wrapped(#[serde(with = "super")] PathBuf);

    pub fn serialize<S: Serializer>(
        path: &Option<PathBuf>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let wrapped = path.as_deref().map(|path: &Path| Wrapped(path.to_owned()));
        wrapped.serialize(serializer)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<PathBuf>, D::Error> {
        Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|wrapped| wrapped.0))
    }
}

#[cfg(windows)]
fn units(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    path.as_os_str().encode_wide().collect()
}

#[cfg(windows)]
fn from_units(raw: &[u16]) -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(raw)
}

#[cfg(not(windows))]
fn units(path: &Path) -> Vec<u16> {
    let bytes = path.as_os_str().as_encoded_bytes();
    bytes.iter().map(|byte| u16::from(*byte)).collect()
}

/// A unit that is not a byte comes from another system: that file is not
/// here anyway.
#[cfg(not(windows))]
fn from_units(raw: &[u16]) -> OsString {
    use std::os::unix::ffi::OsStringExt;
    let bytes = raw.iter().map(|unit| u8::try_from(*unit).unwrap_or(b'?'));
    OsString::from_vec(bytes.collect())
}
