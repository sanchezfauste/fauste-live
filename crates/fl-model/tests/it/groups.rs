//! What a group holds, as it is seen in the list (R152 to R155), and the
//! level of what enters (R157).

use fl_model::{
    Action, Again, Command, CueId, CueKind, Edit, GoToCue, GroupCue, InOrder, Level, NewCue,
    NewScene, Notice, StopTarget,
};

use proptest::prelude::*;

use crate::support::{Stage, audio, fade, notice, started, started_voice, stop};

fn group(cues: Vec<CueId>, order: Option<InOrder>) -> NewCue {
    NewCue::new("G", CueKind::Group(GroupCue { cues, order }))
}

/// The rows, with a dot for each group that holds them.
fn rows(s: &Stage) -> String {
    let show = s.live.show();
    let rows = show.rows().zip(show.blocks()).map(|(row, (depth, _))| {
        let name = match row {
            fl_model::Row::Cue(cue) => cue.name.clone(),
            fl_model::Row::Scene(scene) => format!("[{}]", scene.name),
        };
        format!("{}{name}", ".".repeat(depth))
    });
    rows.collect::<Vec<_>>().join(" ")
}

fn held(s: &Stage, id: CueId) -> Vec<String> {
    let show = s.live.show();
    let name = |id: &CueId| show.cue(*id).map_or("?".to_owned(), |cue| cue.name.clone());
    match show.cue(id).map(|cue| &cue.kind) {
        Some(CueKind::Group(group)) => group.cues.iter().map(name).collect(),
        _ => Vec::new(),
    }
}

/// `a0 G .a1 .a2 a3 a4`, and the group.
fn stage() -> (Stage, CueId) {
    let mut s = Stage::with(5);
    let ids = s.ids();
    s.edit(Edit::Gather {
        cues: vec![ids[2], ids[1]],
        group: group(Vec::new(), None),
    });
    let id = s.ids()[1];
    (s, id)
}

#[test]
fn r154_cues_are_gathered_and_let_go_in_one_step() {
    let (mut s, id) = stage();
    assert_eq!(rows(&s), "a0 G .a1 .a2 a3 a4");
    assert_eq!(held(&s, id), ["a1", "a2"]);
    s.edit(Edit::RemoveCue(id));
    assert_eq!(rows(&s), "a0 a1 a2 a3 a4");
    s.apply(Command::Undo);
    assert_eq!(rows(&s), "a0 G .a1 .a2 a3 a4");
    s.apply(Command::Undo);
    assert_eq!(rows(&s), "a0 a1 a2 a3 a4");
}

#[test]
fn r154_cues_that_were_apart_come_together_and_a_jump_stays_out() {
    let mut s = Stage::with(4);
    let ids = s.ids();
    s.edit(Edit::AddCue {
        index: 2,
        cue: NewCue::new("jump", CueKind::GoTo(GoToCue { target: ids[0] })),
    });
    let mut all = s.ids();
    all.remove(1);
    s.edit(Edit::Gather {
        cues: all,
        group: group(Vec::new(), None),
    });
    assert_eq!(rows(&s), "G .a0 .a2 .a3 a1 jump");
}

#[test]
fn r153_a_cue_enters_and_leaves_as_it_is_moved() {
    let (mut s, id) = stage();
    let ids = s.ids();
    let (first, last) = (ids[0], ids[5]);
    // Between the two.
    s.edit(Edit::MoveCue { cue: last, to: 3 });
    assert_eq!(rows(&s), "a0 G .a1 .a4 .a2 a3");
    assert_eq!(held(&s, id), ["a1", "a4", "a2"]);
    // After the block it is out of it.
    s.edit(Edit::MoveCue { cue: first, to: 4 });
    assert_eq!(rows(&s), "G .a1 .a4 .a2 a0 a3");
    s.edit(Edit::PutInto {
        group: id,
        cues: vec![first],
    });
    assert_eq!(held(&s, id), ["a1", "a4", "a2", "a0"]);
    // The order that is seen is the one in which they go.
    s.edit(Edit::MoveCue { cue: first, to: 1 });
    assert_eq!(held(&s, id), ["a0", "a1", "a4", "a2"]);
    s.edit(Edit::MoveCue { cue: last, to: 100 });
    assert_eq!(rows(&s), "G .a0 .a1 .a2 a3 a4");
    assert_eq!(held(&s, id), ["a0", "a1", "a2"]);
    s.edit(Edit::TakeOut(vec![ids[2], first]));
    assert_eq!(rows(&s), "G .a2 a0 a1 a3 a4");
    s.apply(Command::Undo);
    assert_eq!(rows(&s), "G .a0 .a1 .a2 a3 a4");
}

