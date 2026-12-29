//! What is projected (spec of phase 9, §4.1).

use std::time::Duration;

use fl_model::{
    AtEnd, AudioCue, Clears, Command, CueId, CueKind, Edit, Event, GroupCue, InOrder, Live, Mode,
    NewCue, Notice, Picture, Screen, ScreenText, Show, Shown, StillCue, StopTarget, TextPlace,
    VoiceId,
};

use crate::support::{Stage, audio, fade, notice, show, started, started_voice, stop};

fn picture(fade_ms: u32) -> NewCue {
    let file = Some("a.png".into());
    let still = StillCue {
        file,
        fade_ms,
        ..StillCue::default()
    };
    NewCue::new("picture", CueKind::Still(still))
}

fn black(fade_ms: u32) -> NewCue {
    let still = StillCue {
        fade_ms,
        ..StillCue::default()
    };
    NewCue::new("black", CueKind::Still(still))
}

fn video(fade_ms: u32, at_end: AtEnd) -> NewCue {
    let mut audio = AudioCue::new("a.mp4".into(), &Show::new("x"));
    audio.picture = Some(Picture {
        fade_ms,
        at_end,
        ..Picture::default()
    });
    NewCue::new("video", CueKind::Audio(audio))
}

fn seen(s: &Stage) -> Option<(CueId, Option<VoiceId>)> {
    let shown = s.live.screen().shown?;
    Some((shown.cue, shown.voice))
}

#[test]
fn r114_it_begins_in_black() {
    let s = Stage::new(vec![picture(0)]);
    assert_eq!(s.live.screen(), Screen::default());
    assert_eq!(s.live.screen().shown, None);
}

#[test]
fn r115_a_picture_stays_until_another_thing_takes_its_place() {
    let mut s = Stage::new(vec![picture(500), audio("a"), picture(0), black(700)]);
    let ids = s.ids();
    assert_eq!(s.go(), [], "nothing sounds");
    assert_eq!(seen(&s), Some((ids[0], None)));
    assert_eq!(s.live.screen().fade_ms, 500);
    let first = s.live.screen().serial;
    s.go();
    assert_eq!(s.live.screen().serial, first, "a sound does not touch it");
    s.go();
    assert_eq!(seen(&s), Some((ids[2], None)));
    assert!(s.live.screen().serial > first);
    s.go();
    assert_eq!((seen(&s), s.live.screen().fade_ms), (None, 700));
    let last = s.live.screen().serial;
    s.apply(Command::Black);
    assert_eq!(s.live.screen().serial, last, "it was black already");
}

#[test]
fn r115_it_ends_at_once_for_what_follows_it() {
    let mut first = picture(3000);
    first.then = fl_model::Then::Follow { after_ms: 0 };
    let mut s = Stage::new(vec![first, audio("a")]);
    let ids = s.ids();
    assert_eq!(started(&s.go()), [ids[1]]);
    assert_eq!(seen(&s), Some((ids[0], None)));
}

#[test]
fn r116_a_video_is_seen_from_when_its_sound_starts() {
    let mut second = video(300, AtEnd::Black);
    second.wait_ms = 1000;
    let mut s = Stage::new(vec![picture(0), second]);
    let ids = s.ids();
    s.go();
    s.go();
    assert_eq!(seen(&s), Some((ids[0], None)), "it waits");
    let voice = started_voice(&s.pass(1000));
    assert_eq!(seen(&s), Some((ids[1], Some(voice))));
    assert_eq!(s.live.screen().fade_ms, 300);
    let serial = s.live.screen().serial;
    s.apply(Command::PauseAll);
    s.apply(Command::ResumeAll);
    assert_eq!(s.live.screen().serial, serial, "it is the same one");
}

#[test]
fn r116_one_that_starts_again_is_seen_from_its_start() {
    let mut s = Stage::new(vec![video(0, AtEnd::Black)]);
    let id = s.ids()[0];
    let first = started_voice(&s.go());
    let before = s.live.screen().serial;
    s.wait(1000);
    let second = started_voice(&s.apply(Command::Play(id)));
    assert_ne!(first, second);
    assert_eq!(seen(&s), Some((id, Some(second))));
    assert!(s.live.screen().serial > before);
    s.event(Event::VoiceEnded(first));
    assert_eq!(seen(&s), Some((id, Some(second))), "the old one is nobody");
}

