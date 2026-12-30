//! A cue that is heard once more (R160).

use fl_model::{
    Action, Command, CueId, CueKind, Edit, Event, GroupCue, InOrder, NewCue, Then, VoiceId,
};

use crate::support::{Stage, started, started_voice};

fn repeat(cue: CueId, on: bool) -> Command {
    Command::Repeat { cue, on }
}

fn is_marked(s: &Stage, voice: VoiceId) -> bool {
    s.live.voices().iter().any(|v| v.id == voice && v.repeats)
}

#[test]
fn r160_it_is_marked_until_it_begins_again() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    assert_eq!(s.apply(repeat(ids[0], true)), [], "it does not sound");
    let voice = started_voice(&s.go());
    let on = Action::Repeat { voice, on: true };
    assert_eq!(s.apply(repeat(ids[0], true)), [on]);
    assert_eq!(s.apply(repeat(ids[0], true)), [], "it is already");
    assert!(is_marked(&s, voice));
    assert_eq!(s.event(Event::Repeated(voice)), []);
    assert!(!is_marked(&s, voice), "once, and no more");
    // It can be asked for again, and also taken back.
    s.apply(repeat(ids[0], true));
    let off = Action::Repeat { voice, on: false };
    assert_eq!(s.apply(repeat(ids[0], false)), [off]);
    assert!(!is_marked(&s, voice));
}

#[test]
fn r160_what_follows_it_waits_for_its_real_end() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.update(ids[0], |cue| cue.then = Then::Follow { after_ms: 50 });
    let voice = started_voice(&s.go());
    s.apply(repeat(ids[0], true));
    s.event(Event::Repeated(voice));
    assert_eq!(started(&s.pass(100)), []);
    s.event(Event::VoiceEnded(voice));
    assert_eq!(started(&s.pass(100)), [ids[1]]);
}

#[test]
fn r160_what_stops_or_ends_its_pass_is_not_repeated() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    // The next GO is what ends this one (R83).
    s.update(ids[1], |cue| cue.then = Then::AtGo);
    s.go();
    s.apply(Command::StopCue(ids[0]));
    assert_eq!(s.apply(repeat(ids[0], true)), []);
    s.go();
    assert_eq!(s.apply(repeat(ids[1], true)), []);
    s.go();
    assert_eq!(s.apply(repeat(ids[1], true)), [], "another one enters");
}

#[test]
fn r160_a_group_in_order_does_not_cross_it() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    let order = Some(InOrder {
        crossfade_ms: 2000,
        times: 1,
    });
    let kind = CueKind::Group(GroupCue {
        cues: ids.clone(),
        order,
    });
    s.edit(Edit::AddCue {
        index: 0,
        cue: NewCue::new("G", kind),
    });
    let group = s.ids()[0];
    s.apply(Command::Standby(group));
    let voice = started_voice(&s.go());
    assert!(s.live.crosses(voice).is_some());
    s.apply(repeat(ids[0], true));
    assert_eq!(s.live.crosses(voice), None);
    s.event(Event::Repeated(voice));
    assert!(s.live.crosses(voice).is_some());
}
