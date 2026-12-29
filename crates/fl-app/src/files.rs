//! What each file of the show is: how long, or why it cannot be read, and
//! whether another program changed it (R78). One thread looks at them one by
//! one, so that the sound always goes first.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, unbounded};
use fl_engine::reader::{self, Said};
use fl_link::{FileInfo, Stamp};
use fl_model::Show;

/// How often the files are looked at again.
const AGAIN: Duration = Duration::from_secs(5);

/// What is known of a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub what: Result<Said, String>,
    /// As it was just before it was read. `None`: it was not there.
    stamp: Option<Stamp>,
}

type Known = HashMap<PathBuf, Found>;

pub struct Files {
    wanted: Sender<HashSet<PathBuf>>,
    pub found: Receiver<(PathBuf, Found)>,
    known: Known,
    /// The files of the show, as they were asked for last.
    asked: HashSet<PathBuf>,
}

impl Files {
    pub fn spawn() -> std::io::Result<Self> {
        Self::spawn_with(AGAIN)
    }

    fn spawn_with(again: Duration) -> std::io::Result<Self> {
        let (wanted, inbox) = unbounded();
        let (out, found) = unbounded();
        std::thread::Builder::new()
            .name("fl-files".to_owned())
            .spawn(move || look(&inbox, &out, again))?;
        Ok(Self {
            wanted,
            found,
            known: Known::new(),
            asked: HashSet::new(),
        })
    }

    /// The show changed: its new files are looked at.
    pub fn follow(&mut self, show: &Show) {
        let files = show.all_cues().filter_map(|cue| cue.source().cloned());
        let files: HashSet<PathBuf> = files.collect();
        if files != self.asked {
            self.known.retain(|file, _| files.contains(file));
            self.asked.clone_from(&files);
            let _ = self.wanted.send(files);
        }
    }

    /// Returns whether it is not as it was, so its cues are prepared again.
    pub fn learn(&mut self, file: PathBuf, found: Found) -> bool {
        self.asked.contains(&file)
            && self
                .known
                .insert(file, found.clone())
                .is_some_and(|old| old != found)
    }

    pub fn of(&self, show: &Show) -> Vec<FileInfo> {
        let info = |cue: &std::sync::Arc<fl_model::Cue>| {
            let Found { what, stamp } = self.known.get(cue.source()?)?;
            Some(FileInfo {
                cue: cue.id,
                secs: what.as_ref().ok().and_then(|said| said.secs),
                channels: what.as_ref().ok().and_then(|said| said.channels),
                error: what.as_ref().err().cloned(),
                stamp: *stamp,
            })
        };
        show.all_cues().filter_map(info).collect()
    }
}

fn stamp(file: &Path) -> Option<Stamp> {
    let about = std::fs::metadata(file).ok()?;
    let changed = about.modified().ok();
    let changed = changed.and_then(|at| at.duration_since(UNIX_EPOCH).ok());
    Some(Stamp {
        bytes: about.len(),
        changed: changed.map_or(0, |at| u64::try_from(at.as_nanos()).unwrap_or(0)),
    })
}

/// A picture only has to be there: whoever shows it says if it is damaged.
fn look_at(file: &Path) -> Result<Said, String> {
    if !fl_video::is_picture(file) {
        return reader::look(file);
    }
    let opened = std::fs::File::open(file);
    opened.map_err(|error| format!("{}: {error}", file.display()))?;
    Ok(Said {
        secs: None,
        channels: None,
    })
}

/// The files to read again. `changing`: those that are changing, as they were
/// at the last look.
fn due(known: &Known, changing: &mut HashMap<PathBuf, Option<Stamp>>) -> Vec<PathBuf> {
    let is_due = |(file, found): (&PathBuf, &Found)| {
        let now = stamp(file);
        if now == found.stamp {
            changing.remove(file);
            // It may fail for another reason than what it is.
            return found.what.is_err().then(|| file.clone());
        }
        // Not while somebody writes it: two looks must agree.
        let settled = changing.insert(file.clone(), now) == Some(now);
        settled.then(|| file.clone())
    };
    known.iter().filter_map(is_due).collect()
}