#[test]
fn r117_a_video_that_ends_gives_way_to_black_or_stays() {
    for at_end in [AtEnd::Black, AtEnd::Stay] {
        let mut s = Stage::new(vec![video(400, at_end), picture(0)]);
        let ids = s.ids();
        let voice = started_voice(&s.go());
        let serial = s.live.screen().serial;
        s.event(Event::VoiceEnded(voice));
        if at_end == AtEnd::Stay {
            assert_eq!(seen(&s), Some((ids[0], None)));
            assert_eq!(s.live.screen().serial, serial, "nothing changes");
            s.go();
            assert_eq!(seen(&s), Some((ids[1], None)));
        } else {
            assert_eq!((seen(&s), s.live.screen().fade_ms), (None, 400));
        }
    }
}

#[test]
fn r118_what_stops_a_video_takes_its_picture_away() {
    // Also one whose last image would stay.
    let cues = || vec![video(0, AtEnd::Stay), video(0, AtEnd::Stay)];
    let id = CueId(2);
    let fade_out = fade(id, -60.0, true);
    let stops: [(Command, u32); 4] = [
        (Command::StopCue(id), 2000),
        (Command::FadeStopAll, 2000),
        (Command::Panic, 0),
        (Command::Black, 2000),
    ];
    for (command, fade_ms) in stops {
        let mut s = Stage::new(cues());
        let voice = started_voice(&s.go());
        assert_eq!(s.ids()[0], id);
        s.apply(command.clone());
        assert_eq!(seen(&s), None, "{command:?}");
        assert_eq!(s.live.screen().fade_ms, fade_ms, "{command:?}");
        s.event(Event::VoiceEnded(voice));
        assert_eq!(seen(&s), None);
    }
    for (cue, fade_ms) in [
        (stop(StopTarget::Cue(id), 900), 900),
        (stop(StopTarget::All, 0), 0),
        (fade_out, 4000),
    ] {
        let mut s = Stage::new(vec![video(0, AtEnd::Stay), cue]);
        s.go();
        s.go();
        assert_eq!((seen(&s), s.live.screen().fade_ms), (None, fade_ms));
    }
}

#[test]
fn r118_what_stops_a_picture() {
    let id = CueId(2);
    for target in [StopTarget::Cue(id), StopTarget::All] {
        let mut s = Stage::new(vec![picture(0), stop(target, 900), stop(target, 900)]);
        s.go();
        assert_eq!(s.go(), [], "there was something to stop");
        assert_eq!((seen(&s), s.live.screen().fade_ms), (None, 900));
        let third = s.ids()[2];
        assert_eq!(s.go(), notice(Notice::NothingSounding(third)));
    }
    for command in [
        Command::StopCue(id),
        Command::FadeStopAll,
        Command::Panic,
        Command::Black,
    ] {
        let mut s = Stage::new(vec![picture(0)]);
        s.go();
        s.apply(command);
        assert_eq!(seen(&s), None);
    }
}

#[test]
fn r118_stopping_the_others_does_not_reach_a_picture() {
    let mut second = audio("a");
    if let CueKind::Audio(audio) = &mut second.kind {
        audio.clears = Some(Clears::default());
    }
    let mut s = Stage::new(vec![picture(0), second.clone()]);
    let ids = s.ids();
    s.go();
    s.go();
    assert_eq!(seen(&s), Some((ids[0], None)));
    let mut s = Stage::new(vec![video(0, AtEnd::Stay), second]);
    s.go();
    s.go();
    assert_eq!(seen(&s), None, "a video sounds");
}

#[test]
fn r119_black_leaves_the_sound_alone_in_both_modes() {
    for mode in [Mode::Rehearsal, Mode::Show] {
        let mut s = Stage::new(vec![video(0, AtEnd::Black)]);
        s.apply(Command::SetMode(mode));
        s.go();
        assert_eq!(s.apply(Command::Black), []);
        assert_eq!(seen(&s), None);
        assert_eq!(s.live.voices().len(), 1);
        assert!(s.live.voices()[0].stops_at.is_none());
    }
}

#[test]
fn r116_two_videos_of_a_group_cross_as_their_sound() {
    let cues = vec![CueId(2), CueId(3)];
    let order = Some(InOrder {
        crossfade_ms: 800,
        times: 1,
    });
    let group = NewCue::new("g", CueKind::Group(GroupCue { cues, order }));
    let videos = [video(0, AtEnd::Black), video(0, AtEnd::Black)];
    let mut s = Stage::new(videos.into_iter().chain([group]).collect());
    let ids = s.ids();
    s.apply(Command::Standby(ids[2]));
    let voice = started_voice(&s.go());
    assert_eq!(seen(&s), Some((ids[0], Some(voice))));
    let fade_ms = 800;
    let next = started_voice(&s.event(Event::Crosses { voice, fade_ms }));
    assert_eq!(seen(&s), Some((ids[1], Some(next))));
    assert_eq!(s.live.screen().fade_ms, 800);
    s.event(Event::VoiceEnded(voice));
    assert_eq!(seen(&s), Some((ids[1], Some(next))));
}

