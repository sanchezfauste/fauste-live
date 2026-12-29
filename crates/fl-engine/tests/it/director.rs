use fc_backends::DeviceId;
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
    let go = run.state().last_go.expect("measured");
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
    assert_eq!(run.state().starved, 0);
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
    assert_eq!(run.state().waiting, Some(cue));
    run.settle();
    assert_eq!(run.state().waiting, None);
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
    run.director.file_changed(&file, run.now);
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
fn r50_other_channels_for_a_ready_cue_are_prepared_and_heard() {
    let mut rig = Rig::new();
    let cue = rig.cue(400);
    let file = crate::support::six(rig.dir.path(), RATE, 900);
    let mut run = rig.start();
    for (left, heard) in [(4, 0.5), (1, 0.2)] {
        let mut new = run.director.live().show().cue(cue).unwrap().clone();
        let CueKind::Audio(audio) = &mut new.kind else {
            unreachable!()
        };
        audio.file.clone_from(&file);
        audio.channels = Some(Box::new(fl_model::Channels {
            left: vec![left],
            right: vec![0],
        }));
        run.apply(Command::Edit(Edit::UpdateCue(new)));
        assert_eq!(run.media(cue), Media::Loading);
        run.settle();
        run.apply(Command::Standby(cue));
        run.go();
        let out = run.left(12);
        assert!(out[..900].iter().all(|sample| *sample == heard), "{heard}");
        // Time for another GO.
        run.left(200);
    }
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
    let state = run.state();
    assert!(!state.outputs[0].assigned && !state.outputs[0].lost);
    assert_eq!(state.outputs[0].device.device, "main");
    run.go();
    assert_eq!(run.left(1)[0], sample(0));
    assert_eq!(run.state().outputs[0].peaks, [sample(79); 2]);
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
    assert_eq!(run.state().voices.len(), 1);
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
    assert_eq!(run.state().voices.len(), 1);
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
        level: Some(Level::new(-20.0)),
        sends: Vec::new(),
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
    assert!(run.state().voices.is_empty());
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
    assert!(run.state().outputs[0].lost);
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

fn seek(cue: CueId, secs: f64) -> Command {
    Command::Seek { cue, secs }
}

#[test]
fn r33_a_played_cue_is_prepared_and_sounds_and_the_standby_is_still_ready() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 0;
    // Not even a full memory leaves it out.
    rig.config.preload.memory_mb = 0;
    let cues: Vec<CueId> = (0..5).map(|_| rig.cue(400)).collect();
    let mut run = rig.start();
    assert_eq!(run.media(cues[4]), Media::Loading);
    run.apply(Command::Play(cues[4]));
    assert_eq!(run.state().asked, Some(cues[4]));
    run.settle();
    assert_eq!(run.left(1)[0], sample(0));
    assert_eq!(run.state().asked, None);
    assert_eq!(run.director.live().standby(), Some(cues[0]));
    assert_eq!(run.media(cues[0]), Media::Ready);
}

#[test]
fn r34_a_cue_goes_to_another_moment_without_a_click() {
    let frames = RATE as usize * 6;
    let mut rig = Rig::new();
    let cue = rig.cue(frames);
    let mut run = rig.start();
    run.go();
    run.left(5);
    for (secs, blocks) in [(3.0, 20), (0.5, 20)] {
        run.apply(seek(cue, secs));
        assert_eq!(run.state().voices.len(), 1);
        run.settle();
        let position = run.state().voices[0].position_secs;
        assert!((position - secs).abs() < 0.01, "{position}");
        let out = run.left(blocks);
        // After the de-click it is the file, from there.
        let from = (secs * f64::from(RATE)) as usize;
        let after = BLOCK * 2;
        for (i, s) in out[after..].iter().enumerate() {
            assert_eq!(*s, sample(from + after + i), "frame {i} from {secs}");
        }
    }
}

