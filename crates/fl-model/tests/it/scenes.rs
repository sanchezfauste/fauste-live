use fl_model::{Command, Edit, NewScene, Notice, Row, SceneId, Show};

use crate::support::{Stage, audio, notice, started};

fn scene(name: &str, depth: u8) -> NewScene {
    NewScene {
        number: String::new(),
        name: name.to_owned(),
        depth,
    }
}

/// What the operator sees: the titles in capitals, two spaces for each level.
fn outline(show: &Show) -> Vec<String> {
    let line = |row: Row<'_>| match row {
        Row::Scene(scene) => format!("{}{}", "  ".repeat(scene.depth.into()), scene.name),
        Row::Cue(cue) => cue.name.clone(),
    };
    show.rows().map(line).collect()
}

fn numbers(show: &Show) -> Vec<String> {
    let number = |row: Row<'_>| match row {
        Row::Scene(scene) => scene.number.clone(),
        Row::Cue(cue) => cue.number.clone(),
    };
    show.rows().map(number).collect()
}

fn id(stage: &Stage, name: &str) -> SceneId {
    let scenes = &stage.live.show().scenes;
    scenes.iter().find(|s| s.name == name).unwrap().id
}

/// `a0`, ONE: `a1`, INNER: `a2`, TWO: `a3 a4`.
fn stage() -> Stage {
    let mut s = Stage::with(5);
    for (index, scene) in [
        (1, scene("ONE", 0)),
        (3, scene("INNER", 1)),
        (5, scene("TWO", 0)),
    ] {
        s.edit(Edit::AddScene { index, scene });
    }
    assert_eq!(outline(s.live.show()), START);
    s
}

const START: [&str; 8] = ["a0", "ONE", "a1", "  INNER", "a2", "TWO", "a3", "a4"];

#[test]
fn r26_a_row_says_on_which_side_of_a_title_a_cue_falls() {
    let mut s = stage();
    s.edit(Edit::AddCue {
        index: 5,
        cue: audio("end of inner"),
    });
    s.edit(Edit::AddCue {
        index: 7,
        cue: audio("start of two"),
    });
    assert_eq!(
        outline(s.live.show()),
        [
            "a0",
            "ONE",
            "a1",
            "  INNER",
            "a2",
            "end of inner",
            "TWO",
            "start of two",
            "a3",
            "a4"
        ]
    );
    let moved = s.ids()[0];
    s.edit(Edit::MoveCue { cue: moved, to: 1 });
    assert_eq!(outline(s.live.show())[..3], ["ONE", "a0", "a1"]);
}

#[test]
fn r26_no_level_is_skipped() {
    let mut s = Stage::with(1);
    s.edit(Edit::AddScene {
        index: 0,
        scene: scene("A", 5),
    });
    s.edit(Edit::AddScene {
        index: 9,
        scene: scene("B", 7),
    });
    s.edit(Edit::AddScene {
        index: 9,
        scene: scene("C", 7),
    });
    assert_eq!(outline(s.live.show()), ["A", "a0", "  B", "    C"]);
}

#[test]
fn r27_go_passes_from_a_scene_to_the_next() {
    let mut s = stage();
    let ids = s.ids();
    let fired: Vec<_> = (0..5).flat_map(|_| started(&s.go())).collect();
    assert_eq!(fired, ids);
    assert_eq!(s.go(), notice(Notice::EndOfList));
}

#[test]
fn r27_titles_do_not_move_the_standby() {
    let mut s = stage();
    s.go();
    let standby = s.live.standby();
    s.edit(Edit::AddScene {
        index: 0,
        scene: scene("NEW", 0),
    });
    let one = id(&s, "ONE");
    s.edit(Edit::RemoveScene {
        scene: one,
        with_contents: false,
    });
    assert_eq!(s.live.standby(), standby);
}

#[test]
fn r28_a_scene_moves_with_all_it_holds() {
    let mut s = stage();
    let one = id(&s, "ONE");
    s.edit(Edit::MoveScene {
        scene: one,
        to: usize::MAX,
    });
    assert_eq!(
        outline(s.live.show()),
        ["a0", "TWO", "a3", "a4", "ONE", "a1", "  INNER", "a2"]
    );
    s.apply(Command::Undo);
    assert_eq!(outline(s.live.show()), START);
}

#[test]
fn r28_a_scene_takes_no_cue_from_the_one_where_it_lands() {
    let mut s = stage();
    let one = id(&s, "ONE");
    // Between `a3` and `a4`: it goes after both.
    s.edit(Edit::MoveScene { scene: one, to: 3 });
    assert_eq!(
        outline(s.live.show()),
        ["a0", "TWO", "a3", "a4", "ONE", "a1", "  INNER", "a2"]
    );
    // At the start `a0` would be its own.
    s.edit(Edit::MoveScene { scene: one, to: 0 });
    assert_eq!(outline(s.live.show()), START);
}

