//! Moving a sound between outputs (R139 to R142).

use fl_model::{
    Balance, Command, CueId, CueKind, Curve, Edit, FadeCue, Layout, Level, NewCue, OutputId, Send,
};

use crate::support::{BLOCK, Rig, Running, channel, sample};

fn into(output: OutputId, db: f32) -> Send {
    Send {
        level: Level::new(db),
        ..Send::to(output)
    }
}

fn fade(target: CueId, sends: Vec<Send>, curve: Curve) -> NewCue {
    let fade = FadeCue {
        target,
        level: None,
        sends,
        duration_ms: 1000,
        curve,
        stop_target: false,
    };
    NewCue::new("", CueKind::Fade(fade))
}

/// A sound in the first two channels, and an output in the other two.
fn rig() -> (Rig, CueId, [OutputId; 2]) {
    let mut rig = Rig::new();
    rig.backend.add_device("main", 4);
    let main = rig.show.outputs[0].id;
    let side = rig.show.add_output("Side", Layout::Stereo);
    rig.route(main, "main", &[0, 1]);
    rig.route(side, "main", &[2, 3]);
    let cue = rig.cue(80_000);
    (rig, cue, [main, side])
}

/// The gains of each channel, block by block, from frame `from` of the file.
fn gains(run: &mut Running, from: usize, blocks: usize) -> [Vec<f32>; 4] {
    let out = run.hear("main", blocks);
    [0, 1, 2, 3].map(|of| {
        let own = channel(&out, of, 4);
        let sign = if of % 2 == 0 { 1.0 } else { -1.0 };
        let gain = |(i, value): (usize, &f32)| value * sign / sample(from + i);
        own.iter().enumerate().map(gain).collect()
    })
}

fn near(value: f32, wanted: f32) -> bool {
    (value - wanted).abs() < 0.02
}

#[test]
fn r140_it_goes_from_one_output_to_the_other_and_keeps_its_strength() {
    let (mut rig, cue, [main, side]) = rig();
    let sends = vec![into(main, -100.0), into(side, 0.0)];
    rig.show.push(fade(cue, sends, Curve::EqualPower));
    let mut run = rig.start();
    run.go();
    run.hear("main", 10);
    run.go();
    let [left, _, there, right] = gains(&mut run, BLOCK * 10, 120);
    assert!(near(left[0], 1.0) && near(there[0], 0.0));
    let half = BLOCK * 50;
    assert!(
        near(left[half], 0.707) && near(there[half], 0.707),
        "{}",
        left[half]
    );
    for (own, other) in left.iter().zip(&there).take(BLOCK * 99) {
        let strength = own * own + other * other;
        assert!((strength - 1.0).abs() < 0.03, "{strength}");
    }
    // With no jump, and to its place.
    assert!(there.windows(2).all(|two| (two[1] - two[0]).abs() < 0.005));
    assert_eq!(left[BLOCK * 110], 0.0);
    assert!((there[BLOCK * 110] - 1.0).abs() < 1.0e-4);
    assert!((right[BLOCK * 110] - 1.0).abs() < 1.0e-4);
}

#[test]
fn r139_two_fades_of_different_outputs_cross() {
    let (mut rig, cue, [main, side]) = rig();
    rig.show
        .push(fade(cue, vec![into(main, -100.0)], Curve::Linear));
    rig.show
        .push(fade(cue, vec![into(side, 0.0)], Curve::Linear));
    let mut run = rig.start();
    run.go();
    run.hear("main", 10);
    run.go();
    run.hear("main", 50);
    run.go();
    let [left, _, there, _] = gains(&mut run, BLOCK * 60, 110);
    assert!(near(left[0], 0.5) && near(there[0], 0.0));
    assert!(near(left[BLOCK * 25], 0.25) && near(there[BLOCK * 25], 0.25));
    assert_eq!(left[BLOCK * 105], 0.0);
    assert!(near(there[BLOCK * 105], 1.0));
}

#[test]
fn r141_the_balance_is_heard_and_moves() {
    let (mut rig, cue, [main, _]) = rig();
    let own = rig.show.cues.len() - 1;
    let CueKind::Audio(audio) = &mut std::sync::Arc::make_mut(&mut rig.show.cues[own]).kind else {
        unreachable!()
    };
    audio.sends[0].balance = Balance::new(-1.0);
    let turned = Send {
        balance: Balance::new(1.0),
        ..Send::to(main)
    };
    rig.show.push(fade(cue, vec![turned], Curve::Linear));
    let mut run = rig.start();
    run.go();
    let [left, right, ..] = gains(&mut run, 0, 10);
    assert!(near(left[BLOCK * 5], 1.0) && right[BLOCK * 5] == 0.0);
    run.go();
    let [left, right, ..] = gains(&mut run, BLOCK * 10, 110);
    assert!(near(left[BLOCK * 50], 0.5) && near(right[BLOCK * 50], 0.5));
    assert!(left[BLOCK * 105] == 0.0 && near(right[BLOCK * 105], 1.0));
}