#[test]
fn r153_a_group_moves_and_is_copied_with_what_it_holds() {
    let (mut s, id) = stage();
    s.edit(Edit::MoveCue { cue: id, to: 3 });
    assert_eq!(rows(&s), "a0 a3 a4 G .a1 .a2");
    s.edit(Edit::Duplicate(id));
    assert_eq!(rows(&s), "a0 a3 a4 G .a1 .a2 G .a1 .a2");
    let ids = s.ids();
    let show = s.live.show();
    assert_eq!(show.holder(ids[8]), Some(ids[6]), "of its own copy");
    assert_eq!(show.with_blocks(&[id]), ids[3..6]);
    // A copy of one of them is beside it.
    s.edit(Edit::Duplicate(ids[4]));
    assert_eq!(rows(&s), "a0 a3 a4 G .a1 .a1 .a2 G .a1 .a2");
}

#[test]
fn r152_what_is_added_inside_is_of_the_group() {
    let (mut s, id) = stage();
    s.edit(Edit::AddCue {
        index: 3,
        cue: audio("new"),
    });
    assert_eq!(rows(&s), "a0 G .a1 .new .a2 a3 a4");
    s.edit(Edit::AddInto {
        group: id,
        index: usize::MAX,
        cue: audio("end"),
    });
    assert_eq!(held(&s, id), ["a1", "new", "a2", "end"]);
    // What cannot be in it goes after it.
    let target = s.ids()[0];
    s.edit(Edit::AddCue {
        index: 3,
        cue: NewCue::new("jump", CueKind::GoTo(GoToCue { target })),
    });
    s.edit(Edit::AddScene {
        index: 3,
        scene: NewScene {
            number: String::new(),
            name: "two".into(),
            depth: 0,
        },
    });
    assert_eq!(rows(&s), "a0 G .a1 .new .a2 .end [two] jump a3 a4");
}

#[test]
fn r97_a_group_in_order_takes_no_other_in_order() {
    let mut s = Stage::with(4);
    let ids = s.ids();
    let order = Some(InOrder::default());
    for pair in [&ids[..2], &ids[2..]] {
        let cues = pair.to_vec();
        let group = group(Vec::new(), order);
        s.edit(Edit::Gather { cues, group });
    }
    assert_eq!(rows(&s), "G .a0 .a1 G .a2 .a3");
    let second = s.ids()[3];
    s.edit(Edit::MoveCue { cue: second, to: 1 });
    assert_eq!(rows(&s), "G .a0 .a1 G .a2 .a3", "it stays after it");
    // One at once takes both.
    let cues = s.ids();
    let group = group(Vec::new(), None);
    s.edit(Edit::Gather { cues, group });
    assert_eq!(rows(&s), "G .G ..a0 ..a1 .G ..a2 ..a3");
    // Without the inner one, its cues are of the outer one.
    let inner = s.ids()[1];
    s.edit(Edit::RemoveCue(inner));
    assert_eq!(rows(&s), "G .a0 .a1 .G ..a2 ..a3");
}

#[test]
fn r153_a_cue_that_is_deleted_is_not_missed_by_its_group() {
    let (mut s, id) = stage();
    let ids = s.ids();
    s.edit(Edit::RemoveCue(ids[2]));
    assert_eq!(held(&s, id), ["a2"]);
}

#[test]
fn r152_a_group_may_still_hold_what_is_elsewhere() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.edit(Edit::AddCue {
        index: 0,
        cue: group(vec![ids[2], ids[1]], None),
    });
    let id = s.ids()[0];
    assert_eq!(rows(&s), "G a0 a1 a2");
    assert_eq!(held(&s, id), ["a2", "a1"]);
    // Moved elsewhere, they are still of it.
    s.edit(Edit::MoveCue {
        cue: ids[1],
        to: 100,
    });
    assert_eq!(held(&s, id), ["a2", "a1"]);
}

#[test]
fn r155_the_standby_goes_to_the_group_that_takes_its_cue() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    assert_eq!(s.live.standby(), Some(ids[0]));
    s.edit(Edit::Gather {
        cues: ids[..2].to_vec(),
        group: group(Vec::new(), None),
    });
    let id = s.ids()[0];
    assert_eq!(s.live.standby(), Some(id));
    s.go();
    assert_eq!(s.live.voices().len(), 2);
    assert_eq!(s.live.standby(), Some(ids[2]));
}

#[test]
fn r158_a_stop_of_a_group_reaches_all_that_it_fired() {
    let (mut s, id) = stage();
    let ids = s.ids();
    let (first, second) = (ids[2], ids[3]);
    s.update(second, |cue| cue.wait_ms = 60_000);
    // What is fired apart goes on.
    let end = s.ids().len();
    s.edit(Edit::AddCue {
        index: end,
        cue: stop(StopTarget::Cue(id), 500),
    });
    let stops = *s.ids().last().unwrap();
    s.apply(Command::Play(ids[0]));
    s.apply(Command::Standby(id));
    assert_eq!(started(&s.go()), [first]);
    s.wait(1000);
    s.apply(Command::Standby(stops));
    let done = s.go();
    let stopped = |action: &&Action| matches!(action, Action::Stop { fade_ms: 500, .. });
    assert_eq!(done.iter().filter(stopped).count(), 1, "{done:?}");
    assert_eq!(started(&s.pass(70_000)), [], "the one that waited, neither");
}