fn look(inbox: &Receiver<HashSet<PathBuf>>, out: &Sender<(PathBuf, Found)>, again: Duration) {
    let mut wanted = HashSet::new();
    let mut known = Known::new();
    let mut changing = HashMap::new();
    loop {
        let todo = wanted.iter().find(|file| !known.contains_key(*file));
        let wait = if todo.is_some() {
            Duration::ZERO
        } else {
            again
        };
        let next = todo.cloned();
        match inbox.recv_timeout(wait) {
            Ok(files) => {
                wanted = files;
                known.retain(|file, _| wanted.contains(file));
                changing.retain(|file, _| wanted.contains(file));
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        // Without anything new, those that failed may be there now, and
        // others may have changed.
        let files: Vec<PathBuf> = match next {
            Some(file) => vec![file],
            None => due(&known, &mut changing),
        };
        for file in files {
            changing.remove(&file);
            // Before it is read: a change meanwhile is seen at the next look.
            let stamp = stamp(&file);
            let what = look_at(&file);
            let found = Found { what, stamp };
            if known.get(&file) != Some(&found) {
                known.insert(file.clone(), found.clone());
                if out.send((file, found)).is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use fl_model::{AudioCue, CueKind, NewCue};

    use super::*;

    #[test]
    fn a_file_that_appears_is_known() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        let mut show = Show::new("");
        let audio = AudioCue::new(path.clone(), &show);
        let cue = show.push(NewCue::new("", CueKind::Audio(audio)));
        let mut files = Files::spawn_with(Duration::from_millis(100)).unwrap();
        files.follow(&show);
        assert_eq!(files.of(&show), vec![], "nothing is known yet");
        let mut learn = || {
            let (file, what) = files.found.recv_timeout(Duration::from_secs(20)).unwrap();
            files.learn(file, what);
            files.of(&show)
        };
        let missing = learn();
        assert!(missing.len() == 1 && missing.iter().all(|f| f.error.is_some() && f.cue == cue));
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        // Whole at once, as a copy that has ended.
        let other = dir.path().join("b");
        let mut writer = hound::WavWriter::create(&other, spec).unwrap();
        (0..4000).for_each(|_| writer.write_sample(0_i16).unwrap());
        writer.finalize().unwrap();
        std::fs::rename(other, path).unwrap();
        let found = learn();
        assert!(
            found
                .iter()
                .all(|f| f.secs == Some(0.5) && f.channels == Some(1) && f.error.is_none()),
            "{found:?}"
        );
    }

    fn wav(path: &Path, frames: usize) {
        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut writer = hound::WavWriter::create(path, spec).unwrap();
        (0..frames).for_each(|_| writer.write_sample(0_i16).unwrap());
        writer.finalize().unwrap();
    }

    #[test]
    fn r78_a_file_that_is_being_written_is_not_read_half_way() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        wav(&path, 4000);
        let found = Found {
            what: reader::look(&path),
            stamp: stamp(&path),
        };
        let known = Known::from([(path.clone(), found)]);
        let mut changing = HashMap::new();
        let none: [PathBuf; 0] = [];
        assert_eq!(due(&known, &mut changing), none, "it did not change");
        for frames in [4100, 4200, 4300] {
            wav(&path, frames);
            assert_eq!(due(&known, &mut changing), none, "it is being written");
        }
        assert_eq!(due(&known, &mut changing), [path], "two looks agree");
    }

    #[test]
    fn r78_a_changed_file_is_taken_once_it_stops_changing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.wav");
        wav(&path, 4000);
        let mut show = Show::new("");
        let audio = AudioCue::new(path.clone(), &show);
        show.push(NewCue::new("", CueKind::Audio(audio)));
        let mut files = Files::spawn_with(Duration::from_millis(100)).unwrap();
        files.follow(&show);
        let wait = Duration::from_secs(20);
        let (file, found) = files.found.recv_timeout(wait).unwrap();
        assert!(!files.learn(file, found), "the first time it is new");
        let before = files.of(&show);
        // Nobody touches it: nothing is said.
        assert!(
            files
                .found
                .recv_timeout(Duration::from_millis(400))
                .is_err()
        );
        // Whole at once: a busy computer may stop who writes for longer than
        // two looks.
        let other = dir.path().join("b.wav");
        wav(&other, 6900);
        std::fs::rename(&other, &path).unwrap();
        let (file, found) = files.found.recv_timeout(wait).unwrap();
        assert!(files.learn(file, found));
        let after = files.of(&show);
        let secs = |all: &[FileInfo]| all.iter().map(|f| f.secs).collect::<Vec<_>>();
        assert_eq!(secs(&after), [Some(6900.0 / 8000.0)]);
        let stamps = |all: &[FileInfo]| all.iter().map(|f| f.stamp).collect::<Vec<_>>();
        assert_ne!(stamps(&before), stamps(&after));
        // And it goes away.
        std::fs::remove_file(&path).unwrap();
        let (file, found) = files.found.recv_timeout(wait).unwrap();
        assert!(found.what.is_err());
        assert!(files.learn(file, found));
    }
}
