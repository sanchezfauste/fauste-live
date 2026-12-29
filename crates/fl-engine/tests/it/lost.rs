//! The loss of a device (spec §4.5, R22 to R25).

use std::sync::{Arc, Mutex};

use fc_backends::{
    AudioBackend, Availability, BackendError, BackendId, DeviceId, DeviceInfo, OfflineBackend,
    OutputStream, Renderer, SampleFormat, StreamConfig, StreamErrorSink,
};
use fl_engine::director::EngineNotice;
use fl_model::{CueKind, Curve, FadeCue, Layout, Level, NewCue};

use crate::support::{BLOCK, RATE, Rig, Running, device_ref, frame_of, sample};

/// A long cue sounding on `main`, whose device is lost after 10 blocks.
fn lost(mut rig: Rig) -> Running {
    rig.config.output.retry_ms = 100;
    rig.cue(RATE as usize * 8);
    rig.cue(400);
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.device("main").unplug();
    run
}

#[test]
fn r22_the_show_goes_on_in_silence() {
    let mut run = lost(Rig::new());
    run.left(100);
    let voice = &run.state().voices[0];
    assert!((voice.position_secs - 1.1).abs() < 0.03, "{voice:?}");
    run.left(720);
    assert!(run.director.live().voices().is_empty(), "it ended in time");
}

#[test]
fn r22_go_works_while_the_device_is_lost() {
    let mut run = lost(Rig::new());
    run.left(5);
    run.go();
    assert_eq!(run.state().voices.len(), 2);
    run.left(8);
    assert_eq!(run.state().voices.len(), 1, "the short one ended");
    assert!(run.state().last_go.is_some());
}

#[test]
fn r22_other_devices_are_not_affected() {
    let mut rig = Rig::new();
    rig.backend.add_device("fx", 2);
    let main = rig.show.outputs[0].id;
    let effects = rig.show.add_output("Effects", Layout::Stereo);
    rig.route(effects, "fx", &[0, 1]);
    rig.cue_into(RATE as usize * 2, &[main, effects]);
    let mut run = rig.start();
    run.go();
    let mut heard = run.hear("fx", 10);
    run.device("main").unplug();
    heard.extend(run.hear("fx", 100));
    for (i, frame) in heard.chunks(2).enumerate() {
        assert_eq!(frame[0], sample(i));
    }
}

#[test]
fn r23_the_state_names_the_device_and_its_outputs() {
    let mut run = lost(Rig::new());
    let output = run.director.live().show().outputs[0].id;
    run.left(50);
    let told = EngineNotice::DeviceLost {
        device: device_ref("main"),
        name: "main".into(),
        outputs: vec![output],
    };
    assert_eq!(run.notices, [told], "once");
    assert!(run.state().outputs[0].lost);
}

#[test]
fn r24_the_sound_returns_where_it_would_be() {
    let mut run = lost(Rig::new());
    run.left(100);
    run.device("main").replug();
    let out = run.left(20);
    let first = out.iter().position(|s| *s != 0.0).expect("it returns");
    assert!(first <= BLOCK * 11, "within a retry");
    let expected = BLOCK * 110 + first;
    let heard = frame_of(out[first]);
    assert!(heard.abs_diff(expected) <= BLOCK * 2, "{heard} {expected}");
    for (i, s) in out[first..].iter().enumerate() {
        assert_eq!(frame_of(*s), heard + i, "whole");
    }
    assert!(!run.state().outputs[0].lost);
    let back = EngineNotice::DeviceBack {
        device: device_ref("main"),
    };
    assert_eq!(run.notices.last(), Some(&back));
}

#[test]
fn a_device_that_returns_with_another_rate_goes_on_in_place() {
    let mut run = lost(Rig::new());
    run.left(50);
    run.device("main")
        .set_reported_rates(vec![(16_000, 16_000)]);
    run.device("main").replug();
    // At 16 kHz each block of the test is 5 ms of sound.
    let out = run.left(60);
    let last = frame_of(out[out.len() - 1]);
    let since = BLOCK * 60;
    assert!((since..since + BLOCK * 60).contains(&last), "{last}");
    assert_eq!(run.state().voices.len(), 1);
}

