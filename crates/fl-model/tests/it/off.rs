use fl_model::{
    Action, Command, CueId, CueKind, Edit, GroupCue, Mode, NewCue, Notice, Patch, Problem, Seen,
    Then, check,
};

use crate::support::{NOWHERE, Stage, audio, notice, started};

const NOW: Then = Then::Continue { after_ms: 0 };

fn off(s: &mut Stage, index: usize) {
    let id = s.ids()[index];
    s.update(id, |cue| cue.off = true);
}

fn group(cues: &[u64]) -> NewCue {
    let cues = cues.iter().map(|id| CueId(*id)).collect();
    NewCue::new("group", CueKind::Group(GroupCue { cues, order: None }))
}

#[test]
fn r94_go_and_the_standby_pass_over_a_cue_that_is_off() {
    let mut s = Stage::with(4);
    let ids = s.ids();
    off(&mut s, 1);
    assert_eq!(started(&s.go()), [ids[0]]);
    assert_eq!(s.live.standby(), Some(ids[2]));
    s.apply(Command::StandbyPrevious);
    assert_eq!(s.live.standby(), Some(ids[0]));
    s.apply(Command::StandbyNext);
    assert_eq!(s.live.standby(), Some(ids[2]));
    s.apply(Command::Standby(ids[1]));
    assert_eq!(s.live.standby(), Some(ids[2]), "it cannot be on standby");
    assert_eq!(s.apply(Command::Play(ids[1])), []);
}

#[test]
fn r94_turning_off_the_standby_moves_it() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    off(&mut s, 0);
    assert_eq!(s.live.standby(), Some(ids[1]));
    off(&mut s, 1);
    off(&mut s, 2);
    assert_eq!(s.live.standby(), None);
    assert_eq!(s.go(), notice(Notice::EndOfList));
}

#[test]
fn r94_the_panel_does_not_fire_it() {
    let mut s = Stage::with(1);
    s.edit(Edit::AddButton {
        index: 0,
        cue: audio("bell"),
        page: String::new(),
    });
    let bell = s.live.show().panel[0].cue.id;
    s.event(fl_model::Event::MediaReady(bell));
    s.update(bell, |cue| cue.off = true);
    assert_eq!(s.apply(Command::Press(bell)), []);
}

#[test]
fn r95_its_times_count_in_a_chain() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.update(ids[0], |cue| cue.then = NOW);
    s.update(ids[1], |cue| {
        cue.wait_ms = 300;
        cue.then = Then::Continue { after_ms: 500 };
    });
    off(&mut s, 1);
    assert_eq!(started(&s.go()), [ids[0]]);
    assert_eq!(s.live.standby(), None, "all of it was fired");
    assert_eq!(s.pass(790), []);
    assert_eq!(started(&s.pass(10)), [ids[2]]);
}

#[test]
fn r95_what_follows_it_comes_as_if_it_had_ended_at_once() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.update(ids[0], |cue| cue.then = NOW);
    s.update(ids[1], |cue| cue.then = Then::Follow { after_ms: 200 });
    off(&mut s, 1);
    s.go();
    assert_eq!(s.pass(190), []);
    assert_eq!(started(&s.pass(10)), [ids[2]]);
}

#[test]
fn r95_a_group_leaves_it_out() {
    let mut s = Stage::new(vec![group(&[3, 4]), audio("a"), audio("b"), audio("c")]);
    let ids = s.ids();
    assert_eq!(ids[1..3], [CueId(3), CueId(4)]);
    off(&mut s, 1);
    assert_eq!(started(&s.go()), [ids[2]]);
    assert_eq!(s.live.standby(), Some(ids[3]));
}

#[test]
fn r95_a_group_that_is_off_leaves_out_what_it_holds() {
    let mut s = Stage::new(vec![
        audio("x"),
        group(&[4, 5]),
        audio("a"),
        audio("b"),
        audio("c"),
    ]);
    let ids = s.ids();
    off(&mut s, 1);
    s.go();
    assert_eq!(s.live.standby(), Some(ids[4]));
}

#[test]
fn r96_it_is_an_edit_and_the_check_only_names_it() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    off(&mut s, 0);
    let seen = Seen {
        screen: true,
        video: true,
        broken: &|id| id == ids[0],
        damaged: &|_| false,
        channels: &|_| None,
        length_ms: &|_| None,
        lost: &[],
        folder: None,
        control: &NOWHERE,
        midi_outputs: &[],
    };
    let found = check(s.live.show(), &Patch::default(), &seen);
    assert!(found.contains(&Problem::Off(ids[0])));
    assert!(!found.iter().any(|problem| problem.fails()));
    s.apply(Command::Undo);
    assert!(!s.live.show().cues[0].off);
    s.apply(Command::SetMode(Mode::Show));
    let mut cue = s.live.show().cues[0].as_ref().clone();
    cue.off = true;
    assert_eq!(
        s.edit(Edit::UpdateCue(cue)),
        [Action::Notice(Notice::Locked)]
    );
}
