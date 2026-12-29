//! Files that fail while they sound (spec §10).

use std::path::Path;

use fl_engine::reader::{Job, Readers};
use fl_model::{Command, Media, Mode};
use proptest::prelude::*;

use crate::support::{RATE, Rig, indexed_wav, sample};

fn long(file: std::path::PathBuf) -> Job {
    Job {
        file,
        channels: None,
        rate: RATE,
        from_secs: None,
        part: fl_model::Part::default(),
        repeats: false,
        head_secs: 1,
        whole_secs: 2,
        buffer_secs: 1,
    }
}

/// A named pipe that nobody writes to is a file whose disk does not answer.
#[cfg(unix)]
#[test]
fn files_that_do_not_answer_hold_no_other() {
    use std::time::{Duration, Instant};
    let dir = tempfile::tempdir().unwrap();
    let mut readers = Readers::spawn().unwrap();
    for key in 0..5 {
        let hangs = dir.path().join(format!("{key}.wav"));
        let made = std::process::Command::new("mkfifo").arg(&hangs).status();
        assert!(made.unwrap().success());
        readers.submit(key, long(hangs));
    }
    readers.submit(9, long(indexed_wav(dir.path(), "a.wav", RATE, 200)));
    let limit = Instant::now() + Duration::from_secs(5);
    let finished = loop {
        let finished = readers.finished();
        if !finished.is_empty() {
            break finished;
        }
        assert!(Instant::now() < limit, "it waits for the others");
        std::thread::sleep(Duration::from_millis(2));
    };
    assert_eq!(finished[0].0, 9);
}

#[test]
fn a_file_that_is_cut_while_it_sounds_ends_and_the_rest_goes_on() {
    let mut rig = Rig::new();
    let cut = rig.cue(RATE as usize * 6);
    let other = rig.cue(RATE as usize * 6);
    let file = rig.dir.path().join("0.wav");
    let mut run = rig.start();
    run.go();
    run.settle();
    run.go();
    run.left(100);
    // The whole of what was not read yet disappears.
    let file = std::fs::File::options().write(true).open(file).unwrap();
    file.set_len(u64::from(RATE) * 4 * 2).unwrap();
    run.left(300);
    let sounding = |run: &crate::support::Running, cue| {
        let mut voices = run.director.live().voices().iter();
        voices.any(|voice| voice.cue == cue)
    };
    assert!(!sounding(&run, cut) && sounding(&run, other));
    let heard = run.left(1);
    assert!(heard[1] - heard[0] == sample(1) - sample(0), "whole");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    /// Damage anywhere is an error or noise, and never ends the program.
    #[test]
    fn a_damaged_file_never_ends_the_program(
        damage in prop::collection::vec((0..400_usize, any::<u8>()), 1..12),
    ) {
        let dir = tempfile::tempdir().unwrap();
        let file = indexed_wav(dir.path(), "a.wav", RATE, 200);
        spoil(&file, &damage);
        let mut readers = Readers::by_hand();
        readers.submit(1, long(file));
        readers.run();
        prop_assert_eq!(readers.finished().len(), 1);
    }
}

fn spoil(file: &Path, damage: &[(usize, u8)]) {
    let mut bytes = std::fs::read(file).unwrap();
    for (at, value) in damage {
        bytes[*at] = *value;
    }
    std::fs::write(file, bytes).unwrap();
}

/// Another file in the place of the one of the cue: the same, from `skip`.
fn replace(run: &mut crate::support::Running, file: &Path, frames: usize) {
    let dir = file.parent().unwrap();
    let new = indexed_wav(dir, "new.wav", RATE, frames);
    std::fs::rename(new, file).unwrap();
    run.director.file_changed(file, run.now);
}

/// What GO plays in the end: how many frames.
fn frames_played(run: &mut crate::support::Running) -> usize {
    run.go();
    let out = run.left(60);
    out.iter().filter(|sample| **sample != 0.0).count()
}

#[test]
fn r79_in_rehearsal_a_changed_file_is_prepared_again() {
    let mut rig = Rig::new();
    rig.cue(4000);
    let file = rig.dir.path().join("0.wav");
    let mut run = rig.start();
    replace(&mut run, &file, 1600);
    run.settle();
    assert_eq!(frames_played(&mut run), 1600);
}

#[test]
fn r79_in_show_what_is_ready_stays_until_rehearsal() {
    let mut rig = Rig::new();
    let cue = rig.cue(4000);
    let file = rig.dir.path().join("0.wav");
    let mut run = rig.start();
    run.apply(Command::SetMode(Mode::Show));
    replace(&mut run, &file, 1600);
    assert_eq!(run.media(cue), Media::Ready, "it never holds a GO");
    run.settle();
    assert_eq!(frames_played(&mut run), 4000);
    run.apply(Command::SetMode(Mode::Rehearsal));
    run.settle();
    run.apply(Command::Standby(cue));
    assert_eq!(frames_played(&mut run), 1600);
}

#[test]
fn r79_what_sounds_goes_on_with_what_it_had() {
    let mut rig = Rig::new();
    rig.cue(4000);
    let file = rig.dir.path().join("0.wav");
    let mut run = rig.start();
    run.go();
    let mut out = run.left(10);
    replace(&mut run, &file, 100);
    out.extend(run.left(50));
    let whole: Vec<f32> = (0..4000).map(sample).collect();
    assert_eq!(out[..4000], whole);
}

#[test]
fn r79_a_file_that_is_gone_is_told_and_a_broken_one_comes_back_in_show() {
    let mut rig = Rig::new();
    let cue = rig.cue(4000);
    let file = rig.dir.path().join("0.wav");
    let mut run = rig.start();
    let kept = file.with_extension("kept");
    std::fs::rename(&file, &kept).unwrap();
    run.director.file_changed(&file, run.now);
    run.settle();
    assert_eq!(run.media(cue), Media::Broken);
    run.apply(Command::SetMode(Mode::Show));
    std::fs::rename(&kept, &file).unwrap();
    run.director.file_changed(&file, run.now);
    run.settle();
    assert_eq!(run.media(cue), Media::Ready);
}
