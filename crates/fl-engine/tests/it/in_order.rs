//! Groups that fire their cues one after another.

use fl_model::{Command, CueId, CueKind, Edit, GroupCue, InOrder, NewCue};

use crate::support::{BLOCK, Rig, Running, sample};

fn playlist(rig: Rig, cues: Vec<CueId>, crossfade_ms: u32, times: u32) -> (Running, CueId) {
    let mut run = rig.start();
    let order = Some(InOrder {
        crossfade_ms,
        times,
    });
    let group = CueKind::Group(GroupCue { cues, order });
    run.apply(Command::Edit(Edit::AddCue {
        index: 0,
        cue: NewCue::new("list", group),
    }));
    let group = run.director.live().show().cues[0].id;
    run.apply(Command::Standby(group));
    run.settle();
    (run, group)
}

#[test]
fn r97_they_sound_one_after_another() {
    let mut rig = Rig::new();
    rig.config.preload.memory_mb = 0;
    let cues = (0..4).map(|_| rig.cue(BLOCK * 5)).collect();
    let (mut run, _) = playlist(rig, cues, 0, 2);
    run.go();
    let out = run.left(80);
    // The first sample of each file.
    let starts = out.iter().filter(|value| **value == sample(0)).count();
    assert_eq!(starts, 8);
    assert_eq!(run.state().going, []);
}

#[test]
fn r98_they_cross_and_their_power_stays() {
    let mut rig = Rig::new();
    let cues: Vec<CueId> = [8000, 8000].map(|frames| rig.cue(frames)).into();
    let second = cues[1];
    let (mut run, group) = playlist(rig, cues, 200, 1);
    run.go();
    // One second each, and 200 ms of both.
    run.left(79);
    assert_eq!(run.state().voices.len(), 1);
    run.left(3);
    let state = run.state();
    assert_eq!(state.voices.len(), 2);
    assert_eq!(
        (state.going[0].group, state.going[0].cue),
        (group, Some(second))
    );
    run.left(8);
    let both = run.left(1);
    assert!(both.iter().all(|value| *value > 0.0));
    run.left(12);
    assert_eq!(run.state().voices.len(), 1);
    // At its own level, where it has to be.
    let now = run.left(1);
    let first = crate::support::frame_of(now[0]);
    assert_eq!(now[1], sample(first + 1));
    assert!((1700..2100).contains(&first), "{first}");
    run.left(80);
    assert!(run.state().voices.is_empty() && run.state().going.is_empty());
}

#[test]
fn r98_a_short_cue_makes_the_crossfade_shorter() {
    let mut rig = Rig::new();
    let cues = [8000, 800].map(|frames| rig.cue(frames)).into();
    let (mut run, _) = playlist(rig, cues, 5000, 1);
    run.go();
    // Half of 100 ms, and not five seconds.
    run.left(93);
    assert_eq!(run.state().voices.len(), 1);
    run.left(3);
    assert_eq!(run.state().voices.len(), 2);
}

#[test]
fn r100_the_next_one_when_the_operator_says() {
    let mut rig = Rig::new();
    let cues = [16_000, 16_000].map(|frames| rig.cue(frames)).into();
    let (mut run, group) = playlist(rig, cues, 0, 1);
    run.go();
    run.left(20);
    run.apply(Command::NextIn(group));
    assert_eq!(run.state().going[0].place, 2);
    run.left(40);
    assert_eq!(run.state().voices.len(), 1);
    run.apply(Command::StopCue(group));
    assert!(run.state().going.is_empty());
}
