//! A cue that repeats until GO, and the one that enters after it.

use std::sync::Arc;

use fl_engine::director::{Happened, Looping};
use fl_model::{Command, CueId, CueKind, Layout, Level, Loop, OutputId, Part, Route, Show, Then};

use crate::support::{Rig, Running, channel, device_ref, frame_of};

fn change(show: &mut Show, cue: CueId, change: impl FnOnce(&mut fl_model::Cue)) {
    let index = show.position(cue).unwrap();
    change(Arc::make_mut(&mut show.cues[index]));
}

fn part(show: &mut Show, cue: CueId, part: Part) {
    change(show, cue, |cue| {
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.part = part;
        }
    });
}

/// A cue of `frames` that repeats, and then one of 4000 frames.
fn rig(frames: usize) -> (Rig, [CueId; 2]) {
    let mut rig = Rig::new();
    let cues = [rig.cue(frames), rig.cue(4000)];
    change(&mut rig.show, cues[0], |cue| cue.then = Then::AtGo);
    (rig, cues)
}

/// The frames that were heard, from the first one.
fn frames(heard: &[f32]) -> Vec<usize> {
    let sounds = heard.iter().skip_while(|value| **value == 0.0);
    sounds.map(|value| frame_of(*value)).collect()
}

/// `GO`, some time, `GO` again and what is left. All that was heard.
fn all(run: &mut Running, before: usize, after: usize) -> Vec<f32> {
    run.go();
    let mut heard = run.left(before);
    run.go();
    heard.extend(run.left(after));
    heard
}

fn expected(passes: usize, first: usize) -> Vec<usize> {
    let passes = (0..passes).flat_map(|_| (0..first).map(|frame| frame % 20_000));
    passes.chain(0..4000).collect()
}

#[test]
fn r86_the_next_cue_enters_on_the_sample_after_the_last_one() {
    // One whole in memory, one that is read as it sounds, and one whose end
    // is that of a block.
    for (first, before, passes) in [(6007, 100, 2), (20_011, 300, 2), (8000, 30, 1)] {
        let (rig, cues) = rig(first);
        let mut run = rig.start();
        let heard = all(&mut run, before, 400);
        let expected = expected(passes, first);
        let heard = frames(&heard);
        assert_eq!(heard[..expected.len()], expected, "{first}");
        assert!(run.state().voices.is_empty());
        assert_eq!(run.director.live().standby(), None);
        assert_eq!(run.state().entering, None);
        let entered =
            |record: &fl_engine::director::Record| record.what == Happened::Enters(cues[1]);
        assert!(run.director.take_records().iter().any(entered));
    }
}

#[test]
fn r82_it_repeats_its_loop_whatever_its_passes_say_and_then_what_follows_sounds() {
    let (mut rig, cues) = rig(12_000);
    let looped = Loop {
        from_ms: 500,
        to_ms: 1000,
        times: Some(1),
    };
    let new = Part {
        looped: Some(looped),
        ..Part::default()
    };
    part(&mut rig.show, cues[0], new);
    let mut run = rig.start();
    let heard = frames(&all(&mut run, 210, 200));
    let mut expected: Vec<usize> = (0..8000).collect();
    for _ in 0..3 {
        expected.extend(4000..8000);
    }
    expected.extend(8000..12_000);
    expected.extend(0..4000);
    assert_eq!(heard[..expected.len()], expected);
}

#[test]
fn r82_only_its_part_repeats() {
    let (mut rig, cues) = rig(12_000);
    let new = Part {
        from_ms: 250,
        to_ms: Some(750),
        ..Part::default()
    };
    part(&mut rig.show, cues[0], new);
    let mut run = rig.start();
    let heard = frames(&all(&mut run, 60, 100));
    let expected: Vec<usize> = (0..2).flat_map(|_| 2000..6000).chain(0..4000).collect();
    assert_eq!(heard[..expected.len()], expected);
}

