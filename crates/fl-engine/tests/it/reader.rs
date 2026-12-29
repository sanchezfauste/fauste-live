use fl_engine::clip::Clip;
use fl_engine::reader::{Feed, FeedState, Job, Readers, prepare};

use fl_model::{Channels, Level, Loop, Part, Point};

use crate::support::{indexed_wav, sample, six};

fn job(file: std::path::PathBuf, rate: u32) -> Job {
    Job {
        file,
        rate,
        from_secs: None,
        part: Part::default(),
        repeats: false,
        channels: None,
        head_secs: 1,
        whole_secs: 2,
        buffer_secs: 1,
    }
}

/// Plays a clip to its end through a mixer, feeding it.
fn play(clip: Clip, feeds: &mut [Feed]) -> Vec<f32> {
    use fl_engine::mixer::{Mix, Mixer, Voice};
    let (mut mixer, mut handle) = Mixer::new(2, 4, 1, std::time::Instant::now());
    let pan = Box::new([[1.0, 0.0], [0.0, 1.0]]);
    let (voice, shared) = Voice::new(fl_model::VoiceId(1), clip, 1.0, pan);
    handle.send(Mix::Start(voice)).unwrap();
    let mut all = Vec::new();
    while !shared.ended() {
        let mut out = [0.0; 1000];
        mixer.render(&mut out, 2);
        all.extend_from_slice(&out);
        for feed in feeds.iter_mut() {
            while feed.step() == FeedState::Fed {}
        }
    }
    all.truncate(usize::try_from(shared.position()).unwrap() * 2);
    assert_eq!(shared.starved(), 0);
    all
}

#[test]
fn a_short_file_is_whole_in_memory() {
    let dir = tempfile::tempdir().unwrap();
    let (clip, feed) = prepare(&job(indexed_wav(dir.path(), "a.wav", 8000, 12_000), 8000)).unwrap();
    assert!(clip.tail.is_none() && feed.is_empty());
    assert_eq!(clip.head.len(), 24_000);
    assert_eq!(clip.head[2 * 11_999], sample(11_999));
}

#[test]
fn a_long_file_is_head_plus_tail_and_loses_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 50_001);
    let (clip, mut feed) = prepare(&job(file, 8000)).unwrap();
    assert_eq!(clip.head.len(), 8000 * 2);
    assert_eq!(clip.bytes(), (8000 + 8000) * 2 * 4);
    let out = play(clip, &mut feed);
    assert_eq!(out.len(), 50_001 * 2);
    for (i, frame) in out.chunks(2).enumerate() {
        assert_eq!(frame, [sample(i), -sample(i)], "frame {i}");
    }
}

#[test]
fn another_rate_is_converted_with_the_exact_length() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 44_100, 44_100 * 4);
    let (clip, mut feed) = prepare(&job(file, 48_000)).unwrap();
    assert!(!feed.is_empty());
    assert_eq!(play(clip, &mut feed).len(), 48_000 * 4 * 2);
}

#[test]
fn a_start_in_the_middle_is_exact() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 30_000);
    let mut job = job(file, 8000);
    job.from_secs = Some(1.5);
    let (clip, mut feed) = prepare(&job).unwrap();
    let out = play(clip, &mut feed);
    assert_eq!(out[0], sample(12_000));
    assert_eq!(out.len(), 18_000 * 2);
}

#[test]
fn a_resampled_start_in_the_middle_matches_the_whole() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 44_100, 60_000);
    let mut at = job(file, 48_000);
    let (whole, _) = prepare(&at).unwrap();
    for (secs, frame) in [(0.001, 48), (0.5, 24_000)] {
        at.from_secs = Some(secs);
        let (late, _) = prepare(&at).unwrap();
        for i in 0..2000 {
            let (a, b) = (late.head[i * 2], whole.head[(frame + i) * 2]);
            assert!((a - b).abs() < 1e-3, "{secs} s, frame {i}: {a} {b}");
        }
    }
}

#[test]
fn a_missing_file_is_an_error() {
    assert!(prepare(&job("/nowhere/a.wav".into(), 8000)).is_err());
}

#[test]
fn a_file_that_is_not_audio_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.mp3");
    std::fs::write(&file, b"definitely not audio").unwrap();
    assert!(prepare(&job(file, 8000)).is_err());
}