#[test]
fn a_fade_ends_while_the_device_is_lost() {
    let mut rig = Rig::new();
    rig.config.output.retry_ms = 100;
    let music = rig.cue(RATE as usize * 8);
    let fade = FadeCue {
        target: music,
        level: Some(Level::new(-20.0)),
        sends: Vec::new(),
        duration_ms: 400,
        curve: Curve::Linear,
        stop_target: false,
    };
    rig.show.push(NewCue::new("", CueKind::Fade(fade)));
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.left(20);
    run.device("main").unplug();
    run.left(50);
    run.device("main").replug();
    let out = run.left(20);
    let heard = frame_of(out[BLOCK * 19] * 10.0);
    assert!(heard.abs_diff(BLOCK * 99) < BLOCK * 3, "{heard}");
}

#[test]
fn r25_nothing_moves_to_another_device_by_itself() {
    let rig = Rig::new();
    rig.backend.add_device("other", 2);
    let mut run = lost(rig);
    run.left(100);
    assert!(!run.device("other").is_open());
}

/// The sound of `other` after the button, for a voice at block 60.
fn moved(rig: Rig) -> Running {
    rig.backend.add_device("other", 2);
    let mut run = lost(rig);
    run.left(50);
    run.director
        .send_elsewhere(&device_ref("main"), &device_ref("other"), 2, run.now);
    run
}

#[test]
fn r25_send_elsewhere_moves_the_sound_in_place() {
    let mut run = moved(Rig::new());
    let out = run.hear("other", 100);
    let first = out.iter().position(|s| *s != 0.0).expect("it sounds") / 2;
    assert!(first <= BLOCK * 40);
    for (i, frame) in out.chunks(2).enumerate().skip(first) {
        let expected = BLOCK * 60 + i;
        assert!(frame_of(frame[0]).abs_diff(expected) <= BLOCK * 2, "{i}");
    }
    assert_eq!(run.state().voices.len(), 1);
    // And the next cue goes there too.
    run.go();
    run.hear("other", 1);
    assert_eq!(run.state().voices.len(), 2);
}

#[test]
fn a_device_left_behind_does_not_sound_when_it_returns() {
    let mut run = moved(Rig::new());
    run.hear("other", 60);
    run.device("main").replug();
    assert!(run.left(60).iter().all(|s| *s == 0.0));
    // Its last voice ended: it is closed.
    run.left(800);
    assert!(run.director.live().voices().is_empty());
    assert!(!run.device("main").is_open());
}

#[test]
fn a_missing_device_at_the_start_counts_as_lost() {
    let mut rig = Rig::new();
    rig.config.output.retry_ms = 100;
    let output = rig.show.outputs[0].id;
    rig.route(output, "away", &[0, 1]);
    rig.cue(RATE as usize * 3);
    let mut run = rig.start();
    assert!(matches!(run.notices[..], [EngineNotice::DeviceLost { .. }]));
    assert!(
        !run.device("main").is_open(),
        "it is not the default's turn"
    );
    run.go();
    run.left(20);
    run.backend.add_device("away", 2);
    let out = run.hear("away", 30);
    assert!(out.iter().any(|s| *s != 0.0));
}

#[test]
fn a_device_that_stops_asking_is_opened_again() {
    let mut rig = Rig::new();
    rig.config.output.stall_ms = 200;
    rig.config.output.retry_ms = 100;
    rig.cue(RATE as usize * 8);
    let mut run = rig.start();
    run.go();
    run.left(10);
    let before = run.device("main").open_attempts();
    // Time goes by and the device asks for nothing.
    for _ in 0..40 {
        run.now += std::time::Duration::from_millis(10);
        run.tick();
    }
    assert!(run.device("main").open_attempts() > before);
    assert!(matches!(run.notices[0], EngineNotice::DeviceLost { .. }));
    assert!(run.left(20).iter().any(|s| *s != 0.0));
}

