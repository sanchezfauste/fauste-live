use std::sync::Arc;
use std::time::Instant;

use assert_no_alloc::assert_no_alloc;
use fc_dsp::ramp::Curve;
use fl_engine::clip::{Clip, Looped, Tail};
use fl_engine::mixer::{Mix, Mixer, MixerHandle, Pan, Shared, Voice};
use fl_model::VoiceId;

use crate::support::channel;

const DECLICK: u32 = 10;

struct Desk {
    mixer: Mixer,
    handle: MixerHandle,
    channels: usize,
}

fn stereo() -> Pan {
    Box::new([[1.0, 0.0], [0.0, 1.0]])
}

/// Left 1, right −1, for `frames` frames.
fn ones(frames: usize) -> Clip {
    Clip::whole([1.0, -1.0].repeat(frames))
}

/// Left counts from 1.
fn counting(from: usize, frames: usize) -> Vec<f32> {
    (from..from + frames)
        .flat_map(|i| [(i + 1) as f32, 0.0])
        .collect()
}

fn long(head: std::sync::Arc<[f32]>, tail: Tail) -> Clip {
    let mut clip = Clip::whole(Vec::new());
    clip.head = head;
    clip.tail = Some(tail);
    clip
}

impl Desk {
    fn new(channels: usize, voices: usize) -> Self {
        let (mixer, handle) = Mixer::new(channels, voices, DECLICK, Instant::now());
        Self {
            mixer,
            handle,
            channels,
        }
    }

    fn send(&mut self, mix: Mix) {
        self.handle.send(mix).unwrap();
    }

    fn start(&mut self, id: u64, clip: Clip) -> Arc<Shared> {
        let (voice, shared) = Voice::new(VoiceId(id), clip, 1.0, stereo());
        self.send(Mix::Start(voice));
        shared
    }

    fn render(&mut self, frames: usize) -> Vec<f32> {
        let mut out = vec![9.0; frames * self.channels];
        assert_no_alloc(|| self.mixer.render(&mut out, self.channels));
        self.handle.collect();
        out
    }

    fn left(&mut self, frames: usize) -> Vec<f32> {
        channel(&self.render(frames), 0, self.channels)
    }
}

fn level(voice: u64, to: f32, frames: u32, stop: bool) -> Mix {
    Mix::Level {
        voice: VoiceId(voice),
        to,
        frames,
        curve: Curve::Linear,
        stop,
    }
}

#[test]
fn a_voice_plays_every_sample_once() {
    let mut desk = Desk::new(2, 4);
    let shared = desk.start(1, Clip::whole(counting(0, 1000)));
    let mut all = Vec::new();
    for block in [1, 7, 300, 600, 200] {
        all.extend(desk.left(block));
    }
    let expected: Vec<f32> = (1..=1000).map(|i| i as f32).collect();
    assert_eq!(all[..1000], expected);
    assert!(all[1000..].iter().all(|s| *s == 0.0));
    assert!(shared.ended());
    assert!(shared.started().is_some());
    assert_eq!(shared.position(), 1000);
    assert_eq!(shared.starved(), 0);
}

#[test]
fn the_head_and_the_tail_join_without_a_gap() {
    let mut desk = Desk::new(2, 4);
    let (mut writer, end, tail) = Tail::new(1000);
    for s in counting(100, 500) {
        writer.push(s).unwrap();
    }
    end.reach(false);
    let shared = desk.start(1, long(counting(0, 100).into(), tail));
    let out = desk.left(700);
    let expected: Vec<f32> = (1..=600).map(|i| i as f32).collect();
    assert_eq!(out[..600], expected);
    assert!(shared.ended());
}

#[test]
fn voices_add_up() {
    let mut desk = Desk::new(2, 4);
    desk.start(1, ones(100));
    desk.start(2, ones(50));
    let out = desk.render(100);
    assert_eq!((out[0], out[1]), (2.0, -2.0));
    assert_eq!(out[2 * 60], 1.0);
    assert_eq!(desk.handle.take_peaks(), [2.0, 2.0]);
    assert_eq!(desk.handle.take_peaks(), [0.0, 0.0]);
}

