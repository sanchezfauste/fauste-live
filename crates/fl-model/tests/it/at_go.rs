use fl_model::{
    Action, Clears, Command, CueId, CueKind, Event, GroupCue, Mode, NewCue, Notice, StopTarget,
    Then, VoiceId, WaitCue,
};

use crate::support::{Stage, audio, fade, notice, started, started_voice, stop};

const GO: Command = Command::Go { repeat: false };

/// The first cue repeats until GO. It is sounding.
fn repeating(more: Vec<NewCue>) -> (Stage, VoiceId) {
    let mut first = audio("wait");
    first.then = Then::AtGo;
    let mut s = Stage::new([vec![first], more].concat());
    let voice = started_voice(&s.go());
    (s, voice)
}

fn two() -> (Stage, VoiceId) {
    repeating(vec![audio("b"), audio("c")])
}

fn leaves(actions: &[Action], voice: VoiceId) -> bool {
    actions
        .iter()
        .any(|action| matches!(action, Action::LeaveLoop { voice: own, .. } if *own == voice))
}

fn joined(actions: &[Action]) -> Option<VoiceId> {
    actions.iter().find_map(|action| match action {
        Action::Join { voice, .. } => Some(*voice),
        _ => None,
    })
}

#[test]
fn r82_a_chain_ends_at_a_cue_that_repeats() {
    let mut first = audio("a");
    first.then = Then::Continue { after_ms: 0 };
    let mut second = audio("wait");
    second.then = Then::AtGo;
    let mut s = Stage::new(vec![first, second, audio("c")]);
    let ids = s.ids();
    assert_eq!(started(&s.go()), ids[..2]);
    assert_eq!(s.live.standby(), Some(ids[2]));
}

#[test]
fn r83_go_ends_the_pass_and_then_the_next_cue_enters_once() {
    let (mut s, first) = two();
    let ids = s.ids();
    let go = s.go();
    assert!(leaves(&go, first));
    assert!(started(&go).is_empty(), "nothing is heard yet");
    assert_eq!(s.live.standby(), Some(ids[1]));
    assert_eq!(s.live.entering().unwrap().cue, ids[1]);
    let entered = s.event(Event::VoiceEnded(first));
    assert_eq!(started(&entered), [ids[1]]);
    assert_eq!(s.live.standby(), Some(ids[2]));
    assert_eq!(s.live.entering(), None);
}

#[test]
fn r83_another_cue_on_standby_is_fired_at_once_and_the_loop_goes_on() {
    let (mut s, first) = two();
    let ids = s.ids();
    s.apply(Command::Standby(ids[2]));
    let go = s.go();
    assert_eq!(started(&go), [ids[2]]);
    assert!(!leaves(&go, first));
}

#[test]
fn r83_with_nothing_after_it_go_only_ends_it() {
    let (mut s, first) = repeating(vec![]);
    assert!(leaves(&s.go(), first));
    assert_eq!(s.live.entering(), None);
    assert_eq!(s.event(Event::VoiceEnded(first)), []);
    assert_eq!(s.go(), notice(Notice::EndOfList));
}

#[test]
fn r84_another_go_brings_it_in_now_and_once() {
    let (mut s, first) = two();
    let ids = s.ids();
    let voice = joined(&s.go()).unwrap();
    s.wait(100);
    assert_eq!(s.apply(GO), notice(Notice::TooSoon));
    let now = s.go();
    assert_eq!(started(&now), [ids[1]]);
    assert_eq!(started_voice(&now), voice);
    let fades = Action::Stop {
        voice: first,
        fade_ms: 300,
    };
    assert!(now.contains(&fades), "{now:?}");
    assert_eq!(s.live.standby(), Some(ids[2]));
    assert_eq!(started(&s.event(Event::VoiceEnded(first))), []);
}

#[test]
fn r84_a_go_just_after_it_enters_fires_nothing_else() {
    let (mut s, first) = two();
    s.go();
    s.wait(5000);
    s.event(Event::VoiceEnded(first));
    s.wait(100);
    assert_eq!(s.apply(GO), notice(Notice::TooSoon));
}