#[test]
fn r120_a_picture_that_fails_does_not_hold_go() {
    let mut s = Stage::loading(vec![picture(0), picture(0)]);
    let ids = s.ids();
    s.event(Event::MediaBroken(ids[0]));
    s.go();
    assert_eq!(seen(&s), Some((ids[0], None)));
    assert_eq!(s.live.standby(), Some(ids[1]));
}

#[test]
fn r121_a_picture_returns_after_a_failure_and_a_video_does_not() {
    let mut s = Stage::new(vec![picture(0), video(0, AtEnd::Stay)]);
    let ids = s.ids();
    let again = |s: &Stage| {
        let live = Live::resume(s.live.show().clone(), s.live.standby());
        live.with_still(s.live.still()).screen().shown
    };
    assert_eq!(again(&s), None);
    s.go();
    let cue = ids[0];
    assert_eq!(again(&s), Some(Shown { cue, voice: None }));
    let voice = started_voice(&s.go());
    assert_eq!(again(&s), None);
    s.event(Event::VoiceEnded(voice));
    assert_eq!(again(&s), None, "nor its last image");
    // What a file of another show says.
    let live = Live::new(show(vec![audio("a")]), None);
    assert_eq!(live.with_still(Some(CueId(2))).screen().shown, None);
}

#[test]
fn a_picture_that_is_deleted_or_no_longer_seen_leaves_the_screen() {
    let mut s = Stage::new(vec![picture(0), video(0, AtEnd::Black)]);
    let ids = s.ids();
    s.go();
    s.edit(Edit::RemoveCue(ids[0]));
    assert_eq!(seen(&s), None);
    s.apply(Command::Undo);
    assert_eq!(seen(&s), None, "nothing appears by itself");
    s.apply(Command::Play(ids[1]));
    assert!(seen(&s).is_some());
    s.update(ids[1], |cue| {
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.picture = None;
        }
    });
    assert_eq!(seen(&s), None);
    assert_eq!(s.live.voices().len(), 1, "it still sounds");
    assert!(s.now > Duration::ZERO);
}

fn words(text: &str, fade_ms: u32) -> NewCue {
    let still = StillCue {
        fade_ms,
        text: Some(ScreenText {
            text: text.into(),
            ..ScreenText::default()
        }),
        ..StillCue::default()
    };
    NewCue::new("text", CueKind::Still(still))
}

#[test]
fn r145_a_text_takes_the_screen_and_gives_it_up_as_a_picture() {
    let mut s = Stage::new(vec![
        picture(0),
        words("One", 300),
        words("Two", 0),
        audio("a"),
        stop(StopTarget::All, 400),
    ]);
    let ids = s.ids();
    s.go();
    assert_eq!(s.go(), []);
    assert_eq!(seen(&s), Some((ids[1], None)));
    assert_eq!(s.live.screen().fade_ms, 300);
    s.go();
    assert_eq!(seen(&s), Some((ids[2], None)));
    s.go();
    s.go();
    assert_eq!(seen(&s), None);
    assert_eq!(s.live.screen().fade_ms, 400);
}

#[test]
fn r145_the_pictures_and_the_black_of_before_stay_as_they_were() {
    let old = r#"{"file":null,"fit":"whole","fade_ms":0}"#;
    let still: StillCue = serde_json::from_str(old).unwrap();
    assert!(still.is_black() && still.words().is_none());
    assert_eq!(serde_json::to_string(&still).unwrap(), old);
    // A file goes before a text that something else left there.
    let both = StillCue {
        file: Some("a.png".into()),
        text: Some(ScreenText::default()),
        ..StillCue::default()
    };
    assert!(both.words().is_none() && !both.is_black());
}

#[test]
fn r146_its_size_is_always_one_that_can_be_seen() {
    let read = |json| serde_json::from_str::<ScreenText>(json).unwrap();
    assert_eq!(read("{}").part(), 0.1);
    assert_eq!(read(r#"{"size":0}"#).part(), 0.02);
    assert_eq!(read(r#"{"size":4000000000}"#).part(), 0.5);
    assert_eq!(read(r#"{"place":"bottom"}"#).place, TextPlace::Bottom);
}
