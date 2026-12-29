//! The sound of a file. That of a video lasts as long as its picture, in
//! silence if it has to (R116).

use std::path::Path;

use fc_decode::FileDecoder;

/// Silence that is given at a time, in frames.
const PAD: u64 = 4096;

/// The rate of a video that has no sound.
const RATE: u32 = 48_000;

pub struct Sound {
    /// `None`: a video without sound.
    decoder: Option<FileDecoder>,
    /// That of the picture, in seconds.
    seen: Option<f64>,
    /// In frames, from the start of the file.
    at: u64,
    /// The decoder has nothing more to give.
    ended: bool,
}

impl Sound {
    pub fn open(file: &Path) -> Result<Self, String> {
        let decoder = FileDecoder::open(file);
        if !fl_video::is_video(file) {
            return decoder.map(|decoder| Self::of(Some(decoder), None));
        }
        match (decoder, fl_video::probe(file)) {
            (Ok(decoder), about) => {
                let seen = about.ok().and_then(|about| about.secs);
                Ok(Self::of(Some(decoder), seen))
            }
            (Err(_), Ok(about)) if !about.has_sound && about.secs.is_some() => {
                Ok(Self::of(None, about.secs))
            }
            (Err(error), Ok(_)) => Err(format!("its sound cannot be read: {error}")),
            (Err(error), Err(why)) => Err(format!("{error} ({why})")),
        }
    }

    fn of(decoder: Option<FileDecoder>, seen: Option<f64>) -> Self {
        Self {
            ended: decoder.is_none(),
            decoder,
            seen,
            at: 0,
        }
    }

    /// To find out what the file is like.
    pub fn into_decoder(self) -> Result<FileDecoder, String> {
        self.decoder.ok_or_else(|| "it has no sound".to_owned())
    }

    pub fn sample_rate(&self) -> u32 {
        self.decoder.as_ref().map_or(RATE, FileDecoder::sample_rate)
    }

    pub fn channels(&self) -> usize {
        self.decoder.as_ref().map_or(2, FileDecoder::channels)
    }

    pub fn choose_channels(&mut self, left: &[usize], right: &[usize]) {
        if let Some(decoder) = &mut self.decoder {
            decoder.choose_channels(left, right);
        }
    }

    /// What the file says that it lasts, if it says it.
    pub fn duration_hint_secs(&self) -> Option<f64> {
        let heard = self.decoder.as_ref().map(FileDecoder::duration_hint_secs);
        match heard {
            // It is as long as the longest.
            Some(heard) => Some(heard?.max(self.seen.unwrap_or(0.0))),
            None => self.seen,
        }
    }

    /// The next frame is that of this moment.
    pub fn seek(&mut self, secs: f64) -> Result<(), String> {
        self.at = (secs.max(0.0) * f64::from(self.sample_rate())).round() as u64;
        let Some(decoder) = &mut self.decoder else {
            return Ok(());
        };
        let sought = decoder.seek(secs);
        // Its sound may end before.
        self.ended = sought.is_err() && self.seen.is_some_and(|seen| secs <= seen);
        if self.ended { Ok(()) } else { sought }
    }

    /// Adds the next block, in stereo. `false` at the end.
    pub fn next_block(&mut self, out: &mut Vec<f32>) -> Result<bool, String> {
        let start = out.len();
        if let Some(decoder) = self.decoder.as_mut().filter(|_| !self.ended) {
            self.ended = !decoder.next_block(out)?;
            self.at += (out.len() - start) as u64 / 2;
        }
        if !self.ended {
            return Ok(true);
        }
        let seen = self.seen.unwrap_or(0.0) * f64::from(self.sample_rate());
        let left = (seen.round() as u64).saturating_sub(self.at);
        let pad = if out.len() == start { left.min(PAD) } else { 0 };
        out.resize(out.len() + pad as usize * 2, 0.0);
        self.at += pad;
        Ok(left > pad)
    }
}