#[test]
fn r158_a_fade_of_a_group_that_ends_it_lets_nothing_start() {
    for order in [None, Some(InOrder::default())] {
        let (mut s, id) = stage();
        let ids = s.ids();
        s.update(id, |cue| cue.kind = group(vec![ids[2], ids[3]], order).kind);
        s.update(ids[3], |cue| cue.wait_ms = 60_000);
        let end = s.ids().len();
        s.edit(Edit::AddCue {
            index: end,
            cue: fade(id, -60.0, true),
        });
        let fades = *s.ids().last().unwrap();
        s.apply(Command::Standby(id));
        assert_eq!(started(&s.go()), [ids[2]]);
        s.wait(1000);
        s.apply(Command::Standby(fades));
        let done = s.go();
        let fading = |action: &&Action| matches!(action, Action::Fade { stop: true, .. });
        assert_eq!(done.iter().filter(fading).count(), 1, "{done:?}");
        assert_eq!(started(&s.pass(70_000)), []);
        assert_eq!(s.live.timers(), []);
    }
}

#[test]
fn r158_a_group_of_which_nothing_goes_is_said() {
    let (mut s, id) = stage();
    let end = s.ids().len();
    s.edit(Edit::AddCue {
        index: end,
        cue: fade(id, -60.0, true),
    });
    let fades = *s.ids().last().unwrap();
    s.apply(Command::Standby(fades));
    assert_eq!(s.go(), notice(Notice::NothingSounding(fades)));
}

#[test]
fn r158_the_operator_stops_a_group_as_a_cue() {
    let (mut s, id) = stage();
    let ids = s.ids();
    s.update(ids[3], |cue| cue.wait_ms = 60_000);
    s.apply(Command::Standby(id));
    s.go();
    let stops = |done: &[Action], fade: u32| {
        let is = |a: &&Action| matches!(a, Action::Stop { fade_ms, .. } if *fade_ms == fade);
        done.iter().filter(is).count()
    };
    let done = s.apply(Command::StopCue(id));
    assert_eq!(stops(&done, 2000), 1, "{done:?}");
    // Used again while it fades, it cuts it (R31).
    s.wait(500);
    let done = s.apply(Command::StopCue(id));
    assert_eq!(stops(&done, 0), 1, "{done:?}");
    assert_eq!(started(&s.pass(70_000)), []);
}

#[test]
fn r158_a_group_of_the_panel_stops_when_it_is_pressed_again() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.edit(Edit::AddButton {
        index: 0,
        cue: group(ids.clone(), None),
        page: String::new(),
    });
    let button = s.live.show().panel[0].cue.id;
    s.edit(Edit::UpdateButton {
        cue: button,
        key: String::new(),
        again: Again::Stop,
        page: String::new(),
    });
    assert_eq!(started(&s.apply(Command::Press(button))), ids);
    s.wait(1000);
    let done = s.apply(Command::Press(button));
    assert_eq!(started(&done), []);
    let stops = |action: &&Action| matches!(action, Action::Stop { .. });
    assert_eq!(done.iter().filter(stops).count(), 2, "{done:?}");
}

#[test]
fn r155_two_halves_that_meet_go_in_the_order_that_is_seen() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    // It holds the first and the last one, which go after the one between.
    s.edit(Edit::AddCue {
        index: 0,
        cue: group(vec![ids[2], ids[0]], Some(InOrder::default())),
    });
    let id = s.ids()[0];
    assert_eq!(held(&s, id), ["a2", "a0"]);
    s.edit(Edit::RemoveCue(ids[1]));
    assert_eq!(rows(&s), "G .a0 .a2");
    assert_eq!(held(&s, id), ["a0", "a2"]);
    s.apply(Command::Undo);
    assert_eq!(held(&s, id), ["a2", "a0"], "as it was");
}

#[test]
fn r161_the_cues_of_a_group_are_brought_inside_in_their_order() {
    let mut s = Stage::with(4);
    let ids = s.ids();
    s.edit(Edit::AddCue {
        index: 1,
        cue: group(vec![ids[3], ids[0], ids[1]], Some(InOrder::default())),
    });
    let id = s.ids()[1];
    let show = s.live.show();
    // The third one is right under it: it is inside already.
    assert_eq!(show.elsewhere(id), [ids[3], ids[0]]);
    let cues = show.to_bring(id);
    s.edit(Edit::PutInto { group: id, cues });
    assert_eq!(rows(&s), "G .a3 .a0 .a1 a2");
    assert_eq!(held(&s, id), ["a3", "a0", "a1"], "as they were fired");
    assert_eq!(s.live.show().elsewhere(id), []);
}

