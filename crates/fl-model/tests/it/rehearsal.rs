use fl_model::{Action, Command, Event, Level, Mode, Notice, StopTarget};

use crate::support::{Stage, audio, fade, notice, started, started_voice, stop};

fn seeks(actions: &[Action]) -> Vec<f64> {
    let secs = |action: &Action| match action {
        Action::Seek { secs, .. } => Some(*secs),
        _ => None,
    };
    actions.iter().filter_map(secs).collect()
}

#[test]
fn r32_the_mode_changes_nothing_that_sounds_and_is_not_undone() {
    let mut stage = Stage::with(2);
    assert_eq!(stage.live.mode(), Mode::Rehearsal);
    stage.go();
    let voices = stage.live.voices().to_vec();
    assert_eq!(stage.apply(Command::SetMode(Mode::Show)), []);
    assert_eq!(stage.live.mode(), Mode::Show);
    assert_eq!(stage.live.voices(), voices);
    stage.apply(Command::Undo);
    assert_eq!(stage.live.mode(), Mode::Show);
}

#[test]
fn r33_a_played_cue_leaves_the_standby_where_it_is() {
    let mut stage = Stage::with(4);
    let ids = stage.ids();
    stage.wait(1000);
    assert_eq!(started(&stage.apply(Command::Play(ids[2]))), [ids[2]]);
    assert_eq!(stage.live.standby(), Some(ids[0]));
    // Not even its own play, nor a GO at the same time, changes it.
    assert_eq!(
        started(&stage.apply(Command::Go { repeat: false })),
        [ids[0]]
    );
    stage.wait(1000);
    assert_eq!(started(&stage.apply(Command::Play(ids[1]))), [ids[1]]);
    assert_eq!(stage.live.standby(), Some(ids[1]));
}

#[test]
fn r33_fades_and_stops_are_played_too() {
    let mut stage = Stage::with(1);
    let id = stage.ids()[0];
    stage.go();
    for cue in [fade(id, -20.0, false), stop(StopTarget::Cue(id), 500)] {
        stage.edit(fl_model::Edit::AddCue { index: 9, cue });
    }
    let ids = stage.ids();
    stage.wait(1000);
    let faded = stage.apply(Command::Play(ids[1]));
    assert!(matches!(faded[..], [Action::Fade { to, .. }] if to == Level::new(-20.0)));
    stage.wait(1000);
    let stopped = stage.apply(Command::Play(ids[2]));
    assert!(matches!(stopped[..], [Action::Stop { fade_ms: 500, .. }]));
}

#[test]
fn r33_a_cue_that_loads_plays_when_it_can() {
    let mut stage = Stage::loading(vec![audio("a"), audio("b"), audio("c")]);
    let ids = stage.ids();
    stage.apply(Command::Play(ids[1]));
    assert_eq!(stage.live.asked(), Some(ids[1]));
    // Another takes its place.
    stage.apply(Command::Play(ids[2]));
    assert_eq!(started(&stage.event(Event::MediaReady(ids[1]))), []);
    assert_eq!(started(&stage.event(Event::MediaReady(ids[2]))), [ids[2]]);
    assert_eq!(stage.live.asked(), None);
    assert_eq!(stage.live.standby(), Some(ids[0]));
}

#[test]
fn r33_what_is_asked_for_is_abandoned() {
    for command in [
        Command::Panic,
        Command::FadeStopAll,
        Command::SetMode(Mode::Show),
    ] {
        let mut stage = Stage::loading(vec![audio("a"), audio("b")]);
        let b = stage.ids()[1];
        stage.apply(Command::Play(b));
        stage.apply(command);
        assert_eq!(stage.event(Event::MediaReady(b)), []);
    }
    let mut stage = Stage::loading(vec![audio("a"), audio("b")]);
    let b = stage.ids()[1];
    stage.apply(Command::Play(b));
    stage.apply(Command::StopCue(b));
    assert_eq!(stage.event(Event::MediaReady(b)), []);
}

#[test]
fn r33_a_go_and_a_play_of_the_same_cue_fire_it_once() {
    for go_first in [true, false] {
        let mut stage = Stage::loading(vec![audio("a"), audio("b")]);
        let ids = stage.ids();
        if go_first {
            stage.go();
            stage.apply(Command::Play(ids[0]));
        } else {
            stage.apply(Command::Play(ids[0]));
            stage.go();
        }
        assert_eq!(started(&stage.event(Event::MediaReady(ids[0]))), [ids[0]]);
        assert_eq!(stage.live.standby(), Some(ids[1]));
        assert_eq!(started(&stage.event(Event::MediaReady(ids[0]))), []);
    }
}

#[test]
fn r33_a_broken_cue_plays_nothing_and_says_so() {
    let mut stage = Stage::with(2);
    let b = stage.ids()[1];
    stage.event(Event::MediaBroken(b));
    assert_eq!(stage.apply(Command::Play(b)), notice(Notice::Broken(b)));
}

#[test]
fn r33_a_hurried_press_does_not_play_again() {
    let mut stage = Stage::with(2);
    let b = stage.ids()[1];
    assert_eq!(started(&stage.apply(Command::Play(b))), [b]);
    stage.wait(100);
    assert_eq!(stage.apply(Command::Play(b)), []);
    // Play, stop and cut in a hurry are not another play.
    stage.wait(1000);
    stage.apply(Command::StopCue(b));
    stage.wait(100);
    assert_eq!(stage.apply(Command::Play(b)), []);
    // A GO is never held back by a play.
    assert_eq!(
        started(&stage.apply(Command::Go { repeat: false })).len(),
        1
    );
}

#[test]
fn r34_a_sounding_cue_goes_to_any_moment() {
    let mut stage = Stage::with(2);
    let ids = stage.ids();
    let voice = started_voice(&stage.go());
    let at = |secs| Command::Seek { cue: ids[0], secs };
    assert_eq!(stage.apply(at(12.5)), [Action::Seek { voice, secs: 12.5 }]);
    assert_eq!(seeks(&stage.apply(at(-3.0))), [0.0]);
    assert_eq!(stage.apply(at(f64::NAN)), []);
    let silent = Command::Seek {
        cue: ids[1],
        secs: 1.0,
    };
    assert_eq!(stage.apply(silent), []);
    stage.apply(Command::StopCue(ids[0]));
    assert_eq!(stage.apply(at(1.0)), [], "it is stopping");
}

#[test]
fn r35_in_show_only_go_starts_a_sound() {
    let mut stage = Stage::with(3);
    let ids = stage.ids();
    stage.apply(Command::SetMode(Mode::Show));
    assert_eq!(stage.apply(Command::Play(ids[1])), []);
    assert_eq!(started(&stage.go()), [ids[0]]);
    let seek = Command::Seek {
        cue: ids[0],
        secs: 1.0,
    };
    assert_eq!(stage.apply(seek), []);
    assert_eq!(stage.apply(Command::StopCue(ids[0])).len(), 1);
}