#[test]
fn a_truncated_file_plays_what_it_has() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 40_000);
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    let (clip, mut feed) = prepare(&job(file, 8000)).unwrap();
    let out = play(clip, &mut feed);
    assert!(out.len() > 19_000 * 2);
    assert_eq!(out[2 * 18_000], sample(18_000));
}

#[test]
fn a_feed_stops_when_the_clip_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 80_000);
    let (clip, feed) = prepare(&job(file, 8000)).unwrap();
    let mut feed = feed.into_iter().next().unwrap();
    assert_eq!(feed.step(), FeedState::Full);
    drop(clip);
    assert_eq!(feed.step(), FeedState::Done);
}

#[test]
fn threads_and_hands_give_the_same() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 10_000);
    let mut by_hand = Readers::by_hand();
    by_hand.submit(7, job(file.clone(), 8000));
    assert!(by_hand.finished().is_empty());
    by_hand.run();
    let hand = by_hand.finished();
    let mut threads = Readers::spawn().unwrap();
    threads.submit(7, job(file, 8000));
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let spawned = loop {
        let done = threads.finished();
        if !done.is_empty() {
            break done;
        }
        assert!(std::time::Instant::now() < limit, "no answer");
        std::thread::yield_now();
    };
    assert_eq!(hand[0].0, spawned[0].0);
    assert_eq!(
        hand[0].1.as_ref().unwrap().head,
        spawned[0].1.as_ref().unwrap().head
    );
}

/// What a cue plays for `frames` frames.
fn part(part: Part, from_secs: Option<f64>, frames: usize) -> (Clip, Vec<f32>) {
    use fl_engine::mixer::{Mix, Mixer, Voice};
    let dir = tempfile::tempdir().unwrap();
    // Four seconds.
    let file = indexed_wav(dir.path(), "a.wav", 8000, 32_000);
    let mut job = job(file, 8000);
    (job.part, job.from_secs) = (part, from_secs);
    let (seen, _) = prepare(&job).unwrap();
    let (clip, mut feeds) = prepare(&job).unwrap();
    let (mut mixer, mut handle) = Mixer::new(2, 4, 1, std::time::Instant::now());
    let pan = Box::new([[1.0, 0.0], [0.0, 1.0]]);
    let (voice, shared) = Voice::new(fl_model::VoiceId(1), clip, 1.0, pan);
    handle.send(Mix::Start(voice)).unwrap();
    let mut left = Vec::new();
    while left.len() < frames {
        let mut out = [0.0; 1000];
        mixer.render(&mut out, 2);
        left.extend(out.iter().step_by(2));
        handle.collect();
        for feed in &mut feeds {
            while feed.step() == FeedState::Fed {}
        }
    }
    assert_eq!(shared.starved(), 0);
    left.truncate(frames);
    (seen, left)
}

#[test]
fn r36_a_part_starts_and_ends_exactly() {
    let wanted = Part {
        from_ms: 500,
        to_ms: Some(1250),
        ..Part::default()
    };
    let (clip, out) = part(wanted, None, 8000);
    assert!(clip.share().is_some(), "it fits whole");
    assert_eq!(clip.place.from, 0.5);
    for (i, s) in out.iter().enumerate() {
        let expected = if i < 6000 { sample(4000 + i) } else { 0.0 };
        assert_eq!(*s, expected, "frame {i}");
    }
}

#[test]
fn r36_the_fades_are_those_of_the_part_wherever_it_starts() {
    let wanted = Part {
        from_ms: 1000,
        fade_in_ms: 1000,
        fade_out_ms: 1000,
        ..Part::default()
    };
    let gain = |at: usize| {
        let rise = (at as f32 - 8000.0) / 8000.0;
        let fall = (32_000.0 - at as f32) / 8000.0;
        rise.min(1.0) * fall.min(1.0)
    };
    for (from, start) in [(None, 8000), (Some(1.5), 12_000), (Some(3.5), 28_000)] {
        let (_, out) = part(wanted.clone(), from, 32_000 - start);
        for (i, s) in out.iter().enumerate() {
            let at = start + i;
            assert!((s - sample(at) * gain(at)).abs() < 1.0e-4, "frame {at}");
        }
    }
}

