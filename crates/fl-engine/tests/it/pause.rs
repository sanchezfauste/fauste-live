//! What waits where it is.

use fl_model::Command;

use crate::support::{Rig, frame_of};

/// Of a sound without fades, once it is on.
fn whole(heard: &[f32]) -> Vec<usize> {
    heard.iter().map(|value| frame_of(*value)).collect()
}

#[test]
fn r88_it_goes_on_from_where_it_went_silent() {
    // Whole in memory, and read as it sounds.
    for frames in [8000, 19_000] {
        let mut rig = Rig::new();
        rig.cue(frames);
        let mut run = rig.start();
        run.go();
        run.left(20);
        run.apply(Command::PauseAll);
        // 200 ms of fade.
        let fades = run.left(20);
        assert!(fades[80 * 10] > 0.0 && fades[80 * 19 + 70] < fades[80 * 10]);
        assert!(run.left(300).iter().all(|sample| *sample == 0.0));
        let state = &run.state().voices[0];
        assert!(state.paused && (state.position_secs - 0.4).abs() < 0.001);
        run.apply(Command::ResumeAll);
        run.left(20);
        // What was heard before the pause, its fade and that of the return.
        assert_eq!(whole(&run.left(2)), (4800..4960).collect::<Vec<_>>());
        assert_eq!(run.state().starved, 0);
        run.left(250);
        assert!(run.state().voices.is_empty());
    }
}

#[test]
fn r90_a_stop_ends_it_without_a_sound() {
    let mut rig = Rig::new();
    rig.cue(16_000);
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.apply(Command::PauseAll);
    run.left(30);
    run.apply(Command::FadeStopAll);
    assert!(run.left(3).iter().all(|sample| *sample == 0.0));
    assert!(run.state().voices.is_empty());
}

#[test]
fn r88_a_move_while_it_is_paused_is_heard_when_it_goes_on() {
    let mut rig = Rig::new();
    let cue = rig.cue(16_000);
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.apply(Command::PauseAll);
    run.left(30);
    run.apply(Command::Seek { cue, secs: 1.0 });
    run.settle();
    assert!(run.left(30).iter().all(|sample| *sample == 0.0));
    assert!((run.state().voices[0].position_secs - 1.0).abs() < 0.001);
    run.apply(Command::ResumeAll);
    run.left(20);
    assert_eq!(whole(&run.left(1)), (9600..9680).collect::<Vec<_>>());
}

#[test]
fn r88_its_fade_waits_with_it() {
    let mut rig = Rig::new();
    let cue = rig.cue(80_000);
    let fade = fl_model::FadeCue {
        target: cue,
        level: Some(fl_model::Level::OFF),
        sends: Vec::new(),
        duration_ms: 2000,
        curve: fl_model::Curve::Linear,
        stop_target: true,
    };
    rig.show
        .push(fl_model::NewCue::new("", fl_model::CueKind::Fade(fade)));
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.go();
    run.left(50);
    run.apply(Command::PauseAll);
    run.left(500);
    assert_eq!(run.state().voices.len(), 1, "it would have ended");
    run.apply(Command::ResumeAll);
    run.left(100);
    assert_eq!(run.state().voices.len(), 1);
    run.left(40);
    assert!(run.state().voices.is_empty());
}

#[test]
fn r89_it_goes_on_in_another_device_when_it_is_told() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    rig.cue(16_000);
    let main = rig.show.outputs[0].id;
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.apply(Command::PauseAll);
    run.left(30);
    let mut patch = run.director.patch().clone();
    patch.set(
        main,
        Some(fl_model::Route {
            device: crate::support::device_ref("other"),
            channels: vec![0, 1],
        }),
    );
    run.director.set_patch(patch, run.now);
    let silent = crate::support::channel(&run.hear("other", 60), 0, 2);
    assert!(silent.iter().all(|sample| *sample == 0.0));
    run.apply(Command::ResumeAll);
    run.hear("other", 20);
    let heard = crate::support::channel(&run.hear("other", 1), 0, 2);
    assert_eq!(whole(&heard), (4800..4880).collect::<Vec<_>>());
}
