//! A message on the wire: its length in 4 bytes, and JSON.

use std::io::{self, Read, Write};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// Nothing longer is read or written. A show of thousands of cues takes less.
pub(crate) const MAX_FRAME: u32 = 64 * 1024 * 1024;

/// Whole, or an error.
pub fn write(mut to: impl Write, message: &impl Serialize) -> io::Result<()> {
    let mut frame = vec![0; 4];
    serde_json::to_writer(&mut frame, message)?;
    let length = u32::try_from(frame.len() - 4).unwrap_or(u32::MAX);
    if length > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "too long"));
    }
    if let Some(start) = frame.first_chunk_mut::<4>() {
        *start = length.to_le_bytes();
    }
    to.write_all(&frame)?;
    to.flush()
}

/// It waits for a whole one.
pub fn read<T: DeserializeOwned>(mut from: impl Read) -> io::Result<T> {
    let mut length = [0; 4];
    from.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length);
    if length > MAX_FRAME {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "too long"));
    }
    // It grows with what arrives, not with what was announced.
    let mut frame = Vec::new();
    from.take(length.into()).read_to_end(&mut frame)?;
    if frame.len() < length as usize {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(serde_json::from_slice(&frame)?)
}
