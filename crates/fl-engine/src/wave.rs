//! The shape of a file, to draw it. The interface reads it by itself, so that
//! it costs the engine nothing.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use fl_model::Channels;

/// The lowest and the highest sample of each stretch of a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Wave {
    pub secs: f64,
    /// Stretches in a second.
    pub per_sec: u32,
    /// From -127 to 127.
    pub peaks: Vec<[i8; 2]>,
}

/// Stretches in a second: 5 ms, finer than an ear or a hand.
const PER_SEC: u32 = 200;

/// Of what a cue with these channels plays. `Ok(None)`: `goes_on` said that it is no longer wanted.
pub fn read(
    file: &Path,
    channels: Option<&Channels>,
    goes_on: impl Fn() -> bool,
) -> Result<Option<Wave>, String> {
    let look = || look(file, channels, &goes_on);
    catch_unwind(AssertUnwindSafe(look))
        .unwrap_or_else(|_| Err(format!("{}: the decoder failed", file.display())))
}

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
    let Some(wave) = read(file, None, goes_on)? else {
        return Ok(Whole::Stopped);
    };
    Ok(match says {
        Some(says) if wave.secs + SHORT < says => Whole::Short {
            secs: wave.secs,
            says,
        },
        _ => Whole::Yes,
    })
}

fn look(
    file: &Path,
    channels: Option<&Channels>,
    goes_on: &impl Fn() -> bool,
) -> Result<Option<Wave>, String> {
    let mut decoder = crate::reader::open(file, channels)?;
    let rate = u64::from(decoder.sample_rate().max(1));
    let (mut peaks, mut block) = (Vec::new(), Vec::new());
    let (mut low, mut high) = (0.0_f32, 0.0_f32);
    let mut frames = 0_u64;
    let mut more = true;
    while more {
        if !goes_on() {
            return Ok(None);
        }
        block.clear();
        more = decoder.next_block(&mut block)?;
        for frame in block.chunks(2) {
            for sample in frame {
                low = low.min(*sample);
                high = high.max(*sample);
            }
            frames += 1;
            if frames * u64::from(PER_SEC) / rate > peaks.len() as u64 {
                peaks.push([small(low), small(high)]);
                (low, high) = (0.0, 0.0);
            }
        }
    }
    peaks.push([small(low), small(high)]);
    Ok(Some(Wave {
        secs: frames as f64 / rate as f64,
        per_sec: PER_SEC,
        peaks,
    }))
}

fn small(sample: f32) -> i8 {
    (sample.clamp(-1.0, 1.0) * 127.0).round() as i8
}

impl Wave {
    /// The lowest and the highest of what is between two moments.
    pub fn between(&self, from: f64, to: f64) -> [i8; 2] {
        let at = |secs: f64| (secs.max(0.0) * f64::from(self.per_sec)) as usize;
        let start = at(from).min(self.peaks.len());
        let end = at(to).max(start + 1).min(self.peaks.len());
        let stretch = self.peaks.get(start..end).unwrap_or_default();
        stretch
            .iter()
            .fold([0, 0], |[l, h], [low, high]| [l.min(*low), h.max(*high)])
    }
}
