//! The level of an output and the tone that tries it (R76, R77).

use fl_engine::director::EngineNotice;
use fl_model::{Command, Edit, Layout, Level, Mode, Notice, OutputId, Strip};

use crate::support::{BLOCK, RATE, Rig, Running, channel, device_ref, sample};

/// What the tone lasts here, in blocks.
const TONE: usize = 10;

fn rig() -> (Rig, OutputId) {
    let mut rig = Rig::new();
    rig.config.output.tone_ms = 100;
    let output = rig.show.outputs[0].id;
    (rig, output)
}

fn tone(run: &mut Running, output: OutputId) {
    run.director.tone(Some(output));
    run.notices.extend(run.director.take_notices());
}

fn peak(out: &[f32]) -> f32 {
    out.iter().copied().map(f32::abs).fold(0.0, f32::max)
}

/// The left and the right of `main`.
fn sides(run: &mut Running, blocks: usize) -> [f32; 2] {
    let out = run.hear("main", blocks);
    [peak(&channel(&out, 0, 2)), peak(&channel(&out, 1, 2))]
}

fn set_level(run: &mut Running, output: OutputId, db: f32) {
    let mut patch = run.director.patch().clone();
    patch.set_level(output, Level::new(db));
    run.director.set_patch(patch, run.now);
}

#[test]
fn r76_the_level_of_an_output_is_over_that_of_its_cues() {
    let (mut rig, output) = rig();
    rig.cue(RATE as usize * 3);
    rig.patch.set_level(output, Level::new(-20.0));
    let mut run = rig.start();
    run.go();
    let out = run.left(3);
    let wanted = sample(BLOCK * 2) * 0.1;
    assert!((out[BLOCK * 2] - wanted).abs() < 1.0e-6);
    // It changes with a ramp, without another voice.
    set_level(&mut run, output, 0.0);
    let out = run.left(3);
    let gains: Vec<f32> = (0..BLOCK * 3)
        .map(|i| out[i] / sample(BLOCK * 3 + i))
        .collect();
    assert!((gains[BLOCK * 3 - 1] - 1.0).abs() < 1.0e-3, "it arrives");
    let step = gains.windows(2).map(|two| (two[1] - two[0]).abs());
    assert!(step.fold(0.0, f32::max) < 0.05, "with no jump");
    assert_eq!(run.state().voices.len(), 1);
}

#[test]
fn r162_mute_is_silence_with_no_jump_and_comes_back() {
    let (mut rig, output) = rig();
    rig.cue(RATE as usize * 3);
    let mut run = rig.start();
    run.go();
    run.left(3);
    for (change, end) in [(Strip::Muted(true), 0.0), (Strip::TurnMute, 1.0)] {
        run.director.set_strip(output, change, run.now);
        let out = run.left(6);
        let last = out[BLOCK * 6 - 64..]
            .iter()
            .fold(0.0, |a: f32, b| a.max(b.abs()));
        assert_eq!(last > 0.01, end > 0.0, "{change:?}");
        let step = out.windows(2).map(|two| (two[1] - two[0]).abs());
        assert!(step.fold(0.0, f32::max) < 0.1, "with no jump");
    }
    assert_eq!(run.director.patch().level(output), Level::UNITY);
}

#[test]
fn r164_a_controller_moves_nothing_until_it_passes_by_the_level() {
    let (mut rig, output) = rig();
    rig.patch.set_level(output, Level::new(-20.0));
    let mut run = rig.start();
    let mut to = |at| {
        run.director.set_strip(output, Strip::Travel(at), run.now);
        run.director.patch().level(output).db()
    };
    assert_eq!(to(0.9), -20.0);
    assert_eq!(to(0.8), -20.0);
    assert!(to(0.05) < -40.0);
    assert!(to(0.8) > 0.0);
}

#[test]
fn r76_silence_is_silence_and_the_other_outputs_stay() {
    let (mut rig, first) = rig();
    let second = rig.show.add_output("Effects", Layout::Stereo);
    rig.backend.add_device("usb", 2);
    rig.route(second, "usb", &[0, 1]);
    rig.cue_into(RATE as usize * 3, &[first, second]);
    rig.patch.set_level(first, Level::OFF);
    let mut run = rig.start();
    run.go();
    assert!(run.hear("main", 1).iter().all(|s| *s == 0.0));
    assert!(peak(&run.hear("usb", 1)) > 0.0);
}

