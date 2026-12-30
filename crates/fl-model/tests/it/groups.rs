//! What a group holds, as it is seen in the list (R152 to R155), and the
//! level of what enters (R157).

use fl_model::{
    Command, CueId, CueKind, Edit, GoToCue, GroupCue, InOrder, Level, NewCue, NewScene,
};

use proptest::prelude::*;

use crate::support::{Stage, audio, started_voice};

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
