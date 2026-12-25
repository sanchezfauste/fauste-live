//! What each file of the show is: how long, or why it cannot be read. One
//! thread looks at them one by one, so that the sound always goes first.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration;

use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, unbounded};
use fl_engine::reader::{self, Said};
use fl_link::FileInfo;
use fl_model::Show;

/// How often the files that could not be read are tried again.
const RETRY: Duration = Duration::from_secs(5);

type Known = HashMap<PathBuf, Result<Said, String>>;

pub struct Files {
    wanted: Sender<HashSet<PathBuf>>,
    pub found: Receiver<(PathBuf, Result<Said, String>)>,
    known: Known,
    /// The files of the show, as they were asked for last.
    asked: HashSet<PathBuf>,
}

impl Files {
    pub fn spawn() -> std::io::Result<Self> {
        let (wanted, inbox) = unbounded();
        let (out, found) = unbounded();
        std::thread::Builder::new()
            .name("fl-files".to_owned())
            .spawn(move || look(&inbox, &out))?;
        Ok(Self {
            wanted,
            found,
            known: Known::new(),
            asked: HashSet::new(),
        })
    }

    /// The show changed: its new files are looked at.
    pub fn follow(&mut self, show: &Show) {
        let files = show.all_cues().filter_map(|cue| cue.file().cloned());
        let files: HashSet<PathBuf> = files.collect();
        if files != self.asked {
            self.known.retain(|file, _| files.contains(file));
            self.asked.clone_from(&files);
            let _ = self.wanted.send(files);
        }
    }

    /// Returns whether it could not be read before, and now it can.
    pub fn learn(&mut self, file: PathBuf, what: Result<Said, String>) -> bool {
        let good = what.is_ok();
        self.asked.contains(&file)
            && self
                .known
                .insert(file, what)
                .is_some_and(|old| old.is_err())
            && good
    }

    pub fn of(&self, show: &Show) -> Vec<FileInfo> {
        let info = |cue: &std::sync::Arc<fl_model::Cue>| {
            let what = self.known.get(cue.file()?)?;
            Some(FileInfo {
                cue: cue.id,
                secs: what.as_ref().ok().and_then(|said| said.secs),
                channels: what.as_ref().ok().and_then(|said| said.channels),
                error: what.as_ref().err().cloned(),
            })
        };
        show.all_cues().filter_map(info).collect()
    }
}

fn look(inbox: &Receiver<HashSet<PathBuf>>, out: &Sender<(PathBuf, Result<Said, String>)>) {
    let mut wanted = HashSet::new();
    let mut known = Known::new();
    loop {
        let todo = wanted.iter().find(|file| !known.contains_key(*file));
        let wait = if todo.is_some() {
            Duration::ZERO
        } else {
            RETRY
        };
        let next = todo.cloned();
        match inbox.recv_timeout(wait) {
            Ok(files) => {
                wanted = files;
                known.retain(|file, _| wanted.contains(file));
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }
        // Without anything new, those that failed may be there now.
        let again = || known.iter().filter(|(_, what)| what.is_err());
        let files: Vec<PathBuf> = match next {
            Some(file) => vec![file],
            None => again().map(|(file, _)| file.clone()).collect(),
        };
        for file in files {
            let what = reader::look(&file);
            if known.get(&file) != Some(&what) {
                known.insert(file.clone(), what.clone());
                if out.send((file, what)).is_err() {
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
        let mut files = Files::spawn().unwrap();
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
}
