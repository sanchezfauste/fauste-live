use fl_engine::director::EngineNotice;
use fl_model::{
    Command, CueId, CueKind, Curve, Edit, FadeCue, Layout, Level, Media, NewCue, Notice, StopCue,
    StopTarget,
};

use crate::support::{BLOCK, RATE, Rig, channel, frame_of, indexed_wav, sample};

#[test]
fn go_sounds_in_the_next_block() {
    let mut rig = Rig::new();
    rig.cue(400);
    let mut run = rig.start();
    assert!(run.left(3).iter().all(|s| *s == 0.0), "nothing by itself");
    run.go();
    let out = run.left(6);
    for (i, s) in out[..400].iter().enumerate() {
        assert_eq!(*s, sample(i));
    }
    assert!(out[400..].iter().all(|s| *s == 0.0));
    assert!(run.director.live().voices().is_empty());
    let go = run.director.state().last_go.expect("measured");
    assert_eq!(go.to_director, std::time::Duration::ZERO);
}

#[test]
fn the_standby_and_the_next_cues_are_prepared_and_no_more() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 2;
    let cues: Vec<CueId> = (0..6).map(|_| rig.cue(100)).collect();
    let mut run = rig.start();
    let ready = |run: &crate::support::Running| -> Vec<bool> {
        cues.iter().map(|c| run.media(*c) == Media::Ready).collect()
    };
    assert_eq!(ready(&run), [true, true, true, false, false, false]);
    run.apply(Command::Standby(cues[3]));
    run.settle();
    assert_eq!(ready(&run), [false, false, false, true, true, true]);
}

#[test]
fn the_selected_cue_is_prepared_too() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 1;
    let cues: Vec<CueId> = (0..6).map(|_| rig.cue(100)).collect();
    let mut run = rig.start();
    run.director.select(Some(cues[5]), run.now);
    run.settle();
    assert_eq!(run.media(cues[5]), Media::Ready);
    run.apply(Command::Standby(cues[5]));
    run.go();
    assert_eq!(run.left(1)[0], sample(0));
}

#[test]
fn a_long_cue_plays_to_its_end() {
    let frames = RATE as usize * 4 + 7;
    let mut rig = Rig::new();
    rig.cue(frames);
    let mut run = rig.start();
    run.go();
    let out = run.left(frames / BLOCK + 2);
    for (i, s) in out[..frames].iter().enumerate() {
        assert_eq!(*s, sample(i), "frame {i}");
    }
    assert_eq!(run.director.state().starved, 0);
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn a_long_cue_fired_again_needs_its_start_again() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 4);
    let mut run = rig.start();
    run.go();
    run.left(20);
    run.apply(Command::Standby(cue));
    run.settle();
    assert_eq!(run.media(cue), Media::Ready, "prepared again");
    run.go();
    let out = run.left(3);
    assert_eq!(frame_of(out[BLOCK * 2]), BLOCK * 2, "from its start");

    // At once, before it can be read again.
    run.apply(Command::Standby(cue));
    run.go();
    run.apply(Command::Standby(cue));
    assert_eq!(run.media(cue), Media::Loading);
    run.go();
    assert_eq!(
        run.notices.last(),
        Some(&EngineNotice::Show(Notice::Loading(cue)))
    );
    assert_eq!(run.director.state().waiting, Some(cue));
    run.settle();
    assert_eq!(run.director.state().waiting, None);
    let out = run.left(3);
    assert_eq!(frame_of(out[BLOCK * 2]), BLOCK * 2);
}

#[test]
fn a_short_cue_that_sounds_can_be_repeated_at_once() {
    let mut rig = Rig::new();
    let cue = rig.cue(400);
    let mut run = rig.start();
    for _ in 0..5 {
        run.go();
        assert_eq!(run.media(cue), Media::Ready);
        run.apply(Command::Standby(cue));
    }
    assert_eq!(run.director.live().voices().len(), 1);
}

#[test]
fn a_file_that_is_back_is_not_broken_even_if_its_turn_passed() {
    let mut rig = Rig::new();
    let file = rig.dir.path().join("late.wav");
    let late = rig.cue_of(file.clone());
    let last = rig.cue(400);
    let mut run = rig.start();
    assert_eq!(run.media(late), Media::Broken);
    run.apply(Command::Standby(last));
    indexed_wav(file.parent().unwrap(), "late.wav", RATE, 400);
    run.left(600);
    assert_eq!(run.media(late), Media::Broken, "nobody looks at it");
    run.director.file_is_back(&file, run.now);
    assert_eq!(run.media(late), Media::Loading);
}