#[test]
fn r141_an_output_of_one_channel_has_no_balance() {
    let mut rig = Rig::new();
    rig.backend.add_device("main", 1);
    let mono = rig.show.add_output("Voice", Layout::Mono);
    rig.route(mono, "main", &[0]);
    let file = crate::support::six(rig.dir.path(), crate::support::RATE, 8000);
    rig.cue_of(file);
    let mut heard = Vec::new();
    for balance in [0.0, 1.0] {
        let mut again = Rig::new();
        again.backend.add_device("main", 1);
        again.show = rig.show.clone();
        again.patch = rig.patch.clone();
        let CueKind::Audio(audio) = &mut std::sync::Arc::make_mut(&mut again.show.cues[0]).kind
        else {
            unreachable!()
        };
        audio.sends = vec![Send {
            balance: Balance::new(balance),
            ..Send::to(mono)
        }];
        let mut run = again.start();
        run.go();
        heard.push(run.hear("main", 5)[BLOCK * 4]);
    }
    assert!(heard[0] != 0.0 && heard[0] == heard[1], "{heard:?}");
}

#[test]
fn r142_the_level_of_the_output_is_heard_at_once_and_it_goes_on() {
    let (mut rig, cue, [_, side]) = rig();
    rig.show
        .push(fade(cue, vec![into(side, 0.0)], Curve::Linear));
    let mut run = rig.start();
    run.go();
    run.hear("main", 10);
    run.go();
    run.hear("main", 50);
    let mut patch = run.director.patch().clone();
    patch.set_level(side, Level::new(-6.0206));
    run.director.set_patch(patch, run.now);
    let [_, _, there, _] = gains(&mut run, BLOCK * 60, 60);
    assert!(near(there[BLOCK * 6], 0.28), "{}", there[BLOCK * 6]);
    assert!(near(there[BLOCK * 25], 0.375));
    assert!(near(there[BLOCK * 55], 0.5));
}

#[test]
fn r142_it_goes_on_after_a_seek_and_waits_while_it_is_paused() {
    let (mut rig, cue, [_, side]) = rig();
    rig.show
        .push(fade(cue, vec![into(side, 0.0)], Curve::Linear));
    let mut run = rig.start();
    run.go();
    run.hear("main", 10);
    run.go();
    run.hear("main", 25);
    run.apply(Command::Seek { cue, secs: 5.0 });
    run.settle();
    let [_, _, there, _] = gains(&mut run, 40_000, 25);
    assert!(near(there[BLOCK * 10], 0.35), "{}", there[BLOCK * 10]);
    run.apply(Command::PauseAll);
    run.hear("main", 300);
    run.apply(Command::ResumeAll);
    run.hear("main", 10);
    let out = run.hear("main", 1);
    let ratio = out[2] / out[0];
    assert!((0.5..0.9).contains(&ratio), "{ratio}");
    let out = run.hear("main", 60);
    let last = &out[out.len() - 4..];
    assert!((last[2] / last[0] - 1.0).abs() < 0.001);
}

#[test]
fn r140_it_enters_in_another_device_from_silence() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let side = rig.show.add_output("Side", Layout::Stereo);
    rig.route(side, "other", &[0, 1]);
    let cue = rig.cue(80_000);
    rig.show
        .push(fade(cue, vec![into(side, 0.0)], Curve::Linear));
    let mut run = rig.start();
    run.go();
    assert!(run.hear("other", 10).iter().all(|sample| *sample == 0.0));
    run.go();
    let there = channel(&run.hear("other", 120), 0, 2);
    let gain = |at: usize| there[at] / sample(BLOCK * 10 + at);
    assert!(gain(BLOCK * 50) > 0.45 && gain(BLOCK * 50) < 0.55);
    assert!((gain(BLOCK * 115) - 1.0).abs() < 0.03);
    assert!(there.windows(2).all(|two| (two[1] - two[0]).abs() < 0.01));
}

#[test]
fn r142_an_edit_of_one_output_does_not_end_the_fade_of_the_cue() {
    let (mut rig, cue, [main, side]) = rig();
    let whole = FadeCue {
        target: cue,
        level: Some(Level::OFF),
        sends: Vec::new(),
        duration_ms: 1000,
        curve: Curve::Linear,
        stop_target: true,
    };
    rig.show.push(NewCue::new("", CueKind::Fade(whole)));
    let mut run = rig.start();
    run.go();
    run.hear("main", 10);
    run.go();
    run.hear("main", 30);
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    let CueKind::Audio(audio) = &mut new.kind else {
        unreachable!()
    };
    audio.sends = vec![into(main, 0.0), into(side, 0.0)];
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    let [left, _, there, _] = gains(&mut run, BLOCK * 40, 20);
    assert!(near(left[BLOCK * 10], 0.6) && near(there[BLOCK * 10], 0.6));
    run.hear("main", 60);
    assert!(run.state().voices.is_empty());
}
