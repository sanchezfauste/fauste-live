use fl_model::{Action, Command, Cue, CueKind, Edit, Layout, Level, Media, Notice, Output};

use crate::support::{Stage, audio, notice, started_voice};

fn set_file(kind: &mut CueKind, file: &str) {
    if let CueKind::Audio(audio) = kind {
        audio.file = file.into();
    }
}

fn set_level(kind: &mut CueKind, db: f32) {
    if let CueKind::Audio(audio) = kind {
        audio.level = Level::new(db);
    }
}

#[test]
fn r15_a_sounding_cue_cannot_be_deleted() {
    let mut s = Stage::with(2);
    let ids = s.ids();
    s.go();
    assert_eq!(
        s.edit(Edit::RemoveCue(ids[0])),
        notice(Notice::CueSounding(ids[0]))
    );
    assert_eq!(s.ids(), ids);
    // While it fades out it still sounds.
    s.apply(Command::FadeStopAll);
    assert_eq!(
        s.edit(Edit::RemoveCue(ids[0])),
        notice(Notice::CueSounding(ids[0]))
    );
    s.apply(Command::Panic);
    assert_eq!(s.edit(Edit::RemoveCue(ids[0])), []);
    assert_eq!(s.ids(), ids[1..]);
}

#[test]
fn r15_nor_change_its_file() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    s.go();
    assert_eq!(
        s.update(id, |c| set_file(&mut c.kind, "other.wav")),
        notice(Notice::CueSounding(id))
    );
    assert_eq!(s.update(id, |c| c.name = "new name".into()), []);
    assert_eq!(s.live.show().cue(id).unwrap().name, "new name");
}

#[test]
fn r15_nor_by_undo() {
    let mut s = Stage::with(1);
    s.edit(Edit::AddCue {
        index: 1,
        cue: audio("new"),
    });
    let new = s.ids()[1];
    s.event(fl_model::Event::MediaReady(new));
    s.apply(Command::Standby(new));
    s.go();
    assert_eq!(s.apply(Command::Undo), notice(Notice::CueSounding(new)));
    assert_eq!(s.ids().len(), 2);
    // The step is not lost.
    s.apply(Command::Panic);
    s.apply(Command::Undo);
    assert_eq!(s.ids().len(), 1);
}

#[test]
fn r15_its_levels_change_at_once() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    let voice = started_voice(&s.go());
    let actions = s.update(id, |c| set_level(&mut c.kind, -6.0));
    let sends = match &s.live.show().cue(id).unwrap().kind {
        CueKind::Audio(audio) => audio.sends.clone(),
        _ => unreachable!(),
    };
    assert_eq!(
        actions,
        [Action::SetLevels {
            voice,
            level: Level::new(-6.0),
            sends
        }]
    );
}

#[test]
fn a_change_of_sends_keeps_the_level_of_a_fade() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    s.edit(Edit::AddCue {
        index: 1,
        cue: crate::support::fade(id, -20.0, false),
    });
    s.go();
    s.go();
    let actions = s.update(id, |c| {
        if let CueKind::Audio(audio) = &mut c.kind {
            audio.sends.clear();
        }
    });
    assert!(
        matches!(&actions[..], [Action::SetLevels { level, .. }] if *level == Level::new(-20.0))
    );
}

#[test]
fn a_name_change_does_not_undo_a_fade() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    s.go();
    assert_eq!(s.update(id, |c| c.notes = "note".into()), []);
}

#[test]
fn r16_undo_and_redo_restore_the_show() {
    let mut s = Stage::with(3);
    let start = s.live.show().clone();
    let ids = s.ids();
    s.edit(Edit::MoveCue { cue: ids[2], to: 0 });
    assert_eq!(s.ids(), [ids[2], ids[0], ids[1]]);
    s.edit(Edit::RemoveCue(ids[0]));
    let end = s.live.show().clone();
    s.apply(Command::Undo);
    s.apply(Command::Undo);
    assert_eq!(s.live.show().cues, start.cues);
    assert_eq!(s.apply(Command::Undo), [], "nothing left");
    s.apply(Command::Redo);
    s.apply(Command::Redo);
    assert_eq!(s.live.show().cues, end.cues);
    assert_eq!(s.apply(Command::Redo), []);
}