#[test]
fn r34_the_level_and_the_fade_go_on_and_it_can_still_be_stopped() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 6);
    rig.show.push(NewCue::new(
        "",
        CueKind::Fade(FadeCue {
            target: cue,
            level: Some(Level::OFF),
            sends: Vec::new(),
            duration_ms: 1000,
            curve: Curve::Linear,
            stop_target: true,
        }),
    ));
    let mut run = rig.start();
    run.go();
    run.left(2);
    run.go();
    run.left(20);
    run.apply(seek(cue, 4.0));
    run.settle();
    run.left(50);
    assert_eq!(run.director.live().voices().len(), 1);
    run.left(40);
    assert!(run.director.live().voices().is_empty(), "the fade ended it");

    run.apply(Command::Play(cue));
    run.settle();
    run.left(2);
    run.apply(seek(cue, 1.0));
    run.settle();
    run.apply(Command::Panic);
    run.left(3);
    assert!(run.left(2).iter().all(|s| *s == 0.0));
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn r34_the_last_moment_asked_for_is_the_one_and_a_stop_wins() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 6);
    let mut run = rig.start();
    run.go();
    run.left(2);
    for secs in [1.0, 5.0, 2.0] {
        run.apply(seek(cue, secs));
    }
    run.settle();
    let position = run.state().voices[0].position_secs;
    assert!((position - 2.0).abs() < 0.01, "{position}");
    run.apply(seek(cue, 3.0));
    run.apply(Command::StopCue(cue));
    run.settle();
    run.left(250);
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn r34_past_the_end_the_cue_ends() {
    let mut rig = Rig::new();
    let cue = rig.cue(RATE as usize * 2);
    let mut run = rig.start();
    run.go();
    run.left(2);
    run.apply(seek(cue, 60.0));
    run.settle();
    run.left(5);
    assert!(run.director.live().voices().is_empty());
}

#[test]
fn r34_a_cue_on_two_devices_moves_on_both() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let first = rig.show.outputs[0].id;
    let second = rig.show.add_output("Second", Layout::Stereo);
    rig.route(second, "other", &[0, 1]);
    let cue = rig.cue_into(RATE as usize * 6, &[first, second]);
    let mut run = rig.start();
    run.go();
    run.left(2);
    run.apply(seek(cue, 3.0));
    run.settle();
    let out = channel(&run.hear("other", 5), 0, 2);
    let from = RATE as usize * 3 + BLOCK * 2;
    assert_eq!(out[BLOCK * 2], sample(from));
    assert_eq!(run.state().voices.len(), 1);
}

#[test]
fn r34_a_cue_whose_file_is_gone_goes_on_where_it_is_and_can_still_move() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let output = rig.show.outputs[0].id;
    let file = indexed_wav(rig.dir.path(), "gone.wav", RATE, RATE as usize * 6);
    let cue = rig.cue_of(file.clone());
    let mut run = rig.start();
    run.go();
    run.left(2);
    let away = file.with_extension("away");
    std::fs::rename(&file, &away).unwrap();
    run.apply(seek(cue, 4.0));
    run.settle();
    run.left(2);
    let state = run.state();
    assert!(state.voices[0].position_secs < 1.0, "it goes on");
    // The seek that failed does not hold it to its device.
    std::fs::rename(&away, &file).unwrap();
    let mut patch = fl_model::Patch::default();
    let route = fl_model::Route {
        device: crate::support::device_ref("other"),
        channels: vec![0, 1],
    };
    patch.set(output, Some(route));
    run.director.set_patch(patch, run.now);
    run.settle();
    let out = run.hear("other", 40);
    assert!(out.iter().any(|s| *s != 0.0));
}

/// A cue of 6 s with a loop from 1 s to 2 s.
fn looped_cue(rig: &mut Rig, outputs: &[fl_model::OutputId]) -> CueId {
    let cue = rig.cue_into(RATE as usize * 6, outputs);
    let mut cues = rig.show.cues.iter_mut();
    let own = std::sync::Arc::make_mut(cues.find(|c| c.id == cue).unwrap());
    if let CueKind::Audio(audio) = &mut own.kind {
        audio.part.loops = vec![fl_model::Loop {
            from_ms: 1000,
            to_ms: 2000,
            times: None,
        }];
    }
    cue
}

const SECOND: usize = RATE as usize;

