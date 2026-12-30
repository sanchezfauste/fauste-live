use fl_model::{
    Action, Command, CueId, CueKind, Edit, Event, GroupCue, Mode, NewCue, Notice, StopTarget, Then,
    WaitCue,
};

use crate::support::{Stage, audio, fade, started, started_voice, stop};

fn waits(mut cue: NewCue, wait_ms: u32) -> NewCue {
    cue.wait_ms = wait_ms;
    cue
}

fn then(mut cue: NewCue, then: Then) -> NewCue {
    cue.then = then;
    cue
}

const NOW: Then = Then::Continue { after_ms: 0 };
const AFTER: Then = Then::Follow { after_ms: 0 };

fn group(cues: &[u64]) -> NewCue {
    let cues = cues.iter().map(|id| CueId(*id)).collect();
    NewCue::new("group", CueKind::Group(GroupCue { cues, order: None }))
}

fn starts(actions: &[Action], ids: &[CueId]) -> Vec<usize> {
    let place = |cue: CueId| ids.iter().position(|id| *id == cue).unwrap();
    started(actions).into_iter().map(place).collect()
}

#[test]
fn r41_a_cue_waits_and_the_standby_moves_at_once() {
    let mut s = Stage::new(vec![waits(audio("a"), 500), audio("b")]);
    let ids = s.ids();
    assert_eq!(s.go(), []);
    assert_eq!(s.live.standby(), Some(ids[1]));
    let waiting = s.live.timers();
    assert_eq!(waiting.len(), 1);
    assert_eq!(
        (waiting[0].cue, waiting[0].at - s.now),
        (ids[0], std::time::Duration::from_millis(500))
    );
    assert_eq!(s.pass(490), []);
    assert_eq!(starts(&s.pass(10), &ids), [0]);
    assert_eq!(s.pass(5000), [], "once");
}

/// The interface tells the time after a cue from the wait of the next one.
#[test]
fn r41_what_waits_says_what_it_comes_after() {
    let mut first = audio("a");
    first.then = Then::Continue { after_ms: 1000 };
    let mut s = Stage::new(vec![first, waits(audio("b"), 500)]);
    let ids = s.ids();
    s.go();
    let after = |s: &Stage| s.live.timers().first().map(|w| (w.cue, w.after));
    assert_eq!(after(&s), Some((ids[1], Some(ids[0]))));
    s.pass(1100);
    assert_eq!(after(&s), Some((ids[1], None)));
}

#[test]
fn r41_what_waits_is_stopped_alone() {
    let mut s = Stage::new(vec![waits(audio("a"), 500), waits(audio("b"), 500)]);
    let ids = s.ids();
    s.go();
    s.apply(Command::Go { repeat: false });
    s.wait(300);
    s.apply(Command::Go { repeat: false });
    s.apply(Command::StopCue(ids[0]));
    assert_eq!(starts(&s.pass(2000), &ids), [1]);
}

#[test]
fn r42_continue_counts_from_the_start_and_the_standby_passes_the_chain() {
    let after = Then::Continue { after_ms: 1000 };
    let cues = vec![
        then(audio("a"), after),
        then(waits(audio("b"), 200), NOW),
        audio("c"),
        audio("d"),
    ];
    let mut s = Stage::new(cues);
    let ids = s.ids();
    assert_eq!(starts(&s.go(), &ids), [0]);
    assert_eq!(s.live.standby(), Some(ids[3]));
    assert_eq!(s.pass(1190), []);
    assert_eq!(starts(&s.pass(10), &ids), [1, 2]);
    // GO is accepted as always (R45).
    assert_eq!(starts(&s.apply(Command::Go { repeat: false }), &ids), [3]);
}

