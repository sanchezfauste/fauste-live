use fl_model::{
    Action, AudioCue, Command, CueId, CueKind, Event, Level, Live, Media, NewCue, Notice, Show,
};

use crate::support::{Stage, audio, notice, show, started, started_voice};

#[test]
fn r4_go_fires_the_standby_and_moves_on() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    assert_eq!(s.live.standby(), Some(ids[0]));
    let actions = s.go();
    assert_eq!(started(&actions), [ids[0]]);
    let Action::Start { level, sends, .. } = &actions[0] else {
        unreachable!()
    };
    assert_eq!(*level, Level::UNITY);
    assert_eq!(sends.len(), 1);
    assert_eq!(s.live.standby(), Some(ids[1]));
    // Different cues overlap.
    assert_eq!(started(&s.go()), [ids[1]]);
    assert_eq!(s.live.voices().len(), 2);
}

#[test]
fn r4_after_the_last_cue_go_only_says_so() {
    let mut s = Stage::with(1);
    s.go();
    assert_eq!(s.live.standby(), None);
    assert_eq!(s.go(), notice(Notice::EndOfList));
}

#[test]
fn r5_a_second_go_too_soon_is_ignored() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.go();
    s.wait(299);
    assert_eq!(
        s.apply(Command::Go { repeat: false }),
        notice(Notice::TooSoon)
    );
    // The ignored one does not start the time again.
    s.wait(1);
    assert_eq!(started(&s.apply(Command::Go { repeat: false })), [ids[1]]);
}

#[test]
fn r5_zero_turns_the_protection_off() {
    let mut s = Stage::with(2);
    s.config.go.min_interval_ms = 0;
    s.go();
    assert_eq!(started(&s.apply(Command::Go { repeat: false })).len(), 1);
}

#[test]
fn r5_a_held_key_counts_once() {
    let mut s = Stage::with(3);
    s.go();
    s.wait(10_000);
    assert_eq!(s.apply(Command::Go { repeat: true }), []);
    assert_eq!(s.live.voices().len(), 1);
}

#[test]
fn r6_choosing_the_standby_changes_no_sound() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.go();
    assert_eq!(s.apply(Command::Standby(ids[2])), []);
    assert_eq!(s.live.standby(), Some(ids[2]));
    assert_eq!(s.apply(Command::StandbyPrevious), []);
    assert_eq!(s.live.standby(), Some(ids[1]));
    s.apply(Command::StandbyNext);
    s.apply(Command::StandbyNext);
    assert_eq!(s.live.standby(), Some(ids[2]), "it stops at the last cue");
    assert_eq!(s.live.voices().len(), 1);
}

#[test]
fn r6_after_the_end_the_up_arrow_returns_to_the_last_cue() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.go();
    s.go();
    s.apply(Command::StandbyNext);
    assert_eq!(s.live.standby(), None);
    s.apply(Command::StandbyPrevious);
    assert_eq!(s.live.standby(), Some(ids[1]));
}

#[test]
fn r7_a_broken_cue_stays_on_standby_however_many_gos() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.event(Event::MediaBroken(ids[0]));
    for _ in 0..5 {
        assert_eq!(s.go(), notice(Notice::Broken(ids[0])));
        assert_eq!(s.live.standby(), Some(ids[0]));
    }
    assert!(s.live.voices().is_empty());
}

#[test]
fn r7_the_arrow_skips_it() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.event(Event::MediaBroken(ids[0]));
    s.go();
    s.apply(Command::StandbyNext);
    assert_eq!(started(&s.apply(Command::Go { repeat: false })), [ids[1]]);
}

#[test]
fn r8_a_loading_cue_sounds_when_it_is_ready() {
    let mut s = Stage::loading(vec![audio("a"), audio("b")]);
    let ids = s.ids();
    assert_eq!(s.live.media(ids[0]), Media::Loading);
    assert_eq!(s.go(), notice(Notice::Loading(ids[0])));
    assert_eq!(s.live.standby(), Some(ids[0]));
    assert_eq!(s.live.waiting(), Some(ids[0]));
    assert_eq!(started(&s.event(Event::MediaReady(ids[0]))), [ids[0]]);
    assert_eq!(s.live.standby(), Some(ids[1]));
    assert_eq!(s.live.waiting(), None);
}

