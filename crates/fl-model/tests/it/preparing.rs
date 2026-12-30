use fl_model::{
    Action, Again, Colour, Command, CueId, CueKind, Duck, Edit, GroupCue, Level, NewCue, NewScene,
    Notice, Settings, StopTarget, Then, WaitCue,
};

use crate::support::{Stage, audio, stop};

#[test]
fn r111_a_copy_goes_after_its_cue_with_the_next_number() {
    let mut s = Stage::with(2);
    s.edit(Edit::AddScene {
        index: 0,
        scene: NewScene {
            number: "3".into(),
            name: "scene".into(),
            depth: 0,
        },
    });
    s.edit(Edit::Renumber(None));
    let ids = s.ids();
    s.edit(Edit::Duplicate(ids[0]));
    let cues = &s.live.show().cues;
    assert_eq!(cues.len(), 3);
    assert_eq!(
        (cues[1].name.as_str(), cues[1].number.as_str()),
        ("a0", "1.3")
    );
    assert_eq!(cues[1].kind, cues[0].kind);
    assert!(!ids.contains(&cues[1].id));
}

#[test]
fn r111_the_copy_of_a_button_has_no_key() {
    let mut s = Stage::with(1);
    s.edit(Edit::AddButton {
        index: 0,
        cue: audio("bell"),
        page: "one".into(),
    });
    let bell = s.live.show().panel[0].cue.id;
    s.edit(Edit::UpdateButton {
        cue: bell,
        key: "B".into(),
        again: Again::Over,
        page: "one".into(),
    });
    s.edit(Edit::Duplicate(bell));
    let panel = &s.live.show().panel;
    assert_eq!(panel.len(), 2);
    assert_eq!(panel[0].key, "B");
    assert_eq!((panel[1].key.as_str(), panel[1].again), ("", Again::Over));
    assert_eq!(panel[1].page, "one");
    assert_ne!(panel[1].cue.id, bell);
    assert_eq!(s.live.show().cues.len(), 1);
}

#[test]
fn r112_only_the_settings_that_were_chosen_are_pasted() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.update(ids[0], |cue| {
        cue.colour = Some(Colour::Red);
        cue.wait_ms = 500;
        cue.then = Then::Follow { after_ms: 100 };
        let CueKind::Audio(audio) = &mut cue.kind else {
            unreachable!()
        };
        audio.level = Level::new(-9.0);
        audio.part.from_ms = 700;
        audio.part.fade_in_ms = 40;
        audio.duck = Some(Duck::default());
    });
    let (from, to) = (&s.live.show().cues[0], &s.live.show().cues[1]);
    let none = Settings {
        levels: false,
        fades: false,
        times: false,
        others: false,
        colour: false,
    };
    assert_eq!(to.with_settings(from, none), **to);
    let all = Settings {
        levels: true,
        fades: true,
        times: true,
        others: true,
        colour: true,
    };
    let pasted = to.with_settings(from, all);
    assert_eq!((pasted.id, &pasted.name), (to.id, &to.name));
    assert_eq!((pasted.wait_ms, pasted.then), (from.wait_ms, from.then));
    assert_eq!(pasted.colour, Some(Colour::Red));
    let (CueKind::Audio(new), CueKind::Audio(old)) = (&pasted.kind, &to.kind) else {
        unreachable!()
    };
    assert_eq!(new.level, Level::new(-9.0));
    assert_eq!(new.duck, Some(Duck::default()));
    assert_eq!((new.part.fade_in_ms, new.part.from_ms), (40, 0));
    assert_eq!(new.file, old.file);
}

#[test]
fn r112_what_a_kind_does_not_have_is_ignored() {
    let s = Stage::new(vec![
        audio("a"),
        stop(StopTarget::All, 900),
        NewCue::new("wait", CueKind::Wait(WaitCue { duration_ms: 70 })),
    ]);
    let cues = &s.live.show().cues;
    let what = Settings::default();
    assert_eq!(cues[1].with_settings(&cues[0], what), *cues[1]);
    assert_eq!(cues[2].with_settings(&cues[1], what), *cues[2]);
}

fn names(s: &Stage) -> Vec<&str> {
    let cues = s.live.show().cues.iter();
    cues.map(|cue| cue.name.as_str()).collect()
}

#[test]
fn r150_several_cues_move_together_in_one_step() {
    let mut s = Stage::with(5);
    let ids = s.ids();
    // The order in which they were chosen does not count.
    let cues = vec![ids[3], ids[0]];
    s.edit(Edit::MoveCues { cues, to: 2 });
    assert_eq!(names(&s), ["a1", "a2", "a0", "a3", "a4"]);
    s.apply(Command::Undo);
    assert_eq!(names(&s), ["a0", "a1", "a2", "a3", "a4"]);
    let cues = vec![ids[1], CueId(999)];
    s.edit(Edit::MoveCues { cues, to: 100 });
    assert_eq!(names(&s), ["a0", "a2", "a3", "a4", "a1"]);
}

#[test]
fn r150_several_cues_are_deleted_in_one_step_or_none_is() {
    let mut s = Stage::with(4);
    let ids = s.ids();
    s.go();
    let actions = s.edit(Edit::RemoveCues(vec![ids[2], ids[0]]));
    assert_eq!(actions, [Action::Notice(Notice::CueSounding(ids[0]))]);
    assert_eq!(names(&s).len(), 4, "one of them sounds (R15)");
    s.edit(Edit::RemoveCues(vec![ids[3], ids[1]]));
    assert_eq!(names(&s), ["a0", "a2"]);
    s.apply(Command::Undo);
    assert_eq!(names(&s).len(), 4);
}

#[test]
fn r151_copies_of_several_go_together_and_act_on_each_other() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.edit(Edit::AddScene {
        index: 0,
        scene: NewScene {
            number: "1".into(),
            name: "scene".into(),
            depth: 0,
        },
    });
    let mut on = |index, target| {
        s.edit(Edit::AddCue {
            index,
            cue: stop(StopTarget::Cue(target), 0),
        });
        s.ids()[index - 1]
    };
    let own = on(4, ids[0]);
    let other = on(5, ids[1]);
    let group = GroupCue {
        cues: vec![ids[0], ids[1]],
        ..GroupCue::default()
    };
    s.edit(Edit::AddCue {
        index: 6,
        cue: NewCue::new("g", CueKind::Group(group)),
    });
    let group = s.ids()[5];
    s.edit(Edit::Renumber(None));
    s.update(ids[0], |cue| cue.at = Some(60));
    s.edit(Edit::DuplicateCues(vec![group, other, own, ids[0]]));
    let cues = &s.live.show().cues;
    assert_eq!(cues.len(), 10);
    let numbers: Vec<&str> = cues[6..].iter().map(|cue| cue.number.as_str()).collect();
    assert_eq!(numbers, ["1.7", "1.8", "1.9", "1.10"]);
    let copy = cues[6].id;
    assert_eq!((cues[6].name.as_str(), cues[6].at), ("a0", None));
    let target = |n: usize| match &cues[n].kind {
        CueKind::Stop(stop) => stop.target,
        _ => unreachable!(),
    };
    assert_eq!(target(7), StopTarget::Cue(copy), "its target was copied");
    assert_eq!(target(8), StopTarget::Cue(ids[1]), "this one was not");
    let CueKind::Group(group) = &cues[9].kind else {
        unreachable!()
    };
    assert_eq!(group.cues, [copy, ids[1]]);
    assert_eq!(target(3), StopTarget::Cue(ids[0]), "the first stays");
    s.apply(Command::Undo);
    assert_eq!(s.ids().len(), 6);
}
