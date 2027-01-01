use fl_model::{Action, Command, Curve, Edit, Event, Level, Notice, StopTarget};

use crate::support::{Stage, audio, fade, notice, started, started_voice, stop};

/// Cue 0 is audio; the others act on it.
fn stage(others: impl Fn(fl_model::CueId) -> Vec<fl_model::NewCue>) -> Stage {
    let first = crate::support::show(vec![audio("a")]).cues[0].id;
    let mut cues = vec![audio("a")];
    cues.extend(others(first));
    Stage::new(cues)
}

fn faded(actions: &[Action]) -> usize {
    actions
        .iter()
        .filter(|a| matches!(a, Action::Fade { .. }))
        .count()
}

#[test]
fn r10_a_fade_reaches_the_sounding_voice() {
    let mut s = stage(|a| vec![fade(a, -20.0, true)]);
    let voice = started_voice(&s.go());
    assert_eq!(
        s.go(),
        [Action::Fade {
            voice,
            to: Level::new(-20.0),
            duration_ms: 4000,
            curve: Curve::Linear,
            stop: true
        }]
    );
    assert_eq!(s.live.standby(), None);
}

#[test]
fn r10_with_nothing_sounding_it_says_so_and_moves_on() {
    let mut s = stage(|a| vec![fade(a, -20.0, false), audio("b")]);
    let ids = s.ids();
    s.apply(Command::StandbyNext);
    assert_eq!(s.go(), notice(Notice::NothingSounding(ids[1])));
    assert_eq!(s.live.standby(), Some(ids[2]));
}

/// The operator faded it out: it must not come in later.
#[test]
fn r10_a_fade_that_stops_discards_a_cue_that_waits() {
    let mut s = stage(|a| vec![fade(a, -20.0, false), fade(a, -100.0, true)]);
    let ids = s.ids();
    s.update(ids[0], |cue| cue.wait_ms = 30_000);
    s.go();
    // One that does not stop it says that there is nothing to fade.
    assert_eq!(s.go(), notice(Notice::NothingSounding(ids[1])));
    assert_eq!(s.live.timers().len(), 1);
    assert_eq!(s.go(), []);
    assert_eq!(s.live.timers(), []);
    assert_eq!(s.pass(30_000), []);
}

#[test]
fn r10_a_fade_replaces_a_fade() {
    let mut s = stage(|a| vec![fade(a, -100.0, true), fade(a, 0.0, false)]);
    s.go();
    assert_eq!(faded(&s.go()), 1);
    s.wait(1000);
    assert_eq!(faded(&s.apply(Command::Go { repeat: false })), 1);
}

#[test]
fn r10_a_fade_does_not_bring_back_a_stopping_voice() {
    let mut s = stage(|a| vec![fade(a, 0.0, false)]);
    let ids = s.ids();
    s.go();
    s.wait(1000);
    s.apply(Command::FadeStopAll);
    s.wait(500);
    assert_eq!(
        s.apply(Command::Go { repeat: false }),
        notice(Notice::NothingSounding(ids[1]))
    );
}

#[test]
fn a_fade_whose_target_was_deleted_says_so() {
    let mut s = stage(|a| vec![fade(a, 0.0, false)]);
    let ids = s.ids();
    s.edit(Edit::RemoveCue(ids[0]));
    assert_eq!(s.go(), notice(Notice::NothingSounding(ids[1])));
}

#[test]
fn r2_a_stop_cue_stops_its_target() {
    let mut s = stage(|a| vec![audio("b"), stop(StopTarget::Cue(a), 1500)]);
    let voice = started_voice(&s.go());
    s.go();
    assert_eq!(
        s.go(),
        [Action::Stop {
            voice,
            fade_ms: 1500
        }]
    );
}

#[test]
fn r2_a_stop_cue_stops_everything() {
    let mut s = stage(|_| vec![audio("b"), stop(StopTarget::All, 0)]);
    s.go();
    s.go();
    assert_eq!(s.go().len(), 2);
}

#[test]
fn a_slower_stop_does_not_lengthen_a_stop() {
    let mut s = stage(|a| vec![stop(StopTarget::Cue(a), 5000), stop(StopTarget::Cue(a), 0)]);
    let voice = started_voice(&s.go());
    s.wait(1000);
    s.apply(Command::FadeStopAll); // ends in 2 s
    s.wait(400);
    assert_eq!(s.apply(Command::Go { repeat: false }), []);
    s.wait(400);
    assert_eq!(
        s.apply(Command::Go { repeat: false }),
        [Action::Stop { voice, fade_ms: 0 }]
    );
}

