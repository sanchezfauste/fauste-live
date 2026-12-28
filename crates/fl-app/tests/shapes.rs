//! The analysis of the files (spec §4.19), with its thread and its disk.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use fl_app::shapes::{Found, Loud, Measure, Shape, Shapes, Subject, Wanted, measure};
use fl_model::{AnalysisConfig, Channels, CueId};

const LONG: Duration = Duration::from_secs(20);
const SHORT: Duration = Duration::from_millis(300);
const RATE: u32 = 8000;

/// A second of silence, `secs` of a square of half the full scale at the
/// left, and another second of silence.
fn file(folder: &Path, name: &str, secs: u32) -> Subject {
    file_of(2, folder, name, secs)
}

fn file_of(channels: u16, folder: &Path, name: &str, secs: u32) -> Subject {
    let spec = hound::WavSpec {
        channels,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let path = folder.join(name);
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for frame in 0..RATE * (secs + 2) {
        let sounds = (RATE..RATE * (secs + 1)).contains(&frame);
        let sample = match (sounds, frame % 16 < 8) {
            (false, _) => 0,
            (true, true) => 16_384,
            (true, false) => -16_384_i16,
        };
        writer.write_sample(sample).unwrap();
        for _ in 1..channels {
            writer.write_sample(0_i16).unwrap();
        }
    }
    writer.finalize().unwrap();
    whole(path)
}

fn whole(file: PathBuf) -> Subject {
    Subject {
        file,
        channels: None,
        stamp: None,
    }
}

fn spawn(folder: &Path) -> Shapes {
    Shapes::spawn(folder.join("analysis"), || {}).unwrap()
}

fn rest(subjects: &[&Subject]) -> Wanted {
    Wanted {
        rest: subjects.iter().map(|subject| (*subject).clone()).collect(),
        ..Wanted::default()
    }
}

fn next(shapes: &Shapes) -> Found {
    shapes.found.recv_timeout(LONG).unwrap()
}

fn shape(shapes: &Shapes, of: &Subject) -> Arc<Shape> {
    let (subject, shape) = next(shapes);
    assert_eq!(&subject, of);
    shape.unwrap()
}

#[test]
fn r71_a_file_has_its_shape_and_where_it_sounds() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", 2);
    let shapes = spawn(dir.path());
    shapes.want(rest(&[&a]));
    let shape = shape(&shapes, &a);
    assert_eq!((shape.secs, shape.per_sec), (4.0, 200.0));
    assert_eq!(shape.between(0.0, 0.9), [0, 0, 0]);
    // One side of the two sounds.
    assert_eq!(shape.between(1.5, 2.0), [-64, 64, 45]);
    assert_eq!(shape.between(9.0, 10.0), [0, 0, 0]);
    // With the margin.
    assert_eq!(shape.sounds, Some((980, 3020)));
}

#[test]
fn r71_it_is_kept_on_disk_and_another_channel_is_another_shape() {
    let dir = tempfile::tempdir().unwrap();
    let of = |channel| {
        Some(Channels {
            left: vec![channel],
            right: vec![channel],
        })
    };
    let a = Subject {
        channels: of(0),
        ..file_of(4, dir.path(), "a.wav", 1)
    };
    let right = Subject {
        channels: of(3),
        ..a.clone()
    };
    let shapes = spawn(dir.path());
    shapes.want(rest(&[&a, &right]));
    let first = shape(&shapes, &a);
    assert_ne!(first.between(0.0, 3.0), [0, 0, 0]);
    assert_eq!(shape(&shapes, &right).between(0.0, 3.0), [0, 0, 0]);
    drop(shapes);
    let kept = || std::fs::read_dir(dir.path().join("analysis")).unwrap();
    // The envelope and the loudness of each one.
    assert_eq!(kept().count(), 4);
    // Another run does not read the files: with `waits` it could not.
    let shapes = spawn(dir.path());
    let waits = true;
    shapes.want(Wanted {
        waits,
        ..rest(&[&a])
    });
    assert_eq!(shape(&shapes, &a), first);
}

#[test]
fn r72_a_reading_waits_and_then_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", 1);
    let shapes = spawn(dir.path());
    let waits = true;
    shapes.want(Wanted {
        waits,
        ..rest(&[&a])
    });
    assert!(shapes.found.recv_timeout(SHORT).is_err());
    shapes.want(rest(&[&a]));
    shape(&shapes, &a);
}