#[test]
fn r37_the_passes_join_without_a_gap_and_the_rest_follows() {
    // A pass that is kept in memory, and one that is read each time.
    for (loop_from, loop_to) in [(500, 1100), (500, 3000)] {
        let wanted = Part {
            from_ms: 250,
            to_ms: Some(3500),
            fade_in_ms: 1,
            loops: vec![Loop {
                from_ms: loop_from,
                to_ms: loop_to,
                times: Some(3),
            }],
            ..Part::default()
        };
        let at = |ms: u32| ms as usize * 8;
        let pass = at(loop_from)..at(loop_to);
        let expected: Vec<usize> = (at(250)..at(loop_to))
            .chain(pass.clone())
            .chain(pass)
            .chain(at(loop_to)..at(3500))
            .collect();
        let (clip, out) = part(wanted, None, expected.len() + 500);
        assert!(clip.share().is_none());
        for (i, at) in expected.iter().enumerate().skip(8) {
            assert_eq!(out[i], sample(*at), "frame {i}");
        }
        assert!(out[expected.len()..].iter().all(|s| *s == 0.0));
    }
}

#[test]
fn r40_after_the_loop_there_is_none_and_before_its_end_there_is() {
    let wanted = Part {
        loops: vec![Loop {
            from_ms: 1000,
            to_ms: 2000,
            times: Some(2),
        }],
        ..Part::default()
    };
    let (after, _) = part(wanted.clone(), Some(2.0), 10);
    assert!(after.looped.is_none());
    let (inside, out) = part(wanted, Some(1.75), 12_000);
    let span = inside.place.loops[0];
    assert_eq!((span.from, span.to), (1.0, 2.0));
    assert_eq!(out[1999], sample(15_999));
    assert_eq!(out[2000], sample(8000));
    assert_eq!(out[10_000], sample(16_000));
}

#[test]
fn r37_a_loop_up_to_the_end_of_the_file_ends_when_it_is_over() {
    let wanted = Part {
        loops: vec![Loop {
            from_ms: 3000,
            to_ms: 4000,
            times: Some(2),
        }],
        ..Part::default()
    };
    let (_, out) = part(wanted, None, 45_000);
    assert_eq!(out[32_000], sample(24_000));
    assert_eq!(out[39_999], sample(31_999));
    assert!(out[40_000..].iter().all(|s| *s == 0.0));
}

fn turns(from_ms: u32, to_ms: u32, times: u32) -> Loop {
    Loop {
        from_ms,
        to_ms,
        times: Some(times),
    }
}

#[test]
fn r147_several_loops_sound_one_after_another_without_a_gap() {
    // The second one joins the first, and the third is after a while.
    let wanted = Part {
        from_ms: 250,
        to_ms: Some(3500),
        loops: vec![
            turns(500, 1100, 3),
            turns(1100, 1200, 2),
            turns(2000, 3000, 2),
        ],
        ..Part::default()
    };
    let at = |ms: u32| ms as usize * 8;
    let mut expected: Vec<usize> = Vec::new();
    for (from, to) in [
        (250, 1100),
        (500, 1100),
        (500, 1100),
        (1100, 1200),
        (1100, 1200),
        (1200, 3000),
        (2000, 3000),
        (3000, 3500),
    ] {
        expected.extend(at(from)..at(to));
    }
    let (clip, out) = part(wanted.clone(), None, expected.len() + 500);
    let secs = expected.len() as f64 / 8000.0;
    let length = clip.place.length(&|_, _| None).unwrap();
    assert!((length - secs).abs() < 1e-9, "{length}");
    for (i, at) in expected.iter().enumerate() {
        assert_eq!(out[i], sample(*at), "frame {i}");
        let there = clip.place.at((i as f64 + 0.5) / 8000.0, &|_, _| None).secs;
        assert!(
            (there * 8000.0 - *at as f64 - 0.5).abs() < 0.01,
            "{i}: {there}"
        );
    }
    assert!(out[expected.len()..].iter().all(|s| *s == 0.0));
    // Taken to a moment after the first one, only the others are left (R40).
    let (clip, out) = part(wanted, Some(1.5), 20_000);
    assert_eq!(clip.place.loops.len(), 1);
    assert_eq!(out[12_000], sample(16_000));
}