#[test]
fn r161_what_another_group_shows_stays_there() {
    let (mut s, id) = stage();
    let inside = s.ids()[2];
    s.edit(Edit::AddCue {
        index: 0,
        cue: group(vec![inside], None),
    });
    let other = s.ids()[0];
    assert_ne!(other, id);
    assert_eq!(s.live.show().elsewhere(other), []);
}

#[test]
fn r157_the_level_of_what_enters_is_no_step_of_undo() {
    let mut s = Stage::with(1);
    s.edit(Edit::AddCue {
        index: 1,
        cue: audio("b"),
    });
    s.edit(Edit::AddCue {
        index: 2,
        cue: audio("c"),
    });
    let ids = s.ids();
    let level = |s: &Stage, id| match s.live.show().cue(id).map(|cue| &cue.kind) {
        Some(CueKind::Audio(audio)) => audio.level.db(),
        _ => panic!("no audio"),
    };
    s.update(ids[2], |cue| {
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.level = Level::new(-3.0);
        }
    });
    let new = vec![(ids[1], Level::new(-7.0)), (ids[2], Level::new(-7.0))];
    s.edit(Edit::MatchNew(new));
    assert_eq!(level(&s, ids[1]), -7.0);
    assert_eq!(level(&s, ids[2]), -3.0, "the operator changed it");
    s.apply(Command::Undo);
    s.apply(Command::Undo);
    assert_eq!(s.ids(), ids[..2], "the cue that was added last is gone");
    assert_eq!(level(&s, ids[1]), -7.0, "as it entered");
    let _ = started_voice(&s.go());
}

fn any_edit() -> impl Strategy<Value = Edit> {
    let cue = || (1..14_u64).prop_map(CueId);
    let cues = move || prop::collection::vec(cue(), 1..5);
    prop_oneof![
        3 => (cues(), any::<bool>()).prop_map(|(cues, ordered)| Edit::Gather {
            cues,
            group: group(Vec::new(), ordered.then(InOrder::default)),
        }),
        2 => (cues(), 0..12_usize).prop_map(|(cues, to)| Edit::MoveCues { cues, to }),
        2 => (cue(), cues()).prop_map(|(group, cues)| Edit::PutInto { group, cues }),
        1 => cues().prop_map(Edit::TakeOut),
        1 => cues().prop_map(Edit::RemoveCues),
        1 => cues().prop_map(Edit::DuplicateCues),
        1 => (cue(), 0..12_usize).prop_map(|(group, index)| Edit::AddInto {
            group,
            index,
            cue: audio("in"),
        }),
        1 => (0..12_usize).prop_map(|index| Edit::AddScene {
            index,
            scene: NewScene { number: String::new(), name: "s".into(), depth: 0 },
        }),
    ]
}

proptest! {
    #[test]
    fn random_groups_stay_whole(edits in prop::collection::vec(any_edit(), 1..40)) {
        let mut s = Stage::with(5);
        for edit in edits {
            let before = s.live.show().clone();
            s.edit(edit);
            let show = s.live.show().clone();
            let mut ids = s.ids();
            let count = ids.len();
            ids.sort();
            ids.dedup();
            prop_assert_eq!(ids.len(), count, "each cue is once");
            for id in s.ids() {
                let cue = show.cue(id).unwrap();
                let CueKind::Group(held) = &cue.kind else { continue };
                for inner in &held.cues {
                    // Only what was seen elsewhere may be missed (R43).
                    let was_seen = before.holder(*inner) == Some(id);
                    prop_assert!(show.cue(*inner).is_some() || !was_seen);
                    let nests = held.order.is_some() && show.order(*inner).is_some();
                    prop_assert!(!nests, "none in order in another");
                }
                // What is seen inside goes in the order that is seen.
                let seen: Vec<CueId> = s.ids().into_iter()
                    .filter(|inner| show.holder(*inner) == Some(id)).collect();
                let own: Vec<CueId> = held.cues.iter().copied()
                    .filter(|inner| seen.contains(inner)).collect();
                prop_assert_eq!(seen, own);
            }
            prop_assert!(s.live.standby().is_none_or(|id| show.cue(id).is_some()));
            if show != before {
                s.apply(Command::Undo);
                // An id is never given again.
                prop_assert_eq!((&s.live.show().cues, &s.live.show().scenes), (&before.cues, &before.scenes));
                s.apply(Command::Redo);
                prop_assert_eq!((&s.live.show().cues, &s.live.show().scenes), (&show.cues, &show.scenes));
            }
        }
    }
}