#[test]
fn r16_undo_does_not_touch_the_standby_or_the_sound() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.edit(Edit::Rename("Winter".into()));
    s.go();
    assert_eq!(s.apply(Command::Undo), []);
    assert_eq!(s.live.standby(), Some(ids[1]));
    assert_eq!(s.live.voices().len(), 1);
}

#[test]
fn r16_a_turn_of_a_level_is_one_step() {
    let mut s = Stage::with(2);
    let start = s.live.show().clone();
    let turn = |s: &mut Stage, cue: usize, db: f32| {
        let mut cue = Cue::clone(&s.live.show().cues[cue]);
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.level = Level::new(db);
        }
        s.edit(Edit::UpdateCue(cue));
    };
    for step in 1..=5 {
        turn(&mut s, 0, -(step as f32));
        s.wait(500);
    }
    // Another cue, or later, is another step.
    turn(&mut s, 1, -6.0);
    s.wait(1000);
    turn(&mut s, 1, -7.0);
    s.apply(Command::Undo);
    assert_eq!(s.live.show().cues[1].kind, {
        let mut kind = start.cues[1].kind.clone();
        if let CueKind::Audio(audio) = &mut kind {
            audio.level = Level::new(-6.0);
        }
        kind
    });
    s.apply(Command::Undo);
    s.apply(Command::Undo);
    assert_eq!(s.live.show().cues, start.cues);
    assert_eq!(s.apply(Command::Undo), [], "nothing left");
}

#[test]
fn r16_undo_has_a_limit() {
    let mut s = Stage::with(1);
    s.config.edit.undo_levels = 3;
    for i in 0..10 {
        s.edit(Edit::Rename(format!("{i}")));
    }
    for _ in 0..10 {
        s.apply(Command::Undo);
    }
    assert_eq!(s.live.show().name, "6");
}

#[test]
fn r16_a_new_edit_forgets_redo() {
    let mut s = Stage::with(1);
    s.edit(Edit::Rename("a".into()));
    s.apply(Command::Undo);
    s.edit(Edit::Rename("b".into()));
    s.apply(Command::Redo);
    assert_eq!(s.live.show().name, "b");
}

#[test]
fn an_edit_that_changes_nothing_is_not_a_step() {
    let mut s = Stage::with(1);
    s.edit(Edit::Rename("a".into()));
    s.edit(Edit::Rename("a".into()));
    s.edit(Edit::RemoveCue(fl_model::CueId(999)));
    s.apply(Command::Undo);
    assert_eq!(s.live.show().name, "test");
}

#[test]
fn r17_the_last_output_cannot_be_removed() {
    let mut s = Stage::with(1);
    let main = s.live.show().outputs[0].id;
    assert_eq!(s.edit(Edit::RemoveOutput(main)), notice(Notice::LastOutput));
    s.edit(Edit::AddOutput {
        name: "Effects".into(),
        layout: Layout::Mono,
    });
    assert_eq!(s.edit(Edit::RemoveOutput(main)), []);
    assert_eq!(s.live.show().outputs.len(), 1);
}

#[test]
fn removing_an_output_removes_its_sends_and_undo_restores_them() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    let main = s.live.show().outputs[0].id;
    s.edit(Edit::AddOutput {
        name: "Effects".into(),
        layout: Layout::Mono,
    });
    let voice = started_voice(&s.go());
    assert_eq!(
        s.edit(Edit::RemoveOutput(main)),
        [Action::SetLevels {
            voice,
            level: Level::UNITY,
            sends: vec![]
        }]
    );
    let actions = s.apply(Command::Undo);
    assert!(matches!(&actions[..], [Action::SetLevels { sends, .. }] if sends.len() == 1));
    assert!(
        matches!(&s.live.show().cue(id).unwrap().kind, CueKind::Audio(a) if a.sends.len() == 1)
    );
}

#[test]
fn an_output_can_be_renamed() {
    let mut s = Stage::with(0);
    let id = s.live.show().outputs[0].id;
    s.edit(Edit::UpdateOutput(Output {
        id,
        name: "Stage".into(),
        layout: Layout::Mono,
    }));
    assert_eq!(s.live.show().outputs[0].name, "Stage");
}