#[test]
fn r85_with_the_next_one_broken_or_loading_it_goes_on() {
    let (mut s, first) = two();
    let ids = s.ids();
    s.event(Event::MediaBroken(ids[1]));
    assert_eq!(s.go(), notice(Notice::Broken(ids[1])));
    s.event(Event::MediaLoading(ids[1]));
    assert_eq!(s.go(), notice(Notice::Loading(ids[1])));
    // It is as the GO that was given.
    let ready = s.event(Event::MediaReady(ids[1]));
    assert!(leaves(&ready, first) && started(&ready).is_empty());
}

#[test]
fn r85_moving_the_standby_cancels_what_enters() {
    let (mut s, first) = two();
    let ids = s.ids();
    let voice = joined(&s.go()).unwrap();
    assert_eq!(s.apply(Command::StandbyNext), [Action::Unjoin { voice }]);
    assert_eq!(s.event(Event::VoiceEnded(first)), []);
    assert_eq!(s.live.standby(), Some(ids[2]));
}

#[test]
fn r85_back_on_standby_it_is_fired_at_once() {
    let (mut s, _) = two();
    let ids = s.ids();
    s.go();
    s.apply(Command::StandbyNext);
    s.apply(Command::StandbyPrevious);
    assert_eq!(started(&s.go()), [ids[1]]);
}

#[test]
fn r85_every_stop_cancels_what_enters() {
    for how in 0..5 {
        let (mut s, first) = two();
        let ids = s.ids();
        s.go();
        s.wait(1000);
        match how {
            0 => drop(s.apply(Command::StopCue(ids[0]))),
            1 => drop(s.apply(Command::FadeStopAll)),
            2 => drop(s.apply(Command::Panic)),
            3 => drop(s.apply(Command::Play(ids[0]))),
            _ => {
                let mut put_out = fade(ids[0], -120.0, true);
                put_out.name = "out".into();
                s.edit(fl_model::Edit::AddCue {
                    index: 9,
                    cue: put_out,
                });
                let out = *s.ids().last().unwrap();
                s.apply(Command::Play(out));
            }
        }
        assert_eq!(s.live.entering(), None, "{how}");
        assert_eq!(started(&s.event(Event::VoiceEnded(first))), [], "{how}");
        assert_eq!(s.live.standby(), Some(ids[1]), "{how}");
    }
}

#[test]
fn r85_an_edit_of_what_enters_is_taken_and_one_that_removes_it_cancels() {
    let (mut s, first) = two();
    let ids = s.ids();
    let voice = joined(&s.go()).unwrap();
    let edited = s.update(ids[1], |cue| cue.name = "new".into());
    assert_eq!(edited, [Action::Unjoin { voice }]);
    s.edit(fl_model::Edit::AddCue {
        index: 9,
        cue: audio("z"),
    });
    assert_eq!(s.live.entering().unwrap().cue, ids[1]);
    s.edit(fl_model::Edit::RemoveCue(ids[1]));
    assert_eq!(s.live.entering(), None);
    assert_eq!(started(&s.event(Event::VoiceEnded(first))), []);
}

#[test]
fn r86_only_audio_without_a_wait_is_joined() {
    let mut late = audio("late");
    late.wait_ms = 500;
    let (mut s, first) = repeating(vec![late]);
    let ids = s.ids();
    assert_eq!(joined(&s.go()), None);
    assert!(started(&s.event(Event::VoiceEnded(first))).is_empty());
    assert!(started(&s.pass(490)).is_empty());
    assert_eq!(started(&s.pass(10)), [ids[1]]);

    let wait = NewCue::new("w", CueKind::Wait(WaitCue { duration_ms: 1 }));
    let (mut s, first) = repeating(vec![wait, audio("c")]);
    let ids = s.ids();
    assert_eq!(joined(&s.go()), None);
    s.event(Event::VoiceEnded(first));
    assert_eq!(s.live.standby(), Some(ids[2]));
}

#[test]
fn r87_played_from_its_row_the_next_go_does_the_same() {
    let mut first = audio("wait");
    first.then = Then::AtGo;
    let mut s = Stage::new(vec![first, audio("b")]);
    let ids = s.ids();
    s.apply(Command::Standby(ids[1]));
    let voice = started_voice(&s.apply(Command::Play(ids[0])));
    assert!(leaves(&s.go(), voice));
    assert_eq!(started(&s.event(Event::VoiceEnded(voice))), [ids[1]]);
}

#[test]
fn r87_leaving_the_loop_brings_nothing_in() {
    let (mut s, first) = two();
    let ids = s.ids();
    assert!(leaves(&s.apply(Command::LeaveLoop(ids[0])), first));
    assert_eq!(s.event(Event::VoiceEnded(first)), []);
    assert_eq!(started(&s.go()), [ids[1]]);
}

