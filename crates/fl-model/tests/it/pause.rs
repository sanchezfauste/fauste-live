use std::time::Duration;

use fl_model::{
    Action, AudioCue, Command, CueId, CueKind, Duck, Event, Notice, StopTarget, Then, VoiceId,
};

use crate::support::{Stage, audio, fade, notice, started, started_voice, stop};

fn pauses(actions: &[Action]) -> Vec<VoiceId> {
    let paused = actions.iter().filter_map(|action| match action {
        Action::Pause { voice, fade_ms } => {
            assert_eq!(*fade_ms, 200);
            Some(*voice)
        }
        _ => None,
    });
    paused.collect()
}

fn resumes(actions: &[Action]) -> Vec<VoiceId> {
    let resumed = actions.iter().filter_map(|action| match action {
        Action::Resume { voice, .. } => Some(*voice),
        _ => None,
    });
    resumed.collect()
}

fn stops(actions: &[Action]) -> Vec<(VoiceId, u32)> {
    let stops = actions.iter().filter_map(|action| match action {
        Action::Stop { voice, fade_ms } => Some((*voice, *fade_ms)),
        _ => None,
    });
    stops.collect()
}

#[test]
fn r88_one_cue_is_paused_and_goes_on() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    let first = started_voice(&s.go());
    s.go();
    assert_eq!(pauses(&s.apply(Command::PauseCue(ids[0]))), [first]);
    assert!(s.live.voices()[0].paused && !s.live.voices()[1].paused);
    assert_eq!(s.apply(Command::PauseCue(ids[0])), [], "it is already");
    assert_eq!(resumes(&s.apply(Command::ResumeCue(ids[0]))), [first]);
    assert_eq!(s.apply(Command::ResumeCue(ids[0])), []);
}

#[test]
fn r88_what_counts_from_its_start_does_not_wait() {
    let mut first = audio("a");
    first.then = Then::Continue { after_ms: 1000 };
    let mut s = Stage::new(vec![first, audio("b")]);
    let ids = s.ids();
    s.go();
    s.apply(Command::PauseCue(ids[0]));
    assert_eq!(started(&s.pass(1000)), [ids[1]]);
}

#[test]
fn r89_all_that_sounds_and_waits_is_paused_and_is_as_late_as_that() {
    let mut first = audio("a");
    first.then = Then::Continue { after_ms: 1000 };
    let mut s = Stage::new(vec![first, audio("b"), audio("c")]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    s.pass(400);
    assert_eq!(pauses(&s.apply(Command::PauseAll)), [voice]);
    assert!(started(&s.pass(5000)).is_empty());
    let left = s.live.timers()[0].left(s.now);
    assert_eq!(left, Duration::from_millis(600));
    assert_eq!(resumes(&s.apply(Command::ResumeAll)), [voice]);
    assert!(started(&s.pass(590)).is_empty());
    assert_eq!(started(&s.pass(10)), [ids[1]]);
}

#[test]
fn r89_a_go_sounds_and_resumes_nothing() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    let first = started_voice(&s.go());
    s.apply(Command::PauseAll);
    let go = s.go();
    assert_eq!((started(&go), resumes(&go)), (vec![ids[1]], vec![]));
    assert_eq!(resumes(&s.apply(Command::ResumeAll)), [first]);
}

#[test]
fn r89_with_a_paused_loop_go_fires_at_once() {
    let mut first = audio("a");
    first.then = Then::AtGo;
    let mut s = Stage::new(vec![first, audio("b")]);
    let ids = s.ids();
    s.go();
    s.apply(Command::PauseAll);
    assert_eq!(started(&s.go()), [ids[1]]);
}