#[test]
fn a_broken_file_is_a_broken_cue_and_the_others_play() {
    let mut rig = Rig::new();
    let file = rig.dir.path().join("broken.wav");
    std::fs::write(&file, b"nothing").unwrap();
    let broken = rig.cue_of(file.clone());
    let good = rig.cue(400);
    let mut run = rig.start();
    assert_eq!(run.media(broken), Media::Broken);
    assert_eq!(run.media(good), Media::Ready);
    run.go();
    assert_eq!(run.director.live().standby(), Some(broken));
    let failed =
        |n: &&EngineNotice| matches!(n, EngineNotice::FileFailed { cue, .. } if *cue == broken);
    run.left(600);
    assert_eq!(run.notices.iter().filter(failed).count(), 1, "told once");

    // The file is repaired: the cue recovers by itself, and does not play.
    indexed_wav(file.parent().unwrap(), "broken.wav", RATE, 400);
    assert!(run.left(600).iter().all(|s| *s == 0.0));
    assert_eq!(run.media(broken), Media::Ready);
    run.go();
    assert_eq!(run.left(1)[0], sample(0));
}

#[test]
fn another_file_for_a_cue_is_prepared_anew() {
    let mut rig = Rig::new();
    let cue = rig.cue(400);
    let other = indexed_wav(rig.dir.path(), "other.wav", RATE, 900);
    let mut run = rig.start();
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    let CueKind::Audio(audio) = &mut new.kind else {
        unreachable!()
    };
    audio.file = other;
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    assert_eq!(run.media(cue), Media::Loading);
    run.settle();
    run.go();
    assert_eq!(run.left(12)[899], sample(899));
}

#[test]
fn a_file_changed_while_it_was_read_is_not_played() {
    let mut rig = Rig::new();
    let cue = rig.cue(400);
    let other = indexed_wav(rig.dir.path(), "other.wav", RATE, 900);
    let mut run = rig.open();
    // The old file is read, but the director has not seen it yet.
    run.director.readers().run();
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    let CueKind::Audio(audio) = &mut new.kind else {
        unreachable!()
    };
    audio.file = other;
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    run.director.tick(run.now);
    assert_eq!(run.media(cue), Media::Loading);
}

#[test]
fn two_outputs_reach_their_own_channels() {
    let mut rig = Rig::new();
    rig.backend.add_device("fx", 4);
    let main = rig.show.outputs[0].id;
    let effects = rig.show.add_output("Effects", Layout::Mono);
    rig.route(main, "fx", &[0, 1]);
    rig.route(effects, "fx", &[3]);
    rig.cue_into(400, &[main]);
    rig.cue_into(400, &[effects]);
    let mut run = rig.start();
    run.go();
    let out = run.hear("fx", 1);
    assert_eq!(out[..4], [sample(0), -sample(0), 0.0, 0.0]);
    run.left(10);
    run.go();
    let out = run.hear("fx", 1);
    // The sides are opposite, so their mono mix is silence.
    assert!(out.iter().all(|s| *s == 0.0));
    assert!(!run.device("main").is_open(), "nobody uses it");
}

#[test]
fn an_output_with_no_patch_plays_on_the_default_device() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    rig.cue(400);
    let mut run = rig.start();
    let state = run.director.state();
    assert!(!state.outputs[0].assigned && !state.outputs[0].lost);
    assert_eq!(state.outputs[0].device.device, "main");
    run.go();
    assert_eq!(run.left(1)[0], sample(0));
    assert_eq!(run.director.state().outputs[0].peaks, [sample(79); 2]);
}

#[test]
fn a_cue_on_two_devices_sounds_on_both() {
    let mut rig = Rig::new();
    rig.backend.add_device("fx", 2);
    let main = rig.show.outputs[0].id;
    let effects = rig.show.add_output("Effects", Layout::Stereo);
    rig.route(effects, "fx", &[0, 1]);
    rig.cue_into(RATE as usize * 3, &[main, effects]);
    let mut run = rig.start();
    run.go();
    assert_eq!(channel(&run.hear("fx", 1), 0, 2)[10], sample(10));
    assert_eq!(run.left(1)[10], sample(BLOCK + 10));
    assert_eq!(run.director.state().voices.len(), 1);
}

