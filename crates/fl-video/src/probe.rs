//! What a video file is.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use serde::Deserialize;

use crate::tools::{self, ONLY_FILES};

/// A disk that does not answer does not hold whoever asks for ever.
const WAIT: Duration = Duration::from_secs(20);

/// What is read of an answer. That of a file with hundreds of tracks is less.
const LONGEST: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct About {
    /// `None`: the file does not say.
    pub secs: Option<f64>,
    /// Images in a second, as many as are shown.
    pub rate: f64,
    pub has_sound: bool,
}

#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    streams: Vec<Stream>,
    format: Option<Format>,
}

#[derive(Deserialize)]
struct Stream {
    codec_type: Option<String>,
    avg_frame_rate: Option<String>,
    r_frame_rate: Option<String>,
    duration: Option<String>,
    disposition: Option<Disposition>,
}

#[derive(Deserialize)]
struct Disposition {
    #[serde(default)]
    attached_pic: u8,
}

#[derive(Deserialize)]
struct Format {
    duration: Option<String>,
}

/// What a file was when it was asked about.
type Stamp = (u64, Option<SystemTime>);

/// A show has fewer videos.
const KNOWN: usize = 1000;

static ANSWERS: Mutex<BTreeMap<PathBuf, (Stamp, About)>> = Mutex::new(BTreeMap::new());

/// It waits for another program the first time: only for a thread that may
/// wait.
pub fn probe(file: &Path) -> Result<About, String> {
    let of = std::fs::metadata(file).map_err(|error| format!("{}: {error}", file.display()))?;
    let stamp = (of.len(), of.modified().ok());
    let answers = || ANSWERS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((then, about)) = answers().get(file)
        && *then == stamp
    {
        return Ok(*about);
    }
    let about = ask(file)?;
    let mut answers = answers();
    if answers.len() >= KNOWN {
        answers.clear();
    }
    answers.insert(file.to_owned(), (stamp, about));
    Ok(about)
}

fn ask(file: &Path) -> Result<About, String> {
    let tools = tools::find().ok_or("ffmpeg is not installed")?;
    let mut child = tools::command(&tools.ffprobe)
        .args(ONLY_FILES)
        .args(["-of", "json", "-show_entries"])
        .arg("stream=codec_type,avg_frame_rate,r_frame_rate,duration:stream_disposition=attached_pic:format=duration")
        .arg(tools::input(file))
        .spawn()
        .map_err(|error| format!("ffprobe: {error}"))?;
    let read = |from: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut all = Vec::new();
            let read = from.map(|from| from.take(LONGEST).read_to_end(&mut all));
            read.and_then(Result::ok).map(|_| all).unwrap_or_default()
        })
    };
    let out = read(child.stdout.take().map(|out| Box::new(out) as _));
    let why = read(child.stderr.take().map(|out| Box::new(out) as _));
    let until = Instant::now() + WAIT;
    let ended = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{}: it does not answer", file.display()));
            }
        }
    };
    let (out, why) = (out.join(), why.join());
    let answer = out.ok().filter(|_| ended);
    let answer = answer.and_then(|out| serde_json::from_slice::<Answer>(&out).ok());
    let about = answer.and_then(about);
    about.ok_or_else(|| {
        let why = why.unwrap_or_default();
        let why = String::from_utf8_lossy(&why);
        let why = why.lines().next().unwrap_or("it has no picture");
        format!("{}: {why}", file.display())
    })
}

/// `None`: there is nothing to see in it.
fn about(answer: Answer) -> Option<About> {
    let is = |stream: &&Stream, kind: &str| stream.codec_type.as_deref() == Some(kind);
    let is_cover = |stream: &Stream| {
        stream
            .disposition
            .as_ref()
            .is_some_and(|d| d.attached_pic != 0)
    };
    let mut streams = answer.streams.iter();
    let picture = streams.find(|stream| is(stream, "video") && !is_cover(stream))?;
    let secs = |text: &Option<String>| {
        let secs: f64 = text.as_deref()?.parse().ok()?;
        (secs.is_finite() && secs > 0.0).then_some(secs)
    };
    let whole = answer
        .format
        .as_ref()
        .and_then(|format| secs(&format.duration));
    let rates = [&picture.avg_frame_rate, &picture.r_frame_rate];
    let rate = rates.into_iter().find_map(|text| rate(text.as_deref()?));
    Some(About {
        secs: secs(&picture.duration).or(whole),
        rate: rate.unwrap_or(25.0),
        has_sound: answer.streams.iter().any(|stream| is(&stream, "audio")),
    })
}

/// `30000/1001`, kept in what a screen shows.
fn rate(text: &str) -> Option<f64> {
    let (above, below) = text.split_once('/')?;
    let rate = above.parse::<f64>().ok()? / below.parse::<f64>().ok()?;
    (rate.is_finite() && rate > 0.0).then(|| rate.clamp(1.0, 60.0))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn of(json: &str) -> Option<About> {
        about(serde_json::from_str(json).unwrap())
    }

    #[test]
    fn what_a_file_says_is_not_always_true() {
        let good = of(
            r#"{"streams":[{"codec_type":"audio"},{"codec_type":"video","avg_frame_rate":"30000/1001","duration":"2.5"}],"format":{"duration":"3.0"}}"#,
        );
        let good = good.unwrap();
        assert!((good.rate - 29.97).abs() < 0.01 && good.has_sound);
        assert_eq!(good.secs, Some(2.5));
        let odd = r#"{"streams":[{"codec_type":"video","avg_frame_rate":"0/0","r_frame_rate":"90000/1","duration":"N/A"}],"format":{"duration":"-1"}}"#;
        let odd = of(odd).unwrap();
        assert_eq!((odd.secs, odd.rate, odd.has_sound), (None, 60.0, false));
        let none = of(r#"{"streams":[{"codec_type":"video"}]}"#).unwrap();
        assert_eq!((none.secs, none.rate), (None, 25.0));
    }

    #[test]
    fn the_cover_of_a_song_is_no_video() {
        let cover = r#"{"streams":[{"codec_type":"audio"},{"codec_type":"video","disposition":{"attached_pic":1}}]}"#;
        assert_eq!(of(cover), None);
        assert_eq!(of("{}"), None);
    }
}