#[test]
fn r42_follow_waits_for_the_end() {
    let after = Then::Follow { after_ms: 300 };
    let mut s = Stage::new(vec![then(audio("a"), after), audio("b")]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    assert_eq!(s.live.standby(), None);
    assert_eq!(s.pass(9000), []);
    s.event(Event::VoiceEnded(voice));
    assert_eq!(s.pass(290), []);
    assert_eq!(starts(&s.pass(10), &ids), [1]);
}

#[test]
fn r42_one_that_is_stopped_fires_nothing() {
    let ways = [
        Command::StopCue(CueId(2)),
        Command::Play(CueId(4)),
        Command::Play(CueId(5)),
        Command::Play(CueId(2)),
    ];
    for way in ways {
        let mut s = Stage::new(vec![
            then(audio("a"), AFTER),
            audio("b"),
            stop(StopTarget::Cue(CueId(2)), 100),
            fade(CueId(2), -100.0, true),
        ]);
        let ids = s.ids();
        let voice = started_voice(&s.go());
        s.wait(1000);
        s.apply(way.clone());
        s.wait(3000);
        let mut actions = s.event(Event::VoiceEnded(voice));
        actions.extend(s.pass(2000));
        assert!(starts(&actions, &ids).is_empty(), "{way:?}");
    }
}

#[test]
fn r42_what_is_not_audio_ends_when_its_time_is_over() {
    let wait = NewCue::new("w", CueKind::Wait(WaitCue { duration_ms: 700 }));
    let mut s = Stage::new(vec![
        then(audio("a"), NOW),
        then(wait, AFTER),
        then(fade(CueId(2), -10.0, false), AFTER),
        audio("b"),
    ]);
    let ids = s.ids();
    assert_eq!(starts(&s.go(), &ids), [0]);
    let next = s.live.timers();
    assert_eq!((next.len(), next[0].cue), (1, ids[2]), "what comes is seen");
    assert!(matches!(s.pass(700)[..], [Action::Fade { .. }]));
    // The fade takes four seconds.
    assert_eq!(s.pass(3990), []);
    assert_eq!(starts(&s.pass(10), &ids), [3]);
}

#[test]
fn r43_a_group_fires_its_cues_with_their_waits_and_nothing_after_them() {
    let mut s = Stage::new(vec![
        then(group(&[3, 4]), AFTER),
        then(audio("a"), NOW),
        waits(audio("b"), 400),
        audio("c"),
    ]);
    let ids = s.ids();
    let first = started_voice(&s.go());
    // It fires the first one that is not its own when it ends.
    assert_eq!(s.live.standby(), None);
    let second = s.pass(400);
    assert_eq!(starts(&second, &ids), [2]);
    s.event(Event::VoiceEnded(first));
    assert_eq!(s.pass(1000), []);
    let after = s.event(Event::VoiceEnded(started_voice(&second)));
    assert_eq!(starts(&after, &ids), [3]);
    assert_eq!(s.pass(1000), []);
}

#[test]
fn r43_go_does_not_fire_again_what_a_group_fires() {
    let mut s = Stage::new(vec![
        group(&[3, 5]),
        audio("a"),
        audio("b"),
        audio("c"),
        audio("d"),
    ]);
    let ids = s.ids();
    s.go();
    assert_eq!(s.live.standby(), Some(ids[2]));
}

#[test]
fn r43_go_waits_for_a_group_that_loads() {
    let mut s = Stage::loading(vec![group(&[3, 4]), audio("a"), audio("b")]);
    let ids = s.ids();
    s.go();
    assert_eq!(s.live.waiting(), Some(ids[0]));
    assert_eq!(s.event(Event::MediaReady(ids[1])), []);
    // One that is broken does not hold the rest.
    let actions = s.event(Event::MediaBroken(ids[2]));
    assert_eq!(starts(&actions, &ids), [1]);
    assert!(actions.contains(&Action::Notice(Notice::Broken(ids[2]))));
}

#[test]
fn r44_a_chain_goes_on_past_a_broken_cue_and_waits_for_one_that_loads() {
    let mut s = Stage::new(vec![
        then(audio("a"), NOW),
        then(audio("b"), AFTER),
        then(audio("c"), NOW),
        audio("d"),
    ]);
    let ids = s.ids();
    s.event(Event::MediaBroken(ids[1]));
    s.event(Event::MediaLoading(ids[2]));
    let actions = s.go();
    assert_eq!(starts(&actions, &ids), [0]);
    assert!(actions.contains(&Action::Notice(Notice::Broken(ids[1]))));
    assert_eq!(s.pass(3000), []);
    assert!(s.live.timers()[0].loading);
    assert_eq!(starts(&s.event(Event::MediaReady(ids[2])), &ids), [2, 3]);
}

#[test]
fn r45_the_stops_discard_all_that_waits() {
    for command in [Command::FadeStopAll, Command::Panic] {
        let after = Then::Continue { after_ms: 500 };
        let mut s = Stage::new(vec![
            then(audio("a"), after),
            audio("b"),
            then(audio("c"), AFTER),
            audio("d"),
        ]);
        s.go();
        let second = started_voice(&s.go());
        s.apply(command);
        assert_eq!(s.event(Event::VoiceEnded(second)), []);
        assert_eq!(s.pass(5000), []);
        assert!(s.live.timers().is_empty());
    }
}

#[test]
fn r45_a_stop_of_everything_discards_other_chains_and_not_its_own() {
    let mut s = Stage::new(vec![
        waits(audio("a"), 3000),
        then(stop(StopTarget::All, 0), Then::Continue { after_ms: 100 }),
        audio("b"),
    ]);
    let ids = s.ids();
    s.go();
    s.wait(1000);
    s.apply(Command::Go { repeat: false });
    assert_eq!(starts(&s.pass(9000), &ids), [2]);
}

#[test]
fn r45_a_deleted_cue_is_not_fired() {
    let mut s = Stage::new(vec![waits(audio("a"), 500), audio("b")]);
    let ids = s.ids();
    s.go();
    s.edit(Edit::RemoveCue(ids[0]));
    assert_eq!(s.pass(2000), []);
}

#[test]
fn r46_a_group_that_holds_itself_fires_each_cue_once() {
    let mut s = Stage::new(vec![group(&[2, 3, 4, 4]), group(&[2, 4]), audio("a")]);
    let ids = s.ids();
    assert_eq!(starts(&s.go(), &ids), [2]);
}

#[test]
fn r33_a_play_is_only_that_cue_and_at_once() {
    let mut s = Stage::new(vec![then(waits(audio("a"), 500), NOW), audio("b")]);
    let ids = s.ids();
    s.wait(1000);
    assert_eq!(starts(&s.apply(Command::Play(ids[0])), &ids), [0]);
    assert_eq!(s.pass(3000), []);
}

#[test]
fn r35_in_show_a_chain_goes_on() {
    let mut s = Stage::new(vec![then(audio("a"), NOW), audio("b")]);
    let ids = s.ids();
    s.apply(Command::SetMode(Mode::Show));
    assert_eq!(starts(&s.go(), &ids), [0, 1]);
}

#[test]
fn what_is_coming_is_known_to_prepare_it() {
    let mut s = Stage::new(vec![
        then(audio("a"), Then::Follow { after_ms: 0 }),
        then(audio("b"), NOW),
        audio("c"),
        audio("d"),
    ]);
    let ids = s.ids();
    assert_eq!(s.live.coming(), []);
    s.go();
    assert_eq!(s.live.coming(), ids[1..3]);
}

#[test]
fn r43_a_group_that_was_stopped_fires_nothing_after_it() {
    let mut s = Stage::new(vec![then(group(&[4]), AFTER), audio("next"), audio("a")]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    s.apply(Command::StopCue(ids[2]));
    assert_eq!(s.event(Event::VoiceEnded(voice)), []);
    assert_eq!(s.pass(1000), []);
}

#[test]
fn r45_a_stop_inside_a_group_leaves_what_the_group_fires_later() {
    let mut s = Stage::new(vec![
        group(&[3, 4]),
        stop(StopTarget::Cue(CueId(4)), 0),
        waits(audio("a"), 500),
    ]);
    let ids = s.ids();
    s.go();
    assert_eq!(starts(&s.pass(1000), &ids), [2]);
}