#[test]
fn each_voice_tells_its_own_level_with_its_fades() {
    let mut desk = Desk::new(2, 4);
    let loud = desk.start(1, ones(1000));
    let faded = desk.start(2, ones(1000));
    desk.send(level(2, 0.25, 1, false));
    desk.render(100);
    assert_eq!(loud.take_peaks(), [1.0; 2]);
    faded.take_peaks();
    desk.render(100);
    assert_eq!(faded.take_peaks(), [0.25; 2]);
    assert_eq!(faded.take_peaks(), [0.0; 2]);
}

#[test]
fn a_fade_starts_from_the_level_of_the_moment() {
    let mut desk = Desk::new(2, 4);
    desk.start(1, ones(10_000));
    desk.send(level(1, 0.0, 100, false));
    assert_eq!(desk.left(50)[49], 0.51);
    desk.send(level(1, 1.0, 100, false));
    let out = desk.left(101);
    assert!((out[0] - 0.5).abs() < 1e-6);
    assert_eq!(out[100], 1.0);
}

#[test]
fn a_fade_that_stops_ends_the_voice_without_a_click() {
    let mut desk = Desk::new(2, 4);
    let shared = desk.start(1, ones(10_000));
    desk.send(level(1, 0.5, 100, true));
    let out = desk.left(300);
    assert_eq!(out[100], 0.5);
    assert!(out.windows(2).all(|w| (w[0] - w[1]).abs() < 0.06));
    assert_eq!(out[100 + DECLICK as usize], 0.0);
    assert!(shared.ended());
}

#[test]
fn a_new_fade_cancels_the_stop_of_the_previous_one() {
    let mut desk = Desk::new(2, 4);
    let shared = desk.start(1, ones(10_000));
    desk.send(level(1, 0.0, 100, true));
    desk.left(50);
    desk.send(level(1, 1.0, 10, false));
    assert_eq!(desk.left(500)[499], 1.0);
    assert!(!shared.ended());
}

#[test]
fn a_stop_during_a_fade_only_goes_down() {
    let mut desk = Desk::new(2, 4);
    let shared = desk.start(1, ones(10_000));
    let stop = |frames| Mix::Stop {
        voice: VoiceId(1),
        frames,
    };
    desk.send(level(1, 0.2, 200, false));
    desk.send(stop(100));
    desk.left(20);
    desk.send(stop(5000)); // slower: nothing changes
    let out = desk.left(80);
    assert!(out.windows(2).all(|w| w[1] < w[0]));
    assert!(out[79] < 0.02);
    assert_eq!(desk.left(10), [0.0; 10]);
    assert!(shared.ended());
}

#[test]
fn silence_ends_every_voice_within_the_declick() {
    let mut desk = Desk::new(2, 64);
    let voices: Vec<_> = (0..64).map(|id| desk.start(id, ones(100_000))).collect();
    // The queue holds many other commands.
    for id in 0..64 {
        desk.send(level(id, 0.9, 50_000, false));
    }
    desk.left(100);
    desk.send(Mix::Silence);
    let out = desk.left(100);
    assert!(out[DECLICK as usize..].iter().all(|s| *s == 0.0));
    assert!(out[1] > 0.0, "it is not a click");
    assert!(voices.iter().all(|v| v.ended()));
}

#[test]
fn a_mono_output_gets_both_sides_at_half() {
    let mut desk = Desk::new(4, 4);
    let clip = Clip::whole([1.0, 0.5].repeat(50));
    // Channel 3 is a mono output; channels 1 and 2 a stereo one.
    let pan = Box::new([[1.0, 0.0], [0.0, 1.0], [0.5, 0.5], [0.0, 0.0]]);
    let (voice, _) = Voice::new(VoiceId(1), clip, 1.0, pan);
    desk.send(Mix::Start(voice));
    assert_eq!(desk.render(1), [1.0, 0.5, 0.75, 0.0]);
}

#[test]
fn a_new_pan_is_reached_without_a_jump() {
    let mut desk = Desk::new(2, 4);
    desk.start(1, ones(10_000));
    desk.left(10);
    let pan = |left| Mix::Pan {
        voice: VoiceId(1),
        frames: 0,
        pan: Box::new([[left, 0.0], [0.0, 1.0]]),
    };
    desk.send(pan(0.0));
    let mut out = desk.left(5);
    desk.send(pan(1.0)); // in the middle of the way
    out.extend(desk.left(30));
    assert!(
        out.windows(2).all(|w| (w[0] - w[1]).abs() < 0.11),
        "{out:?}"
    );
    assert!((out[5] - 0.5).abs() < 0.01);
    assert_eq!(out[34], 1.0);
}