#[test]
fn r38_a_loop_goes_on_until_it_is_left() {
    use fl_engine::director::Looping;
    let mut rig = Rig::new();
    let main = rig.show.outputs[0].id;
    let cue = looped_cue(&mut rig, &[main]);
    let mut run = rig.start();
    run.go();
    let out = run.left(SECOND * 9 / 2 / BLOCK);
    assert_eq!(out[SECOND * 2], sample(SECOND));
    assert_eq!(out[SECOND * 4 + 5], sample(SECOND + 5));
    let state = |run: &crate::support::Running| run.state().voices[0].clone();
    assert_eq!(state(&run).looping, Looping::Yes);
    let played = out.len();
    let position = state(&run).position_secs;
    let expected = 1.0 + (played as f64 / f64::from(RATE)) % 1.0;
    assert!((position - expected).abs() < 0.001, "{position}");
    run.apply(Command::LeaveLoop(cue));
    assert_eq!(state(&run).looping, Looping::Leaving);
    let out = run.left(SECOND * 2 / BLOCK);
    let end = SECOND * 5 - played;
    assert_eq!(out[end - 1], sample(SECOND * 2 - 1));
    assert_eq!(out[end], sample(SECOND * 2));
    assert_eq!(state(&run).looping, Looping::No);
    let position = state(&run).position_secs;
    let expected = 2.0 + (out.len() - end) as f64 / f64::from(RATE);
    assert!((position - expected).abs() < 0.001, "{position}");
    run.left(SECOND * 5 / BLOCK);
    assert!(run.director.live().voices().is_empty());
    assert_eq!(run.state().starved, 0);
}

/// A cue of 6 s with a loop from 1 s to 2 s and another from 3 s to 4 s.
fn two_loops(rig: &mut Rig, then: fl_model::Then) -> CueId {
    let main = rig.show.outputs[0].id;
    let cue = looped_cue(rig, &[main]);
    let mut cues = rig.show.cues.iter_mut();
    let own = std::sync::Arc::make_mut(cues.find(|c| c.id == cue).unwrap());
    own.then = then;
    if let CueKind::Audio(audio) = &mut own.kind {
        audio.part.loops.push(fl_model::Loop {
            from_ms: 3000,
            to_ms: 4000,
            times: None,
        });
    }
    cue
}

#[test]
fn r148_one_order_leaves_one_loop() {
    use fl_engine::director::Looping;
    let mut rig = Rig::new();
    let cue = two_loops(&mut rig, fl_model::Then::Nothing);
    let mut run = rig.start();
    run.go();
    let mut out = run.left(SECOND * 5 / 2 / BLOCK);
    // Twice in the same pass is one.
    run.apply(Command::LeaveLoop(cue));
    run.apply(Command::LeaveLoop(cue));
    out.extend(run.left(SECOND * 5 / 2 / BLOCK));
    // 0 to 2, 1 to 2, and then up to 4 and again from 3.
    assert_eq!(out[SECOND * 3 - 1], sample(SECOND * 2 - 1));
    assert_eq!(out[SECOND * 3 + 1], sample(SECOND * 2 + 1));
    assert_eq!(run.state().voices[0].looping, Looping::Yes);
    out.extend(run.left(SECOND * 3 / 2 / BLOCK));
    assert_eq!(out[SECOND * 5 + 1], sample(SECOND * 3 + 1));
    let there = run.state().voices[0].position_secs;
    let expected = 3.0 + (out.len() as f64 / f64::from(RATE)).fract();
    assert!((there - expected).abs() < 0.001, "{there} {expected}");
    // Its pass began at 6 s and ends at 7 s.
    run.apply(Command::LeaveLoop(cue));
    out.extend(run.left(SECOND / BLOCK));
    assert_eq!(out[SECOND * 7 - 1], sample(SECOND * 4 - 1));
    assert_eq!(out[SECOND * 7 + 1], sample(SECOND * 4 + 1));
    assert_eq!(run.state().voices[0].looping, Looping::No);
}

#[test]
fn r148_between_two_loops_the_next_one_is_left() {
    let mut rig = Rig::new();
    let cue = two_loops(&mut rig, fl_model::Then::Nothing);
    let mut run = rig.start();
    run.go();
    let mut out = run.left(SECOND / BLOCK);
    run.apply(Command::LeaveLoop(cue));
    out.extend(run.left(SECOND * 3 / 2 / BLOCK));
    run.apply(Command::LeaveLoop(cue));
    out.extend(run.left(SECOND * 2 / BLOCK));
    for frame in (0..SECOND * 4).step_by(997) {
        assert_eq!(out[frame], sample(frame), "{frame}");
    }
}

#[test]
fn r149_one_go_leaves_every_loop_that_is_left() {
    let mut rig = Rig::new();
    two_loops(&mut rig, fl_model::Then::AtGo);
    let next = rig.cue(SECOND);
    let mut run = rig.start();
    run.go();
    let mut out = run.left(SECOND * 5 / 2 / BLOCK);
    run.go();
    out.extend(run.left(SECOND * 5 / BLOCK));
    // The pass from 1 s ends at 3 s of sound; the rest is heard once.
    for frame in (SECOND * 3..SECOND * 7).step_by(997) {
        assert_eq!(out[frame], sample(frame - SECOND), "{frame}");
    }
    assert_eq!(run.state().voices[0].cue, next, "it entered");
}

