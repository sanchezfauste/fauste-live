//! Ducking (spec §4.15).

use fl_model::{
    Action, Command, CueKind, Duck, Edit, Event, Level, NewCue, Show, StopTarget, VoiceId,
};

use crate::support::{Stage, audio, fade, started_voice, stop};

const DUCK: Duck = Duck {
    level: Level::new(-12.0),
    down_ms: 300,
    up_ms: 1000,
};

/// A cue that lowers the others.
fn speaks(name: &str, db: f32) -> NewCue {
    let mut cue = audio(name);
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.duck = Some(Duck {
            level: Level::new(db),
            ..DUCK
        });
    }
    cue
}

/// The changes of ducking: the voice, its level and its time.
fn ducks(actions: &[Action]) -> Vec<(VoiceId, f32, u32)> {
    let duck = |action: &Action| match action {
        Action::Duck {
            voice,
            to,
            duration_ms,
        } => Some((*voice, to.db(), *duration_ms)),
        _ => None,
    };
    actions.iter().filter_map(duck).collect()
}

fn starts_at(actions: &[Action]) -> f32 {
    let duck = |action: &Action| match action {
        Action::Start { duck, .. } => Some(duck.db()),
        _ => None,
    };
    actions.iter().find_map(duck).unwrap()
}

#[test]
fn r55_a_cue_lowers_what_sounds_and_what_starts_meanwhile() {
    let mut s = Stage::new(vec![audio("music"), speaks("voice", -12.0), audio("rain")]);
    let music = started_voice(&s.go());
    let actions = s.go();
    let voice = started_voice(&actions);
    assert_eq!(starts_at(&actions), 0.0, "it does not lower itself");
    assert_eq!(ducks(&actions), [(music, -12.0, 300)]);
    let actions = s.go();
    let rain = started_voice(&actions);
    assert_eq!(starts_at(&actions), -12.0);
    assert_eq!(ducks(&actions), [], "it starts there");
    let back = ducks(&s.event(Event::VoiceEnded(voice)));
    assert_eq!(back, [(music, 0.0, 1000), (rain, 0.0, 1000)]);
}

#[test]
fn r55_those_that_lower_do_not_lower_each_other() {
    let mut s = Stage::new(vec![speaks("one", -12.0), speaks("two", -12.0)]);
    s.go();
    let actions = s.go();
    assert_eq!(starts_at(&actions), 0.0);
    assert_eq!(ducks(&actions), []);
}

#[test]
fn r56_it_ends_when_the_cue_begins_to_stop() {
    let mut s = Stage::new(vec![audio("music"), speaks("voice", -12.0)]);
    let music = started_voice(&s.go());
    s.go();
    let voice = s.ids()[1];
    let back = ducks(&s.apply(Command::StopCue(voice)));
    assert_eq!(back, [(music, 0.0, 1000)]);
}

#[test]
fn r56_the_deepest_counts_whatever_the_order() {
    let mut s = Stage::new(vec![
        audio("music"),
        speaks("one", -6.0),
        speaks("two", -18.0),
    ]);
    let music = started_voice(&s.go());
    let one = s.go();
    assert_eq!(ducks(&one), [(music, -6.0, 300)]);
    let two = s.go();
    assert_eq!(ducks(&two), [(music, -18.0, 300)]);
    let after = s.event(Event::VoiceEnded(started_voice(&two)));
    assert_eq!(ducks(&after), [(music, -6.0, 1000)]);
    let after = s.event(Event::VoiceEnded(started_voice(&one)));
    assert_eq!(ducks(&after), [(music, 0.0, 1000)]);
}

#[test]
fn r56_a_fade_goes_on_underneath() {
    let mut s = Stage::new(vec![audio("music"), speaks("voice", -12.0)]);
    let music = s.ids()[0];
    s.edit(Edit::AddCue {
        index: 2,
        cue: fade(music, -20.0, false),
    });
    s.go();
    s.go();
    let actions = s.go();
    assert_eq!(ducks(&actions), []);
    let level = |action: &Action| matches!(action, Action::Fade { to, .. } if to.db() == -20.0);
    assert!(actions.iter().any(level));
}

#[test]
fn r56_what_stops_does_not_come_back_up() {
    let mut s = Stage::new(vec![
        audio("music"),
        speaks("voice", -12.0),
        stop(StopTarget::All, 3000),
    ]);
    s.go();
    let voice = started_voice(&s.go());
    assert_eq!(ducks(&s.go()), []);
    assert_eq!(ducks(&s.event(Event::VoiceEnded(voice))), []);
    s.apply(Command::Panic);
    assert_eq!(ducks(&s.pass(100)), []);
}

#[test]
fn r57_a_change_of_it_is_heard_at_once() {
    let mut s = Stage::new(vec![audio("music"), speaks("voice", -12.0)]);
    let music = started_voice(&s.go());
    s.go();
    let voice = s.ids()[1];
    let set = |s: &mut Stage, duck| {
        s.update(voice, |cue| {
            if let CueKind::Audio(audio) = &mut cue.kind {
                audio.duck = duck;
            }
        })
    };
    let deeper = Duck {
        level: Level::new(-24.0),
        ..DUCK
    };
    assert_eq!(ducks(&set(&mut s, Some(deeper))), [(music, -24.0, 300)]);
    assert_eq!(ducks(&set(&mut s, None)), [(music, 0.0, 1000)]);
}

#[test]
fn r57_a_show_without_it_opens() {
    let mut show = Show::new("old");
    show.push(audio("a"));
    let mut json = serde_json::to_value(&show).unwrap();
    let cue = &mut json["cues"][0]["kind"]["audio"];
    assert!(cue.as_object_mut().unwrap().remove("duck").is_some());
    assert_eq!(serde_json::from_value::<Show>(json).unwrap(), show);
}

#[test]
fn r55_it_never_makes_the_others_louder() {
    let mut s = Stage::new(vec![audio("music"), speaks("voice", 9.0)]);
    s.go();
    assert_eq!(ducks(&s.go()), []);
}