#[test]
fn a_starved_voice_is_silent_counts_and_goes_on() {
    let mut desk = Desk::new(2, 4);
    let (mut writer, end, tail) = Tail::new(1000);
    let shared = desk.start(1, long(counting(0, 10).into(), tail));
    let out = desk.left(20);
    assert_eq!((out[9], out[10]), (10.0, 0.0));
    assert_eq!(shared.starved(), 1);
    assert!(!shared.ended());
    for s in counting(10, 5) {
        writer.push(s).unwrap();
    }
    end.reach(false);
    assert_eq!(desk.left(6), [11.0, 12.0, 13.0, 14.0, 15.0, 0.0]);
    assert!(shared.ended());
}

#[test]
fn a_starved_voice_can_be_stopped() {
    let mut desk = Desk::new(2, 4);
    let (_writer, _end, tail) = Tail::new(1000);
    let clip = long([].into(), tail);
    let shared = desk.start(1, clip);
    desk.left(20);
    desk.send(Mix::Silence);
    desk.left(20);
    assert!(shared.ended());
}

#[test]
fn an_empty_clip_ends_at_once() {
    let mut desk = Desk::new(2, 4);
    let empty = desk.start(1, Clip::whole(vec![]));
    let one = desk.start(2, ones(1));
    assert_eq!(desk.left(4), [1.0, 0.0, 0.0, 0.0]);
    assert!(empty.ended() && one.ended());
}

#[test]
fn a_delayed_start_is_exact() {
    let mut desk = Desk::new(2, 4);
    let (voice, _) = Voice::new(VoiceId(1), Clip::whole(counting(0, 9)), 1.0, stereo());
    desk.send(Mix::Start(voice.delayed(300)));
    let mut out = desk.left(290);
    out.extend(desk.left(20));
    assert!(out[..300].iter().all(|s| *s == 0.0));
    assert_eq!(out[300..303], [1.0, 2.0, 3.0]);
}

#[test]
fn skipped_frames_are_not_heard() {
    let mut desk = Desk::new(2, 4);
    let (mut writer, end, tail) = Tail::new(1000);
    for s in counting(10, 100) {
        writer.push(s).unwrap();
    }
    end.reach(false);
    let clip = long(counting(0, 10).into(), tail);
    let (voice, shared) = Voice::new(VoiceId(1), clip, 1.0, stereo());
    desk.send(Mix::Start(voice.skipping(50)));
    assert_eq!(desk.left(2), [51.0, 52.0]);
    desk.left(100);
    assert!(shared.ended());
}

#[test]
fn a_voice_too_many_is_given_back() {
    let mut desk = Desk::new(2, 1);
    desk.start(1, ones(100));
    let second = desk.start(2, ones(100));
    assert_eq!(desk.left(1), [1.0]);
    assert!(second.ended());
    assert!(second.started().is_none());
}

/// Every command, voices that end inside, and nobody who frees: the helper
/// checks that no block allocates or frees.
#[test]
fn rendering_never_allocates() {
    let mut desk = Desk::new(2, 8);
    for round in 0..200_u64 {
        for id in 0..4 {
            desk.start(round * 10 + id, ones(30 * (id as usize + 1)));
        }
        desk.send(level(round * 10, 0.1, 5, true));
        desk.send(Mix::Pan {
            voice: VoiceId(round * 10 + 1),
            frames: 0,
            pan: stereo(),
        });
        desk.send(Mix::Pan {
            voice: VoiceId(999_999),
            frames: 0,
            pan: stereo(),
        });
        desk.send(Mix::Stop {
            voice: VoiceId(round * 10 + 2),
            frames: 3,
        });
        if round % 3 == 0 {
            desk.send(Mix::Silence);
        }
        desk.render(64);
    }
}

#[test]
fn a_full_return_queue_frees_nothing_on_the_callback() {
    let mut desk = Desk::new(2, 4);
    for id in 0..6000 {
        desk.start(id, ones(1));
        let mut out = [0.0; 4];
        // Without `collect`, as when the director is late.
        assert_no_alloc(|| desk.mixer.render(&mut out, 2));
        if id % 5000 == 4999 {
            desk.handle.collect();
        }
    }
}