#[test]
fn a_device_with_one_channel_gets_the_whole_sound() {
    let mut rig = Rig::new();
    rig.backend.add_device("mono", 1);
    let main = rig.show.outputs[0].id;
    rig.route(main, "mono", &[0, 1]);
    rig.cue(400);
    let mut run = rig.start();
    run.go();
    assert!(
        run.hear("mono", 1).iter().all(|s| *s == 0.0),
        "opposite sides"
    );
    assert_eq!(run.director.state().voices.len(), 1);
}

#[test]
fn a_device_without_the_rate_is_opened_at_the_nearest() {
    let mut rig = Rig::new();
    let main = rig.backend.add_device("main", 2);
    main.set_reported_rates(vec![(16_000, 48_000)]);
    rig.cue(400);
    let mut run = rig.start();
    assert_eq!(main.config().unwrap().sample_rate, 16_000);
    run.go();
    let out = run.left(4);
    // Twice the frames: frame 100 of the file is at 200.
    assert!((out[200] - sample(100)).abs() < 1e-3, "{}", out[200]);
}

#[test]
fn the_memory_limit_never_leaves_out_the_standby() {
    let mut rig = Rig::new();
    rig.config.preload.memory_mb = 0;
    let first = rig.cue(400);
    let second = rig.cue(400);
    let mut run = rig.start();
    assert_eq!(run.media(first), Media::Ready);
    assert_eq!(run.media(second), Media::Loading);
    run.go();
    run.settle();
    assert_eq!(run.media(second), Media::Ready);
}

#[test]
fn fade_and_stop_cues_reach_the_sound() {
    let mut rig = Rig::new();
    let music = rig.cue(RATE as usize * 3);
    let fade = FadeCue {
        target: music,
        level: Level::new(-20.0),
        duration_ms: 100,
        curve: Curve::Linear,
        stop_target: false,
    };
    rig.show.push(NewCue::new("", CueKind::Fade(fade)));
    let stop = StopCue {
        target: StopTarget::Cue(music),
        fade_ms: 50,
    };
    rig.show.push(NewCue::new("", CueKind::Stop(stop)));
    let mut run = rig.start();
    run.go();
    run.left(10);
    run.go();
    let out = run.left(20);
    let expected = sample(BLOCK * 30 - 1) * 0.1;
    assert!((out[BLOCK * 20 - 1] - expected).abs() < 1e-5);
    run.go();
    assert!(run.left(7)[BLOCK * 6..].iter().all(|s| *s == 0.0));
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn an_edit_of_the_level_is_heard() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 3);
    let mut run = rig.start();
    run.go();
    run.left(5);
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    let CueKind::Audio(audio) = &mut new.kind else {
        unreachable!()
    };
    audio.level = Level::OFF;
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    assert!(run.left(3)[BLOCK..].iter().all(|s| *s == 0.0));
    run.apply(Command::Undo);
    assert_eq!(run.left(3)[BLOCK * 2], sample(BLOCK * 10));
}

#[test]
fn panic_is_silence_and_the_next_go_plays() {
    let mut rig = Rig::new();
    rig.cue(RATE as usize * 3);
    rig.cue(RATE as usize * 3);
    let mut run = rig.start();
    run.go();
    run.left(5);
    run.apply(Command::Panic);
    assert!(run.left(2)[BLOCK..].iter().all(|s| *s == 0.0));
    assert!(run.director.state().voices.is_empty());
    run.go();
    assert_eq!(run.left(1)[5], sample(5));
}

#[test]
fn a_show_with_no_device_at_all_still_runs() {
    let mut rig = Rig::new();
    rig.backend = fc_backends::OfflineBackend::new();
    let cue = rig.cue(400);
    let mut run = rig.start();
    assert_eq!(run.media(cue), Media::Ready);
    assert!(run.director.state().outputs[0].lost);
    run.go();
    run.hear("main", 10);
    assert!(
        run.director.live().voices().is_empty(),
        "it ended in silence"
    );
}

#[test]
fn e8_a_refused_priority_is_told_once() {
    let mut rig = Rig::new();
    rig.cue(400);
    let mut run = rig.start();
    let main = run.device("main");
    main.report_error(fc_backends::StreamErrorKind::RealtimeDenied);
    run.settle();
    main.report_error(fc_backends::StreamErrorKind::RealtimeDenied);
    run.settle();
    let told = EngineNotice::NoRealtime {
        device: crate::support::device_ref("main"),
    };
    assert_eq!(run.notices, [told]);
}
