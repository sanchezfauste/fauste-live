//! Pre-listen (spec §4.16), on what is heard.

use fl_engine::director::EngineNotice;
use fl_engine::listen::ListenNotice;
use fl_model::{Command, CueId, Edit, Level, Route};

use crate::support::{BLOCK, RATE, Rig, Running, channel, device_ref, sample};

fn route(device: &str, channels: &[u16]) -> Option<Route> {
    Some(Route {
        device: device_ref(device),
        channels: channels.to_vec(),
    })
}

/// Two cues, the show on `main` and the headphones where it says.
fn rig(headphones: Option<Route>) -> (Rig, [CueId; 2]) {
    let mut rig = Rig::new();
    rig.backend.add_device("phones", 2);
    let cues = [rig.cue(RATE as usize * 4), rig.cue(RATE as usize * 4)];
    rig.config.listen.route = headphones;
    (rig, cues)
}

fn listen(run: &mut Running, cue: Option<CueId>, from: Option<f64>) {
    run.director.listen(cue, from, run.now);
    run.settle();
}

fn is_silent(out: &[f32]) -> bool {
    out.iter().all(|s| *s == 0.0)
}

fn told(run: &Running, wanted: ListenNotice) -> bool {
    run.notices.contains(&EngineNotice::Listen(wanted))
}

fn is_open(run: &Running, device: &str) -> bool {
    run.device(device).is_open()
}