#[test]
fn r84_another_go_brings_it_in_at_once_and_the_first_one_fades() {
    let (rig, cues) = rig(80_000);
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.go();
    run.left(20);
    assert_eq!(run.state().entering.unwrap().cue, cues[1]);
    assert_eq!(run.state().voices[0].looping, Looping::Leaving);
    run.go();
    let heard = run.left(1);
    // Both sound: the first sample is that of the new one over the other.
    assert!(heard[1] > 3000.0 / 32_768.0, "the first one goes on");
    let left = run.left(40);
    assert_eq!(frame_of(left[39 * 80]), 40 * 80, "only the new one");
    let voices = run.state().voices;
    assert_eq!(voices.len(), 1);
    assert_eq!(voices[0].cue, cues[1]);
}

#[test]
fn r85_moving_the_standby_leaves_silence_at_the_end() {
    let (rig, cues) = rig(8000);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.apply(Command::StandbyPrevious);
    let heard = run.left(150);
    assert_eq!(frames(&heard)[..100], (800..900).collect::<Vec<_>>());
    assert!(heard[90 * 80..].iter().all(|sample| *sample == 0.0));
    assert_eq!(run.director.live().standby(), Some(cues[0]));
}

#[test]
fn r85_a_panic_is_silence_also_for_what_was_going_to_enter() {
    let (rig, _) = rig(8000);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.apply(Command::Panic);
    run.left(1);
    assert!(run.left(200).iter().all(|sample| *sample == 0.0));
}

#[test]
fn r86_in_another_device_it_enters_as_soon_as_it_is_known() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let first = rig.cue(8000);
    change(&mut rig.show, first, |cue| cue.then = Then::AtGo);
    let main = rig.show.outputs[0].id;
    let other = rig.show.add_output("Other", Layout::Stereo);
    rig.route(main, "main", &[0, 1]);
    rig.route(other, "other", &[0, 1]);
    rig.cue_into(4000, &[other]);
    let mut run = rig.start();
    run.go();
    run.hear("other", 10);
    run.go();
    let heard = channel(&run.hear("other", 200), 0, 2);
    let start = heard.iter().position(|sample| *sample != 0.0).unwrap();
    assert!((90 * 80..95 * 80).contains(&start), "{start}");
    assert_eq!(frames(&heard)[..4000], (0..4000).collect::<Vec<_>>());
}

#[test]
fn r86_its_output_changes_while_it_waits() {
    let (mut rig, cues) = rig(8000);
    rig.backend.add_device("other", 2);
    let main: OutputId = rig.show.outputs[0].id;
    rig.route(main, "main", &[0, 1]);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    let mut patch = run.director.patch().clone();
    patch.set(
        main,
        Some(Route {
            device: device_ref("other"),
            channels: vec![0, 1],
        }),
    );
    run.director.set_patch(patch, run.now);
    let heard = channel(&run.hear("other", 200), 0, 2);
    // It enters once, from its start.
    let starts = heard.windows(2).filter(|w| w[0] == 0.0 && w[1] != 0.0);
    assert!(starts.count() <= 2);
    assert_eq!(run.director.live().standby(), None);
    let tail: Vec<f32> = heard
        .iter()
        .rev()
        .skip_while(|s| **s == 0.0)
        .copied()
        .collect();
    let last: Vec<usize> = tail.iter().take(4000).rev().map(|s| frame_of(*s)).collect();
    assert_eq!(last, (0..4000).collect::<Vec<_>>());
    assert_eq!(cues.len(), 2);
}

#[test]
fn r86_its_level_is_that_of_the_moment() {
    let (rig, cues) = rig(8000);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.left(5);
    let mut cue = run.director.live().show().cue(cues[1]).unwrap().clone();
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.level = Level::OFF;
    }
    run.apply(Command::Edit(fl_model::Edit::UpdateCue(cue)));
    let heard = run.left(150);
    assert!(heard[86 * 80..].iter().all(|sample| *sample == 0.0));
    assert_eq!(run.director.live().standby(), None, "it was fired");
}

#[test]
fn r40_a_move_in_the_last_pass_does_not_bring_the_loop_back() {
    let (rig, cues) = rig(8000);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.apply(Command::Seek {
        cue: cues[0],
        secs: 0.5,
    });
    run.settle();
    run.left(70);
    assert_eq!(run.director.live().standby(), None);
    assert_eq!(run.state().voices[0].cue, cues[1]);
}