#[test]
fn r53_a_file_that_is_cut_is_found() {
    use fl_engine::whole::{Whole, read_whole};
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 16_000);
    assert_eq!(read_whole(&file, || true), Ok(Whole::Yes));
    assert_eq!(read_whole(&file, || false), Ok(Whole::Stopped));
    let bytes = std::fs::read(&file).unwrap();
    std::fs::write(&file, &bytes[..bytes.len() / 2]).unwrap();
    let whole = read_whole(&file, || true);
    let is_found = matches!(whole, Ok(Whole::Short { secs, says }) if secs < 1.1 && says == 2.0);
    assert!(is_found || whole.is_err(), "{whole:?}");
    std::fs::write(&file, b"nothing").unwrap();
    assert!(read_whole(&file, || true).is_err());
}

fn chosen(left: &[u16], right: &[u16]) -> Option<Channels> {
    Some(Channels {
        left: left.to_vec(),
        right: right.to_vec(),
    })
}

#[test]
fn r50_a_cue_plays_the_channels_it_chooses_also_in_a_loop() {
    let dir = tempfile::tempdir().unwrap();
    let loops = vec![Loop {
        from_ms: 1000,
        to_ms: 2000,
        times: Some(3),
    }];
    for loops in [Vec::new(), loops] {
        let mut job = job(six(dir.path(), 8000, 40_000), 8000);
        job.channels = chosen(&[4], &[2]);
        job.part.loops = loops;
        let (clip, mut feeds) = prepare(&job).unwrap();
        let out = play(clip, &mut feeds);
        assert!(out.len() >= 80_000);
        // From its head, its tail, its passes and what comes after them.
        assert!(out.chunks(2).all(|frame| frame == [0.5, 0.3]));
    }
}

#[test]
fn r50_a_choice_that_the_file_does_not_have_is_the_mix_and_not_silence() {
    let dir = tempfile::tempdir().unwrap();
    let hear = |file: &std::path::Path, channels| {
        let mut job = job(file.to_owned(), 8000);
        job.channels = channels;
        let (clip, mut feeds) = prepare(&job).unwrap();
        play(clip, &mut feeds)
    };
    let file = six(dir.path(), 8000, 40_000);
    let mix = hear(&file, None);
    assert!(mix.iter().all(|sample| *sample > 0.0));
    assert!(hear(&file, chosen(&[6], &[7])) == mix);
    let stereo = indexed_wav(dir.path(), "a.wav", 8000, 8000);
    assert!(hear(&stereo, chosen(&[1], &[0])) == hear(&stereo, None));
}

#[test]
fn r50_a_file_says_how_many_channels_it_has() {
    let dir = tempfile::tempdir().unwrap();
    let said = fl_engine::reader::look(&six(dir.path(), 8000, 40_000)).unwrap();
    assert_eq!((said.secs, said.channels), (Some(5.0), Some(6)));
}

#[test]
fn r144_the_level_that_is_drawn_goes_by_the_place_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let points = [(1000, 0.0), (2000, -20.0), (3000, -100.0)];
    let own = Part {
        loops: vec![Loop {
            from_ms: 500,
            to_ms: 2500,
            times: Some(2),
        }],
        points: points
            .map(|(at_ms, db)| Point {
                at_ms,
                level: Level::new(db),
            })
            .into(),
        ..Part::default()
    };
    let gain = |frame: usize| {
        let secs = frame as f32 / 8000.0;
        match secs {
            s if s < 1.0 => 1.0,
            s if s < 2.0 => 10_f32.powf(-(s - 1.0)),
            s if s < 3.0 => 10_f32.powf(-1.0 - (s - 2.0) * 2.0),
            _ => 0.0,
        }
    };
    // From the start, from the middle, and read ahead or whole in memory.
    for (from, whole_secs) in [(None, 2), (None, 9), (Some(1.5), 2)] {
        let file = indexed_wav(dir.path(), "a.wav", 8000, 32_000);
        let mut job = job(file, 8000);
        (job.part, job.from_secs, job.whole_secs) = (own.clone(), from, whole_secs);
        let (clip, mut feeds) = prepare(&job).unwrap();
        let out = play(clip, &mut feeds);
        let first = (from.unwrap_or(0.0) * 8000.0) as usize;
        let places = (first..20_000).chain(4000..20_000).chain(20_000..32_000);
        assert_eq!(out.len() / 2, places.clone().count());
        for (frame, place) in out.chunks(2).zip(places) {
            let wanted = sample(place) * gain(place);
            assert!((frame[0] - wanted).abs() < 1.0e-4, "{place}: {}", frame[0]);
        }
    }
}
