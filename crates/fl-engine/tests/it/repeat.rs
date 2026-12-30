//! A cue that is heard once more (R160).

use fl_model::{Command, CueId, Curve, FadeCue, Level, NewCue};

use crate::support::{BLOCK, RATE, Rig, Running, channel, device_ref, sample};

const SECOND: usize = RATE as usize;

fn repeat(run: &mut Running, cue: CueId, on: bool) {
    run.apply(Command::Repeat { cue, on });
}

fn is_marked(run: &Running) -> bool {
    run.state().voices.iter().any(|voice| voice.repeats)
}

/// It plays a file of `frames` twice and then nothing.
fn is_heard_twice(out: &[f32], frames: usize) {
    for (at, heard) in out.iter().enumerate().take(frames * 2) {
        assert_eq!(*heard, sample(at % frames), "{at}");
    }
    assert!(out[frames * 2..].iter().all(|s| *s == 0.0));
}

#[test]
fn r160_it_begins_again_on_the_next_sample_and_only_once() {
    // One that is whole in memory, and one that is read meanwhile.
    for frames in [SECOND / 2 + 13, SECOND * 4 + 13] {
        let mut rig = Rig::new();
        let cue = rig.cue(frames);
        let mut run = rig.start();
        run.go();
        let mut out = run.left(20);
        repeat(&mut run, cue, true);
        assert!(is_marked(&run));
        out.extend(run.left(frames / BLOCK));
        assert!(!is_marked(&run), "it is not marked any more");
        let position = run.state().voices[0].position_secs;
        let expected = (out.len() - frames) as f64 / f64::from(RATE);
        assert!((position - expected).abs() < 0.001, "{position}");
        out.extend(run.left(frames / BLOCK + 10));
        is_heard_twice(&out, frames);
        assert!(run.director.live().voices().is_empty());
        assert_eq!(run.state().starved, 0);
    }
}

#[test]
fn r160_it_is_taken_back_and_asked_for_again() {
    let frames = SECOND * 3;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    let mut out = run.left(20);
    repeat(&mut run, cue, true);
    out.extend(run.left(20));
    repeat(&mut run, cue, false);
    out.extend(run.left(20));
    repeat(&mut run, cue, true);
    // The second time is marked in its turn, and taken back.
    out.extend(run.left(frames / BLOCK));
    repeat(&mut run, cue, true);
    out.extend(run.left(20));
    repeat(&mut run, cue, false);
    out.extend(run.left(frames / BLOCK));
    is_heard_twice(&out, frames);
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn r160_as_many_times_as_it_is_asked_for() {
    let frames = SECOND + 7;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    let mut out = Vec::new();
    for _ in 0..3 {
        out.extend(run.left(10));
        repeat(&mut run, cue, true);
        out.extend(run.left(frames / BLOCK));
    }
    out.extend(run.left(frames / BLOCK));
    for (at, heard) in out.iter().enumerate().take(frames * 4) {
        assert_eq!(*heard, sample(at % frames), "{at}");
    }
}

#[test]
fn r160_a_press_at_the_very_end_is_in_time() {
    let frames = SECOND * 2;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    run.left(frames / BLOCK - 1);
    repeat(&mut run, cue, true);
    // Its last block is heard before anything can be read.
    let out = channel(&run.device("main").render(BLOCK * 3).unwrap(), 0, 2);
    assert_eq!(out[0], sample(frames - BLOCK));
    let out = run.left(frames / BLOCK / 2);
    let heard = out.iter().filter(|s| **s != 0.0).count();
    assert!(heard > frames / 2 - BLOCK * 5, "{heard}");
    assert!(!is_marked(&run));
    let position = run.state().voices[0].position_secs;
    assert!(position < 1.01, "{position}");
}

#[test]
fn r160_it_keeps_its_level() {
    let frames = SECOND * 2;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let lower = FadeCue {
        target: cue,
        level: Some(Level::new(-20.0)),
        duration_ms: 100,
        curve: Curve::Linear,
        sends: Vec::new(),
        stop_target: false,
    };
    rig.show
        .push(NewCue::new("", fl_model::CueKind::Fade(lower)));
    let mut run = rig.start();
    run.go();
    let mut out = run.left(10);
    run.go();
    repeat(&mut run, cue, true);
    out.extend(run.left(frames / BLOCK + 20));
    let at = frames + 100;
    assert!((out[at] - sample(100) * 0.1).abs() < 0.0001, "{}", out[at]);
}

#[test]
fn r160_it_is_still_marked_after_a_move() {
    let frames = SECOND * 4;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    run.left(20);
    repeat(&mut run, cue, true);
    run.left(5);
    run.apply(Command::Seek { cue, secs: 3.0 });
    run.settle();
    assert!(is_marked(&run));
    let out = run.left(SECOND * 3 / 2 / BLOCK);
    assert!(!is_marked(&run));
    let end = out.iter().position(|s| *s == sample(frames - 1)).unwrap();
    assert_eq!(out[end + 1], sample(0));
}

#[test]
fn r160_also_in_the_device_where_it_was_taken() {
    let frames = SECOND * 4;
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let main = rig.show.outputs[0].id;
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    run.left(20);
    repeat(&mut run, cue, true);
    run.left(20);
    let mut patch = fl_model::Patch::default();
    let route = fl_model::Route {
        device: device_ref("other"),
        channels: vec![0, 1],
    };
    patch.set(main, Some(route));
    run.director.set_patch(patch, run.now);
    run.settle();
    let out = channel(&run.hear("other", SECOND * 5 / BLOCK), 0, 2);
    let seam = [sample(frames - 1), sample(0)];
    assert!(out.windows(2).any(|pair| *pair == seam));
    assert!(!is_marked(&run));
}

#[test]
fn r160_what_is_stopped_does_not_come_back() {
    let frames = SECOND * 2;
    for command in [Command::Panic, Command::FadeStopAll] {
        let mut rig = Rig::new();
        rig.config.stop.fade_ms = 500;
        let cue = rig.cue(frames);
        let mut run = rig.start();
        run.go();
        run.left(SECOND * 9 / 5 / BLOCK);
        repeat(&mut run, cue, true);
        run.left(2);
        run.apply(command);
        run.left(SECOND / BLOCK);
        assert!(run.director.live().voices().is_empty());
        let out = run.left(SECOND / BLOCK);
        assert!(out.iter().all(|s| *s == 0.0));
    }
}