#[test]
fn r147_a_voice_goes_on_in_another_device_in_its_second_loop() {
    let mut rig = Rig::new();
    rig.backend.add_device("other", 2);
    let main = rig.show.outputs[0].id;
    let cue = two_loops(&mut rig, fl_model::Then::Nothing);
    let mut run = rig.start();
    run.go();
    run.apply(Command::LeaveLoop(cue));
    // 0 to 4, and half a second of another pass.
    let heard = SECOND * 9 / 2 / BLOCK;
    run.left(heard);
    let mut patch = fl_model::Patch::default();
    let route = fl_model::Route {
        device: crate::support::device_ref("other"),
        channels: vec![0, 1],
    };
    patch.set(main, Some(route));
    run.director.set_patch(patch, run.now);
    run.settle();
    let mut out = channel(&run.hear("other", SECOND / BLOCK), 0, 2);
    let at = |frame: usize| frame - heard * BLOCK;
    assert_eq!(out[at(SECOND * 5 + 7)], sample(SECOND * 3 + 7));
    run.apply(Command::LeaveLoop(cue));
    out.extend(channel(&run.hear("other", SECOND / BLOCK), 0, 2));
    assert_eq!(out[at(SECOND * 6 + 7)], sample(SECOND * 4 + 7));
}

#[test]
fn r40_moving_in_a_cue_with_a_loop() {
    use fl_engine::director::Looping;
    let mut rig = Rig::new();
    let main = rig.show.outputs[0].id;
    let cue = looped_cue(&mut rig, &[main]);
    let mut run = rig.start();
    run.go();
    run.left(5);
    run.apply(seek(cue, 3.0));
    run.settle();
    assert_eq!(run.state().voices[0].looping, Looping::No);
    run.apply(seek(cue, 0.5));
    run.settle();
    assert_eq!(run.state().voices[0].looping, Looping::Yes);
    let out = run.left(SECOND * 2 / BLOCK);
    assert_eq!(out[SECOND * 3 / 2], sample(SECOND));
}

#[test]
fn a_loop_goes_on_in_another_device_and_leaves_with_the_same_pass() {
    // The second one starts there when the pass is already over.
    for heard in [210, 270] {
        let mut rig = Rig::new();
        rig.backend.add_device("other", 2);
        let main = rig.show.outputs[0].id;
        let cue = looped_cue(&mut rig, &[main]);
        let mut run = rig.start();
        run.go();
        run.left(heard);
        run.apply(Command::LeaveLoop(cue));
        let mut patch = fl_model::Patch::default();
        let route = fl_model::Route {
            device: crate::support::device_ref("other"),
            channels: vec![0, 1],
        };
        patch.set(main, Some(route));
        run.director.set_patch(patch, run.now);
        run.settle();
        let out = channel(&run.hear("other", 400), 0, 2);
        // The time goes on: what sounds is what would sound there.
        let at = |frame: usize| out[frame - heard * BLOCK];
        if heard == 210 {
            assert_eq!(at(SECOND * 3 - 1), sample(SECOND * 2 - 1));
        }
        assert_eq!(at(SECOND * 3 + 7), sample(SECOND * 2 + 7), "{heard}");
    }
}

#[test]
fn r39_a_new_part_is_heard_the_next_time() {
    let mut rig = Rig::new();
    let cue = rig.cue(400);
    let mut run = rig.start();
    run.go();
    run.left(1);
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    if let CueKind::Audio(audio) = &mut new.kind {
        audio.part.from_ms = 10;
    }
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    run.settle();
    assert_eq!(run.left(1)[0], sample(BLOCK), "it goes on");
    run.apply(Command::Play(cue));
    run.settle();
    let from = RATE as usize / 100;
    let out = run.left(3);
    assert!(out.contains(&sample(from + 100)));
    assert_eq!(out[BLOCK], sample(from + BLOCK), "from its new start");
}

#[test]
fn l2_each_output_tells_what_its_device_adds() {
    // The last one is a wrong measurement, and is not told.
    for (frames, told) in [(RATE / 50, Some(20)), (u32::MAX, None)] {
        let mut rig = Rig::new();
        rig.cue(4800);
        let device = DeviceId("main".into());
        rig.backend
            .device(&device)
            .unwrap()
            .set_latency_frames(frames);
        assert_eq!(rig.start().state().outputs[0].delay_ms, told);
    }
}