#[test]
fn r90_a_paused_cue_lowers_no_others() {
    let mut voice = audio("voice");
    if let CueKind::Audio(audio) = &mut voice.kind {
        *audio = AudioCue {
            duck: Some(Duck::default()),
            ..audio.clone()
        };
    }
    let mut s = Stage::new(vec![audio("music"), voice]);
    let ids = s.ids();
    let music = started_voice(&s.go());
    let returns = |actions: Vec<Action>| {
        actions.iter().any(|action| {
            matches!(action, Action::Duck { voice, to, .. } if *voice == music && to.db() == 0.0)
        })
    };
    assert!(!returns(s.go()));
    assert!(returns(s.apply(Command::PauseCue(ids[1]))));
    assert!(!returns(s.apply(Command::ResumeCue(ids[1]))));
}

#[test]
fn r90_the_stops_end_it_in_silence() {
    for how in 0..4 {
        let mut s = Stage::new(vec![audio("a"), stop(StopTarget::Cue(CueId(2)), 3000)]);
        let ids = s.ids();
        assert_eq!(ids[0], CueId(2));
        let voice = started_voice(&s.go());
        s.apply(Command::PauseAll);
        let done = match how {
            0 => s.apply(Command::StopCue(ids[0])),
            1 => s.apply(Command::FadeStopAll),
            2 => s.go(),
            _ => s.apply(Command::Panic),
        };
        if how == 3 {
            assert_eq!(done, [Action::SilenceAll]);
        } else {
            assert_eq!(stops(&done), [(voice, 0)], "{how}");
        }
        assert_eq!(resumes(&s.apply(Command::ResumeAll)), [], "{how}");
    }
}

#[test]
fn r90_a_fade_reaches_it_at_once() {
    for ends in [false, true] {
        let mut s = Stage::new(vec![audio("a"), fade(CueId(2), -20.0, ends)]);
        s.go();
        s.apply(Command::PauseAll);
        let faded = s.go().into_iter().any(
            |action| matches!(action, Action::Fade { duration_ms: 0, stop, .. } if stop == ends),
        );
        assert!(faded);
    }
}

#[test]
fn r90_fired_again_it_starts_from_the_beginning() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    let old = started_voice(&s.go());
    s.apply(Command::PauseAll);
    s.wait(1000);
    let again = s.apply(Command::Play(ids[0]));
    assert_eq!(started(&again), [ids[0]]);
    assert_eq!(stops(&again), [(old, 0)]);
    assert!(!s.live.voices()[0].paused);
}

/// It was at its last instants when it was paused.
#[test]
fn r89_what_follows_one_that_ends_meanwhile_waits_too() {
    let mut first = audio("a");
    first.then = Then::Follow { after_ms: 0 };
    let mut s = Stage::new(vec![first, audio("b")]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    s.apply(Command::PauseAll);
    assert_eq!(s.event(Event::VoiceEnded(voice)), []);
    assert!(started(&s.pass(3000)).is_empty());
    assert_eq!(started(&s.apply(Command::ResumeAll)), [ids[1]]);
}

#[test]
fn r89_what_was_going_to_enter_waits_with_the_one_that_repeats() {
    let mut first = audio("a");
    first.then = Then::AtGo;
    let mut s = Stage::new(vec![first, audio("b")]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    s.go();
    let paused = s.apply(Command::PauseAll);
    assert!(paused.iter().any(|a| matches!(a, Action::Unjoin { .. })));
    let resumed = s.apply(Command::ResumeAll);
    assert!(resumed.iter().any(|a| matches!(a, Action::Join { .. })));
    assert_eq!(started(&s.event(Event::VoiceEnded(voice))), [ids[1]]);
}

#[test]
fn r88_it_works_in_show_and_with_nothing_to_pause() {
    let mut s = Stage::with(1);
    s.apply(Command::SetMode(fl_model::Mode::Show));
    assert_eq!(s.apply(Command::PauseAll), []);
    assert_eq!(s.apply(Command::ResumeAll), []);
    let voice = started_voice(&s.go());
    assert_eq!(pauses(&s.apply(Command::PauseAll)), [voice]);
    assert_eq!(s.go(), notice(Notice::EndOfList));
}