#[test]
fn r8_gos_while_it_loads_never_fire_the_next_cue() {
    let mut s = Stage::loading(vec![audio("a"), audio("b")]);
    let ids = s.ids();
    s.event(Event::MediaReady(ids[1]));
    for _ in 0..4 {
        assert_eq!(s.go(), notice(Notice::Loading(ids[0])));
    }
    assert_eq!(started(&s.event(Event::MediaReady(ids[0]))), [ids[0]]);
    assert_eq!(s.event(Event::MediaReady(ids[0])), [], "only once");
}

#[test]
fn r8_a_go_right_after_it_sounds_is_too_soon() {
    let mut s = Stage::loading(vec![audio("a"), audio("b")]);
    let ids = s.ids();
    s.event(Event::MediaReady(ids[1]));
    s.go();
    s.wait(5000);
    s.event(Event::MediaReady(ids[0]));
    s.wait(100);
    assert_eq!(
        s.apply(Command::Go { repeat: false }),
        notice(Notice::TooSoon)
    );
}

#[test]
fn r8_a_cue_that_turns_out_broken_stays() {
    let mut s = Stage::loading(vec![audio("a"), audio("b")]);
    let ids = s.ids();
    s.go();
    assert_eq!(
        s.event(Event::MediaBroken(ids[0])),
        notice(Notice::Broken(ids[0]))
    );
    assert_eq!(s.live.standby(), Some(ids[0]));
    assert_eq!(s.live.waiting(), None);
    assert_eq!(s.event(Event::MediaReady(ids[0])), [], "it needs a new GO");
}

#[test]
fn r8_another_standby_abandons_it() {
    let mut s = Stage::loading(vec![audio("a"), audio("b")]);
    let ids = s.ids();
    s.go();
    s.apply(Command::StandbyNext);
    assert_eq!(s.event(Event::MediaReady(ids[0])), []);
    // Not even after coming back to it.
    s.event(Event::MediaLoading(ids[0]));
    s.apply(Command::StandbyPrevious);
    assert_eq!(s.event(Event::MediaReady(ids[0])), []);
}

#[test]
fn r9_a_sounding_cue_starts_again() {
    let mut s = Stage::with(1);
    let ids = s.ids();
    let old = started_voice(&s.go());
    s.apply(Command::Standby(ids[0]));
    let actions = s.go();
    assert_eq!(
        actions[0],
        Action::Stop {
            voice: old,
            fade_ms: 0
        }
    );
    assert_ne!(started_voice(&actions), old);
}

#[test]
fn r9_too_many_voices_keep_the_cue_on_standby() {
    let mut s = Stage::with(3);
    s.config.engine.max_voices = 2;
    let ids = s.ids();
    let first = started_voice(&s.go());
    s.go();
    assert_eq!(s.go(), notice(Notice::TooManyVoices(ids[2])));
    assert_eq!(s.live.standby(), Some(ids[2]));
    s.event(Event::VoiceEnded(first));
    assert_eq!(started(&s.go()), [ids[2]]);
}

#[test]
fn r9_starting_again_works_at_full_capacity() {
    let mut s = Stage::with(1);
    s.config.engine.max_voices = 1;
    let ids = s.ids();
    s.go();
    s.apply(Command::Standby(ids[0]));
    assert_eq!(started(&s.go()), [ids[0]]);
}

#[test]
fn r14_opening_a_show_sounds_nothing() {
    let show = show(vec![audio("a"), audio("b")]);
    let ids: Vec<_> = show.cues.iter().map(|c| c.id).collect();
    let live = Live::new(show.clone(), Some(ids[1]));
    assert_eq!(live.standby(), Some(ids[1]));
    assert!(live.voices().is_empty());
    // A standby that is not in the show: the first cue.
    let other = Live::new(show, Some(fl_model::CueId(999)));
    assert_eq!(other.standby(), Some(ids[0]));
    // Loading the files afterwards starts nothing either.
    let mut s = Stage::loading(vec![audio("a")]);
    let id = s.ids()[0];
    assert_eq!(s.event(Event::MediaReady(id)), []);
}

/// Otherwise an operator who insists on GO after a failure in the last cue
/// would start the show again.
#[test]
fn p6_a_show_that_had_ended_comes_back_ended() {
    let mut show = Show::new("Test");
    let file = std::path::PathBuf::from("a.wav");
    let first = show.push(NewCue::new("", CueKind::Audio(AudioCue::new(file, &show))));
    let resumed = |standby| Live::resume(show.clone(), standby).standby();
    assert_eq!(resumed(None), None);
    assert_eq!(resumed(Some(first)), Some(first));
    // One that is not there says nothing about where the show was.
    assert_eq!(resumed(Some(CueId(99))), Some(first));
}
