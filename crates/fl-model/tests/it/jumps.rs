use fl_model::{
    Command, CueId, CueKind, GoToCue, GroupCue, NewCue, Patch, Problem, Seen, Show, Then, check,
};

use crate::support::{NOWHERE, Stage, audio, show, started};

fn go_to(target: u64) -> NewCue {
    let target = CueId(target);
    NewCue::new("jump", CueKind::GoTo(GoToCue { target }))
}

fn problems(show: &Show) -> Vec<Problem> {
    let seen = Seen {
        screen: true,
        video: true,
        broken: &|_| false,
        damaged: &|_| false,
        channels: &|_| None,
        length_ms: &|_| None,
        lost: &[],
        folder: None,
        control: &NOWHERE,
        midi_outputs: &[],
    };
    let mut found = check(show, &Patch::default(), &seen);
    found.retain(|problem| matches!(problem, Problem::Circle(_) | Problem::NoTarget(_)));
    found
}

// The ids of a new show start at 2.

#[test]
fn r107_the_standby_goes_through_a_jump() {
    let mut s = Stage::new(vec![audio("a"), audio("b"), go_to(2), audio("c")]);
    let ids = s.ids();
    s.go();
    assert_eq!(started(&s.go()), [ids[1]]);
    assert_eq!(s.live.standby(), Some(ids[0]));
    assert_eq!(started(&s.go()), [ids[0]]);
}

#[test]
fn r107_a_show_that_starts_with_a_jump() {
    let s = Stage::new(vec![go_to(4), audio("a"), audio("b")]);
    assert_eq!(s.live.standby(), Some(s.ids()[2]));
}

#[test]
fn r108_a_chain_ends_at_a_jump() {
    let mut s = Stage::new(vec![audio("a"), audio("b"), go_to(2)]);
    let ids = s.ids();
    s.update(ids[1], |cue| cue.then = Then::Continue { after_ms: 0 });
    s.go();
    assert_eq!(started(&s.go()), [ids[1]]);
    assert_eq!(s.live.standby(), Some(ids[0]));
    assert_eq!(s.pass(5000), [], "nothing goes round by itself");
}

#[test]
fn r109_one_that_leads_nowhere_is_passed_over() {
    let mut s = Stage::new(vec![audio("a"), go_to(99), audio("b")]);
    let ids = s.ids();
    assert_eq!(problems(s.live.show()), [Problem::NoTarget(ids[1])]);
    s.update(ids[0], |cue| cue.then = Then::Continue { after_ms: 0 });
    assert_eq!(started(&s.go()), [ids[0], ids[2]]);
}

#[test]
fn r109_a_circle_is_passed_over() {
    let mut s = Stage::new(vec![audio("a"), go_to(4), go_to(3), audio("b"), go_to(6)]);
    let ids = s.ids();
    assert_eq!(
        problems(s.live.show()),
        [1, 2, 4].map(|index| Problem::Circle(ids[index]))
    );
    s.go();
    assert_eq!(s.live.standby(), Some(ids[3]));
    s.go();
    assert_eq!(s.live.standby(), None);
}

#[test]
fn r109_a_target_that_is_off_gives_the_next_one() {
    let mut s = Stage::new(vec![audio("a"), audio("b"), audio("c"), go_to(2)]);
    let ids = s.ids();
    s.update(ids[0], |cue| cue.off = true);
    s.apply(Command::Standby(ids[2]));
    s.go();
    assert_eq!(s.live.standby(), Some(ids[1]));
}

#[test]
fn r109_the_arrows_do_not_follow_it() {
    let mut s = Stage::new(vec![audio("a"), go_to(2), audio("b")]);
    let ids = s.ids();
    s.apply(Command::StandbyNext);
    assert_eq!(s.live.standby(), Some(ids[2]));
    s.apply(Command::StandbyPrevious);
    assert_eq!(s.live.standby(), Some(ids[0]));
}

#[test]
fn r110_a_group_does_not_fire_it() {
    let cues = vec![CueId(3), CueId(4)];
    let group = NewCue::new("group", CueKind::Group(GroupCue { cues, order: None }));
    let show = show(vec![group, go_to(2), audio("a")]);
    let members = show.members(CueId(2));
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].0, CueId(4));
}
