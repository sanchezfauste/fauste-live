use fl_engine::clip::Clip;
use fl_engine::reader::{Feed, FeedState, Job, Readers, prepare};

use crate::support::{indexed_wav, sample};

fn job(file: std::path::PathBuf, rate: u32) -> Job {
    Job {
        file,
        rate,
        from_secs: 0.0,
        head_secs: 1,
        whole_secs: 2,
        buffer_secs: 1,
    }
}

/// Plays a clip to its end through a mixer, feeding it.
fn play(clip: Clip, feed: &mut Option<Feed>) -> Vec<f32> {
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
        if let Some(feed) = feed {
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
    assert!(clip.tail.is_none() && feed.is_none());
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
    assert!(feed.is_some());
    assert_eq!(play(clip, &mut feed).len(), 48_000 * 4 * 2);
}

#[test]
fn a_start_in_the_middle_is_exact() {
    let dir = tempfile::tempdir().unwrap();
    let file = indexed_wav(dir.path(), "a.wav", 8000, 30_000);
    let mut job = job(file, 8000);
    job.from_secs = 1.5;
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
        at.from_secs = secs;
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
    let mut feed = feed.unwrap();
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
    let mut threads = Readers::spawn(1).unwrap();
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