#[test]
fn r87_a_group_does_not_hold_the_go() {
    let mut first = audio("wait");
    first.then = Then::AtGo;
    let mut s = Stage::new(vec![
        first,
        audio("b"),
        NewCue::new(
            "g",
            CueKind::Group(GroupCue {
                cues: vec![CueId(2)],
                order: None,
            }),
        ),
        audio("d"),
    ]);
    let ids = s.ids();
    assert_eq!(ids[0], CueId(2));
    s.apply(Command::Standby(ids[2]));
    assert_eq!(started(&s.go()), [ids[0]]);
    s.apply(Command::Standby(ids[1]));
    assert_eq!(started(&s.go()), [ids[1]]);
}

#[test]
fn r108_after_a_jump_the_target_enters() {
    let (mut s, first) = repeating(vec![
        NewCue::new("j", CueKind::GoTo(fl_model::GoToCue { target: CueId(4) })),
        audio("c"),
    ]);
    let ids = s.ids();
    assert_eq!(ids[2], CueId(4));
    s.go();
    assert_eq!(started(&s.event(Event::VoiceEnded(first))), [ids[2]]);
}

fn clears(panel: bool) -> NewCue {
    let mut cue = audio("new");
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.clears = Some(Clears {
            fade_ms: 1500,
            panel,
        });
    }
    cue
}

/// The voices that are stopped, with their fade.
fn stops(actions: &[Action]) -> Vec<(VoiceId, u32)> {
    let stops = actions.iter().filter_map(|action| match action {
        Action::Stop { voice, fade_ms } => Some((*voice, *fade_ms)),
        _ => None,
    });
    stops.collect()
}

#[test]
fn r92_it_stops_those_of_the_list_and_the_panel_only_if_it_says_so() {
    for panel in [false, true] {
        let mut s = Stage::new(vec![audio("a"), clears(panel)]);
        s.edit(fl_model::Edit::AddButton {
            index: 0,
            cue: audio("bell"),
            page: String::new(),
        });
        let bell = s.live.show().panel[0].cue.id;
        s.event(Event::MediaReady(bell));
        let first = started_voice(&s.go());
        let rings = started_voice(&s.apply(Command::Press(bell)));
        let mut expected = vec![(first, 1500)];
        if panel {
            expected.push((rings, 1500));
        }
        assert_eq!(stops(&s.go()), expected);
    }
}

#[test]
fn r92_those_that_the_same_go_fired_stay() {
    let mut second = audio("b");
    second.then = Then::Continue { after_ms: 100 };
    let mut s = Stage::new(vec![audio("a"), second, clears(false)]);
    let first = started_voice(&s.go());
    s.go();
    assert_eq!(stops(&s.pass(200)), [(first, 1500)]);
}

#[test]
fn r93_nothing_follows_those_that_it_stops_and_what_waits_stays() {
    let mut first = audio("a");
    first.then = Then::Follow { after_ms: 0 };
    let mut waits = audio("w");
    waits.wait_ms = 60_000;
    let mut s = Stage::new(vec![first, audio("b"), waits, clears(false)]);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    s.apply(Command::Standby(ids[2]));
    s.go();
    s.apply(Command::Standby(ids[3]));
    s.go();
    assert_eq!(started(&s.event(Event::VoiceEnded(voice))), []);
    assert_eq!(s.live.timers().len(), 1);
}

#[test]
fn r93_one_that_cannot_sound_stops_nothing() {
    let mut s = Stage::new(vec![audio("a"), clears(false)]);
    let ids = s.ids();
    s.go();
    s.event(Event::MediaBroken(ids[1]));
    assert_eq!(stops(&s.go()), []);
    s.event(Event::MediaReady(ids[1]));
    s.config.engine.max_voices = 1;
    assert_eq!(s.go(), notice(Notice::TooManyVoices(ids[1])));
}

#[test]
fn r92_a_stop_of_all_reaches_the_one_that_enters() {
    let (mut s, first) = repeating(vec![stop(StopTarget::All, 0), audio("c")]);
    s.go();
    let entered = s.event(Event::VoiceEnded(first));
    assert_eq!(entered, notice(Notice::NothingSounding(s.ids()[1])));
    assert_eq!(s.live.mode(), Mode::Rehearsal);
}
