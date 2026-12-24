//! The code that a device needs, and where a device keeps it.

use std::fmt;
use std::io;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::private;

/// Digits and letters that are not taken for others.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
/// 80 bits: nobody finds it by trying, not even with what went through the
/// network at hand.
const LONG: usize = 16;

/// It is never in a log.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Code(String);

impl Code {
    pub fn new() -> io::Result<Self> {
        let mut bytes = [0_u8; LONG];
        getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
        // 256 is a multiple of 32: every letter is as likely.
        let letter = |byte: &u8| LETTERS.get(usize::from(byte % 32)).copied();
        Ok(Self(
            bytes.iter().filter_map(letter).map(char::from).collect(),
        ))
    }

    /// That of this computer, which is made the first time.
    pub fn of(folder: &Path) -> io::Result<Self> {
        match std::fs::read_to_string(file(folder)) {
            Ok(text) => {
                if let Ok(code) = text.parse() {
                    return Ok(code);
                }
                Self::renew(folder)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self::renew(folder),
            Err(error) => Err(error),
        }
    }

    /// Another one: those that had the one before are left out (R66).
    pub fn renew(folder: &Path) -> io::Result<Self> {
        let code = Self::new()?;
        private::write(&file(folder), code.0.as_bytes())?;
        Ok(code)
    }

    /// The key of the link.
    pub(super) fn key(&self) -> [u8; 32] {
        let mut key = [0; 32];
        for (to, from) in key.iter_mut().zip(self.0.bytes()) {
            *to = from;
        }
        key
    }
}

fn file(folder: &Path) -> std::path::PathBuf {
    folder.join("remote-code")
}

/// As people write it: in any case, with or without the dashes.
impl FromStr for Code {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let letters = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            });
        let code: String = letters.collect();
        let is_good = |byte: u8| LETTERS.contains(&byte);
        if code.len() == LONG && code.bytes().all(is_good) {
            Ok(Self(code))
        } else {
            Err("it is not a code".to_owned())
        }
    }
}

impl TryFrom<String> for Code {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        text.parse()
    }
}

impl From<Code> for String {
    fn from(code: Code) -> Self {
        code.to_string()
    }
}

/// In groups of four.
impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (n, letter) in self.0.chars().enumerate() {
            if n > 0 && n % 4 == 0 {
                f.write_str("-")?;
            }
            write!(f, "{letter}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code(…)")
    }
}

/// The computer that this device controls (R70).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computer {
    /// As the operator typed it.
    pub address: String,
    pub code: Code,
    /// Whether it was being controlled when the application was closed.
    pub active: bool,
}

impl Computer {
    pub fn load(folder: &Path) -> Option<Self> {
        let bytes = std::fs::read(folder.join("remote-place.json")).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn save(&self, folder: &Path) -> io::Result<()> {
        let bytes = serde_json::to_vec(self)?;
        private::write(&folder.join("remote-place.json"), &bytes)
    }
}