#[test]
fn r28_a_scene_goes_out_and_in_with_its_scenes() {
    let mut s = stage();
    let mut two = s.live.show().scenes[2].clone();
    two.depth = 1;
    s.edit(Edit::UpdateScene(two));
    let mut one = s.live.show().scenes[0].clone();
    one.name = "FIRST".into();
    s.edit(Edit::UpdateScene(one));
    assert_eq!(
        outline(s.live.show()),
        ["a0", "FIRST", "a1", "  INNER", "a2", "  TWO", "a3", "a4"]
    );
    s.edit(Edit::AddScene {
        index: 0,
        scene: scene("ACT", 0),
    });
    let mut first = s.live.show().scenes[1].clone();
    first.depth = 1;
    s.edit(Edit::UpdateScene(first));
    assert_eq!(
        outline(s.live.show()),
        [
            "ACT",
            "a0",
            "  FIRST",
            "a1",
            "    INNER",
            "a2",
            "    TWO",
            "a3",
            "a4"
        ]
    );
}

#[test]
fn r28_removing_a_title_keeps_its_cues() {
    let mut s = stage();
    let ids = s.ids();
    let one = id(&s, "ONE");
    s.edit(Edit::RemoveScene {
        scene: one,
        with_contents: false,
    });
    assert_eq!(
        outline(s.live.show()),
        ["a0", "a1", "INNER", "a2", "TWO", "a3", "a4"]
    );
    assert_eq!(s.ids(), ids);
}

#[test]
fn r28_removing_all_a_scene_holds() {
    let mut s = stage();
    let one = id(&s, "ONE");
    s.edit(Edit::RemoveScene {
        scene: one,
        with_contents: true,
    });
    assert_eq!(outline(s.live.show()), ["a0", "TWO", "a3", "a4"]);
}

#[test]
fn r15_a_scene_that_sounds_is_not_removed_with_its_cues() {
    let mut s = stage();
    s.go();
    s.go();
    let (cue, one) = (s.ids()[1], id(&s, "ONE"));
    assert_eq!(
        s.edit(Edit::RemoveScene {
            scene: one,
            with_contents: true
        }),
        notice(Notice::CueSounding(cue))
    );
    assert_eq!(outline(s.live.show()), START);
}

#[test]
fn r29_a_new_cue_is_offered_the_next_number_of_its_scene() {
    let mut s = stage();
    s.edit(Edit::Renumber(None));
    let show = s.live.show();
    assert_eq!(
        numbers(show),
        ["1", "2", "2.1", "2.2", "2.2.1", "3", "3.1", "3.2"]
    );
    for (index, number) in [
        (0, "4"),
        (1, "4"),
        (2, "2.3"),
        (3, "2.3"),
        (5, "2.2.2"),
        (6, "3.3"),
        (usize::MAX, "3.3"),
    ] {
        assert_eq!(show.next_cue_number(index), number, "{index}");
    }
    assert_eq!(show.next_scene_number(8, 0), "4");
    assert_eq!(show.next_scene_number(8, 1), "3.3");
    assert_eq!(Show::new("x").next_cue_number(0), "1");
}

#[test]
fn r29_numbers_that_are_not_numbers_offer_something() {
    let mut s = stage();
    for (scene, number) in [("ONE", "II"), ("TWO", "")] {
        let id = id(&s, scene);
        let mut scene = s
            .live
            .show()
            .scenes
            .iter()
            .find(|s| s.id == id)
            .unwrap()
            .clone();
        scene.number = number.into();
        s.edit(Edit::UpdateScene(scene));
    }
    let huge = s.ids()[1];
    s.update(huge, |cue| cue.number = format!("II.{}", u64::MAX));
    let show = s.live.show();
    assert_eq!(show.next_cue_number(3), "");
    // Without a number of its own, a scene gives none.
    assert_eq!(show.next_cue_number(usize::MAX), "");
    s.update(huge, |cue| cue.number = "II.4b".into());
    assert_eq!(s.live.show().next_cue_number(3), "II.1");
}

#[test]
fn r30_numbers_only_change_on_request() {
    let mut s = stage();
    s.edit(Edit::Renumber(None));
    let one = id(&s, "ONE");
    s.edit(Edit::MoveScene {
        scene: one,
        to: usize::MAX,
    });
    let moved = ["1", "3", "3.1", "3.2", "2", "2.1", "2.2", "2.2.1"];
    assert_eq!(numbers(s.live.show()), moved);
    s.edit(Edit::AddCue {
        index: 5,
        cue: audio("new"),
    });
    // One scene keeps its own number, and the others are not touched.
    s.edit(Edit::Renumber(Some(one)));
    assert_eq!(
        numbers(s.live.show()),
        ["1", "3", "3.1", "3.2", "2", "2.1", "2.2", "2.3", "2.3.1"]
    );
    s.edit(Edit::Renumber(None));
    assert_eq!(
        numbers(s.live.show()),
        ["1", "2", "2.1", "2.2", "3", "3.1", "3.2", "3.3", "3.3.1"]
    );
    s.apply(Command::Undo);
    s.apply(Command::Undo);
    s.apply(Command::Undo);
    assert_eq!(numbers(s.live.show()), moved);
}
