//! Whether a file can be read to its end (R53). The interface does it by
//! itself, so that it costs the engine nothing.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

/// What reading a file to its end says of it (R53).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Whole {
    Yes,
    /// It ends before it says, in seconds.
    Short {
        secs: f64,
        says: f64,
    },
    /// `goes_on` said that it is no longer wanted.
    Stopped,
}

/// What a file may lack without a word: a tenth of a second, which is more
/// than what the formats leave out at their ends.
const SHORT: f64 = 0.1;

pub fn read_whole(file: &Path, goes_on: impl Fn() -> bool) -> Result<Whole, String> {
    let says = crate::reader::look(file)?.secs;
    let count = || count(file, &goes_on);
    let secs = catch_unwind(AssertUnwindSafe(count))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", file.display())))?;
    let Some(secs) = secs else {
        return Ok(Whole::Stopped);
    };
    Ok(match says {
        Some(says) if secs + SHORT < says => Whole::Short { secs, says },
        _ => Whole::Yes,
    })
}

/// How long it is, by its samples.
fn count(file: &Path, goes_on: &impl Fn() -> bool) -> Result<Option<f64>, String> {
    let mut decoder = crate::reader::open(file, None)?;
    let rate = f64::from(decoder.sample_rate().max(1));
    let (mut block, mut frames, mut more) = (Vec::new(), 0_u64, true);
    while more {
        if !goes_on() {
            return Ok(None);
        }
        block.clear();
        more = decoder.next_block(&mut block)?;
        frames += block.len() as u64 / 2;
    }
    Ok(Some(frames as f64 / rate))
}