#[test]
fn what_goes_first_does_and_what_is_not_wanted_stops() {
    let dir = tempfile::tempdir().unwrap();
    let [a, b, c] = ["a.wav", "b.wav", "c.wav"].map(|name| file(dir.path(), name, 1));
    let shapes = spawn(dir.path());
    let waits = true;
    // It holds the first one half way.
    shapes.want(Wanted {
        waits,
        ..rest(&[&a, &b, &c])
    });
    assert!(shapes.found.recv_timeout(SHORT).is_err());
    shapes.want(Wanted {
        first: Some(c.clone()),
        ..rest(&[&b, &c])
    });
    shape(&shapes, &c);
    shape(&shapes, &b);
    assert!(shapes.found.recv_timeout(SHORT).is_err(), "nothing twice");
}

#[test]
fn a_file_that_cannot_be_read_says_so_once() {
    let dir = tempfile::tempdir().unwrap();
    let none = whole(dir.path().join("none.wav"));
    let a = file(dir.path(), "a.wav", 1);
    let shapes = spawn(dir.path());
    shapes.want(rest(&[&none, &a]));
    let (subject, error) = next(&shapes);
    assert!(subject == none && error.is_err());
    shape(&shapes, &a);
    assert!(shapes.found.recv_timeout(SHORT).is_err());
}

#[test]
fn another_threshold_looks_again_without_reading() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", 1);
    let shapes = spawn(dir.path());
    shapes.want(rest(&[&a]));
    shape(&shapes, &a);
    let config = AnalysisConfig {
        margin_ms: 500,
        ..AnalysisConfig::default()
    };
    shapes.want(Wanted {
        config,
        waits: true,
        ..rest(&[&a])
    });
    assert_eq!(shape(&shapes, &a).sounds, Some((500, 2500)));
}

#[test]
fn it_ends_while_it_reads() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", 1);
    let shapes = spawn(dir.path());
    let waits = true;
    shapes.want(Wanted {
        waits,
        ..rest(&[&a])
    });
    assert!(shapes.found.recv_timeout(SHORT).is_err());
    // Its thread owns the way to tell, and leaves it when it ends.
    let found = shapes.found.clone();
    drop(shapes);
    let end = found.recv_timeout(LONG);
    assert!(end.is_err_and(|error| error.is_disconnected()));
}

fn measured(folder: &Path, subject: &Subject, from_ms: u32, to_ms: Option<u32>) -> Loud {
    let what = Measure {
        cue: CueId(1),
        subject: subject.clone(),
        from_ms,
        to_ms,
    };
    let found = measure(folder.join("analysis"), &what, &|| true);
    found.unwrap().unwrap()
}

#[test]
fn r74_what_the_cue_plays_is_measured_and_no_more() {
    let dir = tempfile::tempdir().unwrap();
    // The square sounds from 1 to 4 s.
    let a = file(dir.path(), "a.wav", 3);
    let part = measured(dir.path(), &a, 1000, Some(4000)).unwrap();
    assert!((part.1 + 6.0).abs() < 2.5, "its true peak: {part:?}");
    // The gate leaves out the silence.
    let whole = measured(dir.path(), &a, 0, None).unwrap();
    assert!((whole.0 - part.0).abs() < 1.0, "{whole:?} {part:?}");
    assert_eq!(measured(dir.path(), &a, 0, Some(900)), None, "silence");
    assert_eq!(measured(dir.path(), &a, 2000, Some(2200)), None, "short");
}

#[test]
fn r74_the_analysis_leaves_the_loudness_of_a_whole_file() {
    let dir = tempfile::tempdir().unwrap();
    let a = file(dir.path(), "a.wav", 3);
    let direct = measured(&dir.path().join("other"), &a, 0, None);
    let shapes = spawn(dir.path());
    shapes.want(rest(&[&a]));
    shape(&shapes, &a);
    let what = Measure {
        cue: CueId(1),
        subject: a,
        from_ms: 0,
        to_ms: None,
    };
    // It is not read again: it would stop at once.
    let kept = measure(dir.path().join("analysis"), &what, &|| false);
    assert_eq!(kept, Ok(Some(direct)));
}