#[test]
fn r58_a_cue_is_heard_in_the_headphones_and_nowhere_else() {
    let (rig, [first, _]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    assert!(!is_open(&run, "phones"), "it is not held");
    listen(&mut run, Some(first), None);
    let state = run.state();
    assert_eq!(state.listening.unwrap().cue, first);
    assert!(state.voices.is_empty(), "it is not a voice of the show");
    assert_eq!(state.standby, Some(first));
    let out = channel(&run.hear("phones", 3), 0, 2);
    assert_eq!(out[..], (0..BLOCK * 3).map(sample).collect::<Vec<_>>());
    assert!(is_silent(&run.left(3)));
    assert!(run.director.take_records().is_empty());
    listen(&mut run, None, None);
    run.hear("phones", 5);
    assert_eq!(run.state().listening, None);
    assert!(!is_open(&run, "phones"));
}

#[test]
fn r58_it_starts_from_any_moment_and_another_takes_its_place() {
    let (rig, [first, second]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    // Two orders before any file arrives.
    run.director.listen(Some(first), None, run.now);
    listen(&mut run, Some(second), Some(2.0));
    assert_eq!(run.state().listening.unwrap().cue, second);
    let out = channel(&run.hear("phones", 2), 0, 2);
    assert_eq!(out[0], sample(RATE as usize * 2));
    listen(&mut run, Some(first), None);
    run.hear("phones", 3);
    let out = channel(&run.hear("phones", 1), 0, 2);
    assert_eq!(out[0], sample(BLOCK * 3), "alone");
}

#[test]
fn r58_it_ends_by_itself() {
    let (rig, [first, _]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    listen(&mut run, Some(first), Some(3.9));
    run.hear("phones", 15);
    assert_eq!(run.state().listening, None);
    assert!(!run.director.is_busy());
}

#[test]
fn r59_without_headphones_there_is_none() {
    let (rig, [first, _]) = rig(None);
    let mut run = rig.start();
    listen(&mut run, Some(first), None);
    assert!(told(&run, ListenNotice::NoHeadphones));
    assert!(is_silent(&run.left(5)));
}

#[test]
fn r59_it_is_refused_where_the_show_sounds() {
    // The output has no assignment: it is on the default device.
    for channels in [&[0, 1][..], &[1, 2], &[1]] {
        let (rig, [first, _]) = rig(route("main", channels));
        let mut run = rig.start();
        listen(&mut run, Some(first), None);
        assert!(told(&run, ListenNotice::Shared), "{channels:?}");
        assert_eq!(run.state().listening, None);
        assert!(is_silent(&run.left(5)));
    }
}

#[test]
fn r59_other_channels_of_the_same_card_serve() {
    let (mut rig, [first, second]) = rig(route("card", &[2, 3]));
    rig.backend.add_device("card", 4);
    let output = rig.show.outputs[0].id;
    rig.route(output, "card", &[0, 1]);
    let mut run = rig.start();
    run.go();
    run.hear("card", 10);
    listen(&mut run, Some(second), None);
    let out = run.hear("card", 2);
    let frames = BLOCK * 2;
    let show: Vec<f32> = (BLOCK * 10..BLOCK * 10 + frames).map(sample).collect();
    assert_eq!(channel(&out, 0, 4), show);
    let phones: Vec<f32> = (0..frames).map(sample).collect();
    assert_eq!(channel(&out, 2, 4), phones);
    // One that stops does not touch the other.
    listen(&mut run, None, None);
    run.hear("card", 5);
    assert_eq!(run.state().voices[0].cue, first);
    assert!(is_open(&run, "card"));
}

#[test]
fn r59_it_ends_when_an_output_takes_its_channel() {
    let (rig, [first, _]) = rig(route("phones", &[0, 1]));
    let output = rig.show.outputs[0].id;
    let mut run = rig.start();
    listen(&mut run, Some(first), None);
    let mut patch = run.director.patch().clone();
    patch.set(output, route("phones", &[1, 0]));
    run.director.set_patch(patch, run.now);
    run.settle();
    assert_eq!(run.state().listening, None);
    assert!(told(&run, ListenNotice::Shared));
    run.hear("phones", 3);
    assert!(is_silent(&run.hear("phones", 3)));
}

#[test]
fn r59_a_lost_device_ends_it_and_the_show_does_not_notice() {
    let (rig, [first, second]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    run.go();
    listen(&mut run, Some(second), None);
    run.hear("phones", 5);
    run.device("phones").unplug();
    run.hear("main", 5);
    assert_eq!(run.state().listening, None);
    assert!(told(&run, ListenNotice::Lost));
    let lost = |notice: &EngineNotice| matches!(notice, EngineNotice::DeviceLost { .. });
    assert!(!run.notices.iter().any(lost), "no output is there");
    assert_eq!(run.state().voices[0].cue, first);
    assert!(!is_silent(&run.left(2)));
}

#[test]
fn r59_headphones_that_are_not_there_are_told() {
    let (rig, [first, _]) = rig(route("nowhere", &[0, 1]));
    let mut run = rig.start();
    listen(&mut run, Some(first), None);
    run.hear("main", 5);
    assert!(told(&run, ListenNotice::Lost));
    assert_eq!(run.state().listening, None);
}

#[test]
fn r60_the_stops_of_the_show() {
    let (rig, [_, second]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    run.go();
    listen(&mut run, Some(second), None);
    run.apply(Command::FadeStopAll);
    run.hear("phones", 5);
    assert!(run.state().listening.is_some());
    run.apply(Command::Panic);
    run.hear("phones", 5);
    assert_eq!(run.state().listening, None);
    // With the file still on its way.
    run.director.listen(Some(second), None, run.now);
    run.apply(Command::Panic);
    run.settle();
    assert_eq!(run.state().listening, None);
    assert!(is_silent(&run.hear("phones", 3)));
}

#[test]
fn r60_a_broken_file_changes_nothing() {
    let (mut rig, _) = rig(route("phones", &[0, 1]));
    let broken = rig.cue_of("/nowhere.wav".into());
    let mut run = rig.start();
    run.go();
    listen(&mut run, Some(broken), None);
    assert_eq!(run.state().listening, None);
    assert_eq!(run.state().voices.len(), 1);
}

#[test]
fn r59_other_headphones_and_a_cue_that_goes_end_it() {
    let (rig, [first, second]) = rig(route("phones", &[0, 1]));
    let mut config = rig.config.clone();
    let mut run = rig.start();
    listen(&mut run, Some(first), None);
    config.listen.route = None;
    run.director.set_config(config.clone());
    assert_eq!(run.state().listening, None);
    config.listen.route = route("phones", &[0, 1]);
    run.director.set_config(config);
    listen(&mut run, Some(second), None);
    run.apply(Command::Edit(Edit::RemoveCue(second)));
    assert_eq!(run.state().listening, None);
}

#[test]
fn r58_it_has_the_level_of_the_cue() {
    let (mut rig, [first, _]) = rig(route("phones", &[0]));
    let cue = std::sync::Arc::make_mut(&mut rig.show.cues[0]);
    if let fl_model::CueKind::Audio(audio) = &mut cue.kind {
        audio.level = Level::OFF;
    }
    let mut run = rig.start();
    listen(&mut run, Some(first), None);
    assert!(run.state().listening.is_some());
    assert!(is_silent(&run.hear("phones", 3)));
}

#[test]
fn r58_headphones_with_another_rate_play_at_its_speed() {
    let (rig, [first, _]) = rig(route("phones", &[0, 1]));
    let mut run = rig.start();
    run.device("phones")
        .set_reported_rates(vec![(16_000, 16_000)]);
    listen(&mut run, Some(first), Some(1.0));
    run.hear("phones", 5);
    let state = run.state().listening.unwrap();
    assert!(!state.loading);
    assert!(state.position_secs > 1.0 && state.position_secs < 1.1);
}