#[test]
fn r11_fade_stop_all_uses_the_configured_time() {
    let mut s = Stage::with(2);
    s.config.stop.fade_ms = 700;
    let a = started_voice(&s.go());
    let b = started_voice(&s.go());
    assert_eq!(
        s.apply(Command::FadeStopAll),
        [a, b].map(|voice| Action::Stop {
            voice,
            fade_ms: 700
        })
    );
}

#[test]
fn r31_one_cue_stops_with_a_fade_and_then_at_once() {
    let mut s = Stage::with(3);
    s.go();
    let voice = started_voice(&s.go());
    let (id, standby) = (s.ids()[1], s.live.standby());
    s.config.stop.fade_ms = 700;
    let stop = |fade_ms| vec![Action::Stop { voice, fade_ms }];
    assert_eq!(s.apply(Command::StopCue(id)), stop(700));
    s.wait(100);
    assert_eq!(s.apply(Command::StopCue(id)), stop(0));
    assert_eq!(s.apply(Command::StopCue(id)), vec![]);
    assert_eq!(s.live.standby(), standby);
    let silent = s.ids()[2];
    assert_eq!(s.apply(Command::StopCue(silent)), vec![]);
}

#[test]
fn u61_what_is_left_of_a_stop_is_known() {
    let mut s = Stage::with(2);
    s.config.stop.fade_ms = 1000;
    s.go();
    s.go();
    let left = |s: &Stage, place: usize| s.live.voices()[place].stop_left(s.now);
    assert_eq!((left(&s, 0), s.live.stop_all_left(s.now)), (None, None));
    s.apply(Command::StopCue(s.ids()[0]));
    s.wait(250);
    assert_eq!(left(&s, 0), Some(0.75));
    assert_eq!(left(&s, 1), None);
    assert_eq!(s.live.stop_all_left(s.now), None, "only one stops");
    s.apply(Command::FadeStopAll);
    s.wait(500);
    assert_eq!(left(&s, 0), Some(0.25), "it goes on as it was");
    assert_eq!(left(&s, 1), Some(0.5));
    assert_eq!(s.live.stop_all_left(s.now), Some(0.5));
    s.wait(500);
    assert_eq!(s.live.stop_all_left(s.now), None);
}

#[test]
fn r11_twice_is_a_panic() {
    let mut s = Stage::with(1);
    s.go();
    s.apply(Command::FadeStopAll);
    s.wait(1999);
    assert_eq!(s.apply(Command::FadeStopAll), [Action::SilenceAll]);
}

#[test]
fn r11_twice_after_the_end_is_not_a_panic() {
    let mut s = Stage::with(2);
    let first = started_voice(&s.go());
    s.apply(Command::FadeStopAll);
    s.wait(2000);
    s.event(Event::VoiceEnded(first));
    let second = started_voice(&s.go());
    assert_eq!(
        s.apply(Command::FadeStopAll),
        [Action::Stop {
            voice: second,
            fade_ms: 2000
        }]
    );
}

#[test]
fn r11_twice_with_nothing_sounding_does_nothing() {
    let mut s = Stage::with(1);
    assert_eq!(s.apply(Command::FadeStopAll), []);
    assert_eq!(s.apply(Command::FadeStopAll), []);
}

#[test]
fn r11_fade_stop_all_abandons_a_loading_cue() {
    let mut s = Stage::loading(vec![audio("a")]);
    let id = s.ids()[0];
    s.go();
    s.apply(Command::FadeStopAll);
    assert_eq!(s.event(Event::MediaReady(id)), []);
}

#[test]
fn r12_panic_abandons_a_loading_cue() {
    let mut s = Stage::loading(vec![audio("a")]);
    let id = s.ids()[0];
    s.go();
    assert_eq!(s.apply(Command::Panic), [Action::SilenceAll]);
    assert_eq!(s.event(Event::MediaReady(id)), []);
}

#[test]
fn r12_panic_silences_and_forgets_every_voice() {
    let mut s = Stage::with(2);
    s.go();
    s.go();
    assert_eq!(s.apply(Command::Panic), [Action::SilenceAll]);
    assert!(s.live.voices().is_empty());
}

#[test]
fn r13_neither_moves_the_standby() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.go();
    s.apply(Command::FadeStopAll);
    assert_eq!(s.live.standby(), Some(ids[1]));
    s.apply(Command::Panic);
    assert_eq!(s.live.standby(), Some(ids[1]));
    assert_eq!(started(&s.go()), [ids[1]]);
}