#[test]
fn a_voice_waits_for_its_clip_of_the_new_rate() {
    let mut run = lost(Rig::new());
    run.left(5);
    let main = run.device("main");
    main.set_reported_rates(vec![(16_000, 16_000)]);
    main.replug();
    // The disk is slow: nothing is read, and the old clip has ended.
    for _ in 0..30 {
        run.now += std::time::Duration::from_millis(10);
        run.director.tick(run.now);
        main.render(BLOCK * 2);
    }
    assert_eq!(run.director.live().voices().len(), 1);
    assert!(run.left(60).iter().any(|s| *s != 0.0), "it goes on");
}

#[test]
fn a_fade_goes_on_in_the_other_device() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let music = rig.cue(RATE as usize * 8);
    let fade = FadeCue {
        target: music,
        level: Some(Level::OFF),
        sends: Vec::new(),
        duration_ms: 1000,
        curve: Curve::Linear,
        stop_target: true,
    };
    rig.show.push(NewCue::new("", CueKind::Fade(fade)));
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    run.director
        .send_elsewhere(&device_ref("main"), &device_ref("other"), 2, run.now);
    let out = run.hear("other", 60);
    // Block 60 of 100: the level is near 0.4.
    let gain = out[BLOCK * 2 * 59] / sample(BLOCK * 69);
    assert!((gain - 0.41).abs() < 0.03, "{gain}");
    run.hear("other", 60);
    assert!(run.director.live().voices().is_empty(), "and it ends");
}

/// A backend whose streams go on asking for sound after they are closed.
#[derive(Clone, Default)]
struct Stubborn {
    renderers: Arc<Mutex<Vec<Box<dyn Renderer>>>>,
    /// Its default device is not in its list, as on Android.
    hides: bool,
}

struct Closed(StreamConfig);

impl OutputStream for Closed {
    fn config(&self) -> StreamConfig {
        self.0
    }

    fn sample_format(&self) -> SampleFormat {
        SampleFormat::F32
    }

    fn latency_frames(&self) -> Option<u32> {
        None
    }
}

impl AudioBackend for Stubborn {
    fn id(&self) -> BackendId {
        BackendId("offline".into())
    }

    fn availability(&self) -> Availability {
        Availability::Available
    }

    fn enumerate_devices(&self) -> Result<Vec<DeviceInfo>, BackendError> {
        let devices = OfflineBackend::new();
        devices.add_device(if self.hides { "other" } else { "main" }, 2);
        devices.enumerate_devices()
    }

    fn default_device(&self) -> Option<DeviceId> {
        self.hides.then(|| DeviceId("main".into()))
    }

    fn open_output(
        &self,
        _: &DeviceId,
        config: StreamConfig,
        renderer: Box<dyn Renderer>,
        _: Arc<dyn StreamErrorSink>,
    ) -> Result<Box<dyn OutputStream>, BackendError> {
        self.renderers.lock().unwrap().push(renderer);
        Ok(Box::new(Closed(config)))
    }
}

#[test]
fn a_stream_left_behind_does_not_move_the_show_on() {
    let mut rig = Rig::new();
    rig.config.output.stall_ms = 200;
    rig.config.output.retry_ms = 100;
    rig.cue(RATE as usize * 8);
    let backend = Stubborn::default();
    let mut run = rig.start_on(Arc::new(backend.clone()));
    run.go();
    for _ in 0..40 {
        run.now += std::time::Duration::from_millis(10);
        run.tick();
    }
    let mut renderers = backend.renderers.lock().unwrap();
    assert_eq!(renderers.len(), 2, "it stalled and was opened again");
    let mut out = [9.0; BLOCK * 2];
    renderers[0].render(&mut out, 2);
    assert_eq!(out, [0.0; BLOCK * 2], "the old one");
    renderers[1].render(&mut out, 2);
    assert!(out[0] != 0.0, "the new one");
}

#[test]
fn a_default_device_that_is_not_listed_is_opened() {
    let mut rig = Rig::new();
    rig.cue(RATE as usize);
    let backend = Stubborn {
        hides: true,
        ..Stubborn::default()
    };
    let mut run = rig.start_on(Arc::new(backend.clone()));
    run.tick();
    assert_eq!(backend.renderers.lock().unwrap().len(), 1);
    assert_eq!(run.notices, []);
}
