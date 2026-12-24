//! Ducking (spec §4.15), on what is heard.

use fl_model::{AudioCue, Command, CueId, CueKind, Duck, Level, NewCue, OutputId, Route};

use crate::support::{BLOCK, RATE, Rig, Running, channel, device_ref, sample};

/// -20 dB: a tenth.
const DUCK: Duck = Duck {
    level: Level::new(-20.0),
    down_ms: 100,
    up_ms: 200,
};

/// A long music, and a silent voice that lowers it for `secs`.
fn rig(secs: usize) -> (Rig, CueId) {
    let mut rig = Rig::new();
    let music = rig.cue(RATE as usize * 6);
    let path = rig.dir.path().join("silence.wav");
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&path, spec).unwrap();
    for _ in 0..RATE as usize * secs {
        writer.write_sample(0_i16).unwrap();
    }
    writer.finalize().unwrap();
    let mut audio = AudioCue::new(path, &rig.show);
    audio.duck = Some(DUCK);
    rig.show.push(NewCue::new("", CueKind::Audio(audio)));
    (rig, music)
}

/// How much of the file is heard, frame by frame, from `from` in it.
fn gains(out: &[f32], from: usize) -> Vec<f32> {
    let gain = |(i, s): (usize, &f32)| s / sample(from + i);
    out.iter().enumerate().map(gain).collect()
}

fn position(run: &Running) -> usize {
    let secs = run.state().voices[0].position_secs;
    (secs * f64::from(RATE)).round() as usize
}

fn near(gain: f32, wanted: f32) -> bool {
    (gain - wanted).abs() < 0.01
}

#[test]
fn r55_the_music_goes_down_and_returns_without_a_jump() {
    let (rig, _) = rig(1);
    let mut run = rig.start();
    run.go();
    run.left(10);
    let from = position(&run);
    run.go();
    let gains = gains(&run.left(150), from);
    assert!(near(gains[BLOCK * 20], 0.1), "{}", gains[BLOCK * 20]);
    assert!(near(*gains.last().unwrap(), 1.0));
    let jump = gains.windows(2).map(|w| (w[1] - w[0]).abs());
    // The slope of the way down, with room for the roundings of the file.
    assert!(jump.fold(0.0, f32::max) < 0.01);
}

#[test]
fn r55_what_starts_meanwhile_starts_lowered() {
    let (mut rig, music) = rig(2);
    let second = rig.cue(RATE as usize);
    let mut run = rig.start();
    run.go();
    run.go();
    run.left(20);
    run.apply(Command::StopCue(music));
    run.apply(Command::StopCue(music));
    run.left(3);
    run.apply(Command::Play(second));
    let out = gains(&run.left(5), 0);
    assert!(out.iter().skip(40).all(|gain| near(*gain, 0.1)), "{out:?}");
}

#[test]
fn r56_it_stays_when_the_cue_is_moved_to_another_moment() {
    let (rig, music) = rig(3);
    let mut run = rig.start();
    run.go();
    run.go();
    run.left(20);
    let cue = music;
    run.apply(Command::Seek { cue, secs: 2.0 });
    run.settle();
    run.left(2);
    let from = position(&run);
    let out = gains(&run.left(5), from);
    assert!(out.iter().all(|gain| near(*gain, 0.1)));
}

#[test]
fn r56_it_stays_when_the_output_moves_to_another_device() {
    let (rig, _) = rig(3);
    rig.backend.add_device("other", 2);
    let output: OutputId = rig.show.outputs[0].id;
    let mut run = rig.start();
    run.go();
    run.go();
    run.left(20);
    let mut patch = run.director.patch().clone();
    let route = Route {
        device: device_ref("other"),
        channels: vec![0, 1],
    };
    patch.set(output, Some(route));
    run.director.set_patch(patch, run.now);
    run.settle();
    run.hear("other", 60);
    let from = position(&run);
    let out = gains(&channel(&run.hear("other", 5), 0, 2), from);
    assert!(out.iter().all(|gain| near(*gain, 0.1)), "{:?}", &out[..5]);
}