#[test]
fn a_voice_that_is_let_go_ends_by_itself_and_its_place_is_taken_smoothly() {
    let mut desk = Desk::new(2, 4);
    let old = desk.start(1, ones(1000));
    desk.render(50);
    desk.send(Mix::Release { voice: VoiceId(1) });
    let (new, shared) = Voice::new(VoiceId(1), ones(1000), 1.0, stereo());
    desk.send(Mix::Start(new.rising(DECLICK)));
    let out = channel(&desk.render(50), 0, 2);
    // One falls while the other rises.
    assert!(out.iter().all(|s| (*s - 1.0).abs() < 0.11), "{out:?}");
    assert!(old.ended() && !shared.ended());
    // What comes next is for the new one.
    desk.send(Mix::Stop {
        voice: VoiceId(1),
        frames: 0,
    });
    desk.render(50);
    assert!(shared.ended());
}

/// Counts up to 25, then passes of 15 to 25, and after it from 26 on.
fn looping(times: Option<u32>) -> Clip {
    let mut samples = counting(0, 25);
    for _ in 0..9 {
        samples.extend(counting(14, 11));
    }
    let mut clip = Clip::whole(samples);
    clip.looped = Some(Looped {
        next_end: 25,
        pass: 11,
        times,
        after: Box::new(Clip::whole(counting(25, 20))),
    });
    clip
}

fn heard(desk: &mut Desk, frames: usize) -> Vec<f32> {
    channel(&desk.render(frames), 0, 2)
}

#[test]
fn r38_a_loop_is_left_at_the_end_of_its_pass_and_not_before() {
    let mut desk = Desk::new(2, 1);
    let shared = desk.start(1, looping(None));
    let mut out = heard(&mut desk, 30);
    desk.send(Mix::Leave {
        voice: VoiceId(1),
        from: 30,
        all: false,
    });
    out.extend(heard(&mut desk, 60));
    let passes = (1..=25).chain(15..=25).chain(26..=45);
    let expected: Vec<f32> = passes.map(|i| i as f32).collect();
    assert_eq!(out[..56], expected);
    assert!(out[56..].iter().all(|s| *s == 0.0));
    assert_eq!(shared.left(0), Some(36));
    assert!(shared.ended());
    assert_eq!(shared.starved(), 0);
}

#[test]
fn r37_a_loop_with_passes_leaves_by_itself() {
    let mut desk = Desk::new(2, 1);
    desk.start(1, looping(Some(3)));
    let out = heard(&mut desk, 100);
    let passes = (1..=25).chain(15..=25).chain(15..=25).chain(26..=45);
    let expected: Vec<f32> = passes.map(|i| i as f32).collect();
    assert_eq!(out[..expected.len()], expected);
}

#[test]
fn a_voice_that_skips_into_a_loop_counts_its_passes() {
    let mut desk = Desk::new(2, 1);
    let (voice, _) = Voice::new(VoiceId(1), looping(Some(2)), 1.0, stereo());
    desk.send(Mix::Start(voice.skipping(38)));
    assert_eq!(heard(&mut desk, 3), [28.0, 29.0, 30.0]);
}

#[test]
fn r147_two_loops_that_end_in_the_same_block_free_nothing_there() {
    // Up to 5; 3 to 5 again; then 6 to 10, and 8 to 10 again; and from 11.
    let looped = |samples: Vec<f32>, next_end, pass, after| {
        let mut clip = Clip::whole(samples);
        clip.looped = Some(Looped {
            next_end,
            pass,
            times: Some(2),
            after: Box::new(after),
        });
        clip
    };
    let second = [counting(5, 5), counting(7, 3), counting(7, 3)].concat();
    let second = looped(second, 5, 3, Clip::whole(counting(10, 20)));
    let first = [counting(0, 5), counting(2, 3), counting(2, 3)].concat();
    let mut desk = Desk::new(2, 1);
    let shared = desk.start(1, looped(first, 5, 3, second));
    let out = heard(&mut desk, 30);
    let expected = [
        counting(0, 5),
        counting(2, 3),
        counting(5, 5),
        counting(7, 3),
        counting(10, 14),
    ]
    .concat();
    assert_eq!(out, channel(&expected, 0, 2));
    assert_eq!((shared.left(0), shared.left(1)), (Some(8), Some(16)));
    assert_eq!(shared.left(2), None);
}