#[test]
fn deleting_the_standby_moves_it_to_the_next_cue() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    s.apply(Command::StandbyNext);
    s.edit(Edit::RemoveCue(ids[1]));
    assert_eq!(s.live.standby(), Some(ids[2]));
    s.edit(Edit::RemoveCue(ids[2]));
    assert_eq!(s.live.standby(), Some(ids[0]), "the last one left");
}

#[test]
fn the_first_cue_of_an_empty_show_goes_on_standby() {
    let mut s = Stage::with(0);
    assert_eq!(s.live.standby(), None);
    s.edit(Edit::AddCue {
        index: 99,
        cue: audio("a"),
    });
    assert_eq!(s.live.standby(), Some(s.ids()[0]));
}

#[test]
fn a_cue_added_at_the_end_of_a_finished_show_is_not_on_standby() {
    let mut s = Stage::with(1);
    s.go();
    s.edit(Edit::AddCue {
        index: 1,
        cue: audio("b"),
    });
    assert_eq!(s.live.standby(), None);
}

#[test]
fn a_changed_file_is_loading_again() {
    let mut s = Stage::with(1);
    let id = s.ids()[0];
    assert_eq!(s.live.media(id), Media::Ready);
    s.update(id, |c| set_file(&mut c.kind, "other.wav"));
    assert_eq!(s.live.media(id), Media::Loading);
}

#[test]
fn a_waiting_cue_whose_file_changes_is_abandoned() {
    let mut s = Stage::loading(vec![audio("a")]);
    let id = s.ids()[0];
    s.go();
    s.update(id, |c| set_file(&mut c.kind, "other.wav"));
    assert_eq!(s.event(fl_model::Event::MediaReady(id)), []);
}

#[test]
fn an_undone_cue_does_not_give_its_id_to_another() {
    let mut s = Stage::with(0);
    let add = |name| Edit::AddCue {
        index: 0,
        cue: audio(name),
    };
    s.edit(add("a"));
    let first = s.ids()[0];
    s.apply(Command::Undo);
    s.edit(add("b"));
    assert_ne!(s.ids()[0], first);
}

#[test]
fn r74_a_level_brings_the_loudness_to_the_target_under_the_peak() {
    use fl_model::Level;
    let level = |lufs, peak| Level::to_match(lufs, peak, 16, 1).map(Level::db);
    assert_eq!(level(-20.0, -10.0), Some(4.0));
    assert_eq!(level(-10.0, 0.0), Some(-6.0));
    // The peak would go over.
    assert_eq!(level(-30.0, -5.0), Some(4.0));
    // In the steps of the slider, which are 0.1 dB, and never over.
    assert_eq!(level(-30.0, -5.06), Some(4.0));
    assert_eq!(level(-10.0, -20.0), Some(-6.0));
    // And no more than a level can.
    assert_eq!(level(-60.0, -40.0), Some(12.0));
    assert_eq!(level(f64::NAN, 0.0), None);
    assert_eq!(level(-20.0, f64::INFINITY), None);
}

#[test]
fn r75_several_cues_change_in_one_step() {
    let mut s = Stage::with(3);
    let ids = s.ids();
    let voice = started_voice(&s.go());
    let changed = |s: &Stage, id| {
        let mut cue = s.live.show().cue(id).unwrap().clone();
        set_level(&mut cue.kind, -6.0);
        cue
    };
    let mut cues = vec![changed(&s, ids[0]), changed(&s, ids[2])];
    // One that is gone meanwhile.
    let mut gone = cues[0].clone();
    gone.id = fl_model::CueId(999);
    cues.push(gone);
    let before = s.live.show().clone();
    let actions = s.edit(Edit::UpdateCues(cues.clone()));
    assert!(
        matches!(actions[..], [Action::SetLevels { voice: v, .. }] if v == voice),
        "what sounds changes at once: {actions:?}"
    );
    let level = |s: &Stage, id| match &s.live.show().cue(id).unwrap().kind {
        CueKind::Audio(audio) => audio.level.db(),
        _ => unreachable!(),
    };
    assert_eq!(
        ids.iter().map(|id| level(&s, *id)).collect::<Vec<_>>(),
        [-6.0, 0.0, -6.0]
    );
    // The same again is no step.
    s.edit(Edit::UpdateCues(cues));
    s.apply(Command::Undo);
    assert!(s.live.show().cues == before.cues);
}