#[test]
fn r77_the_tone_goes_to_the_left_and_then_to_the_right() {
    let (rig, output) = rig();
    let mut run = rig.start();
    tone(&mut run, output);
    assert_eq!(run.state().tone, Some(output));
    let wanted = 10.0_f32.powf(-18.0 / 20.0);
    let [left, right] = sides(&mut run, TONE);
    assert!((left - wanted).abs() < 0.01, "{left}");
    assert_eq!(right, 0.0);
    let [left, right] = sides(&mut run, TONE);
    assert_eq!(left, 0.0);
    assert!((right - wanted).abs() < 0.01, "{right}");
    run.hear("main", 2);
    assert_eq!(run.state().tone, None);
    assert!(!run.director.is_busy());
    // It is no cue.
    assert!(run.state().voices.is_empty());
    assert!(run.director.take_records().is_empty());
}

#[test]
fn r77_at_the_level_of_the_output_also_while_it_sounds() {
    let (mut rig, output) = rig();
    rig.config.output.tone_db = 0;
    rig.patch.set_level(output, Level::new(-20.0));
    let mut run = rig.start();
    tone(&mut run, output);
    let [left, _] = sides(&mut run, 4);
    assert!((left - 0.1).abs() < 0.01, "{left}");
    set_level(&mut run, output, -40.0);
    run.hear("main", 1);
    let [left, _] = sides(&mut run, 2);
    assert!((left - 0.01).abs() < 0.002, "{left}");
}

#[test]
fn r77_a_mono_output_sounds_once_on_its_channel() {
    let (mut rig, _) = rig();
    let mono = rig.show.add_output("Effects", Layout::Mono);
    rig.route(mono, "main", &[1]);
    let mut run = rig.start();
    tone(&mut run, mono);
    let [left, right] = sides(&mut run, TONE);
    assert_eq!(left, 0.0);
    assert!((right - 10.0_f32.powf(-18.0 / 20.0)).abs() < 0.01);
    run.hear("main", 2);
    assert_eq!(run.state().tone, None);
}

#[test]
fn r77_the_stops_and_show_end_it() {
    for command in [
        Command::FadeStopAll,
        Command::Panic,
        Command::SetMode(Mode::Show),
    ] {
        let (rig, output) = rig();
        let mut run = rig.start();
        tone(&mut run, output);
        run.hear("main", 1);
        run.apply(command.clone());
        run.hear("main", 2);
        assert_eq!(run.state().tone, None, "{command:?}");
        assert!(run.hear("main", 1).iter().all(|s| *s == 0.0));
    }
    // And by hand.
    let (rig, output) = rig();
    let mut run = rig.start();
    tone(&mut run, output);
    run.director.tone(None);
    assert_eq!(run.state().tone, None);
}

#[test]
fn r77_show_refuses_it() {
    let (rig, output) = rig();
    let mut run = rig.start();
    run.apply(Command::SetMode(Mode::Show));
    tone(&mut run, output);
    assert_eq!(run.state().tone, None);
    assert!(run.notices.contains(&EngineNotice::Show(Notice::Locked)));
}

#[test]
fn r77_it_ends_with_its_device_and_with_its_output() {
    let (mut rig, output) = rig();
    let second = rig.show.add_output("Effects", Layout::Stereo);
    rig.backend.add_device("usb", 2);
    rig.route(second, "usb", &[0, 1]);
    let mut run = rig.start();
    tone(&mut run, second);
    run.device("usb").unplug();
    run.hear("main", 2);
    assert_eq!(run.state().tone, None);
    // One that is lost is not tried.
    tone(&mut run, second);
    assert_eq!(run.state().tone, None);
    // Its output goes to another device, or away.
    tone(&mut run, output);
    let mut patch = run.director.patch().clone();
    patch.set(
        output,
        Some(fl_model::Route {
            device: device_ref("usb"),
            channels: vec![0, 1],
        }),
    );
    run.director.set_patch(patch, run.now);
    assert_eq!(run.state().tone, None);
    let third = run.director.live().show().outputs[0].id;
    run.apply(Command::Edit(Edit::RemoveOutput(third)));
    tone(&mut run, third);
    assert_eq!(run.state().tone, None);
}
