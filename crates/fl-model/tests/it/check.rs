use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use fl_model::{
    Action, Command, Config, CueId, CueKind, DeviceRef, Edit, GroupCue, Live, Mode, NewCue, Notice,
    Patch, Problem, Route, Seen, Show, StopTarget, check,
};

use crate::support::{Stage, audio, fade, notice, show, stop};

#[test]
fn r51_the_show_is_not_changed_in_show() {
    let mut stage = Stage::with(2);
    let ids = stage.ids();
    stage.edit(Edit::Rename("Winter".into()));
    stage.edit(Edit::Rename("Summer".into()));
    stage.apply(Command::Undo);
    stage.apply(Command::SetMode(Mode::Show));
    for command in [
        Command::Edit(Edit::RemoveCue(ids[1])),
        Command::Undo,
        Command::Redo,
    ] {
        assert_eq!(stage.apply(command), notice(Notice::Locked));
    }
    assert_eq!(stage.live.show().name, "Winter");
    assert_eq!(stage.ids(), ids);
    // What was done before is still there to be undone.
    stage.apply(Command::SetMode(Mode::Rehearsal));
    stage.apply(Command::Redo);
    assert_eq!(stage.live.show().name, "Summer");
}

#[test]
fn r51_the_rest_goes_on_in_show() {
    let mut live = Live::new(show(vec![audio("a"), audio("b")]), None).in_mode(Mode::Show);
    let second = live.show().cues[1].id;
    let config = Config::default();
    let done = live.apply(Command::Standby(second), Duration::ZERO, &config);
    assert!(!done.contains(&Action::Notice(Notice::Locked)));
    assert_eq!(live.standby(), Some(second));
}

fn seen<'a>(
    broken: &'a dyn Fn(CueId) -> bool,
    length_ms: &'a dyn Fn(CueId) -> Option<u32>,
) -> Seen<'a> {
    Seen {
        broken,
        damaged: &|_| false,
        length_ms,
        channels: &|_| None,
        lost: &[],
        folder: None,
    }
}

fn assigned(show: &Show) -> Patch {
    let mut patch = Patch::default();
    for output in &show.outputs {
        let device = DeviceRef {
            backend: "test".into(),
            device: "desk".into(),
        };
        let channels = vec![0, 1];
        patch.set(output.id, Some(Route { device, channels }));
    }
    patch
}

fn problems(show: &Show) -> Vec<Problem> {
    check(show, &assigned(show), &seen(&|_| false, &|_| None))
}

#[test]
fn r52_a_good_show_has_no_problems() {
    let mut good = show(vec![audio("a")]);
    let a = good.cues[0].id;
    good.push(fade(a, -10.0, false));
    good.push(stop(StopTarget::All, 0));
    assert_eq!(problems(&good), []);
}

#[test]
fn r52_what_would_fail_goes_first() {
    let mut bad = show(vec![audio("a"), audio("b"), audio("c"), audio("gone")]);
    let ids: Vec<CueId> = bad.cues.iter().map(|cue| cue.id).collect();
    let gone = ids[3];
    let fades = bad.push(fade(gone, -10.0, false));
    let stops = bad.push(stop(StopTarget::Cue(gone), 0));
    let group = |cues| NewCue::new("", CueKind::Group(GroupCue { cues, order: None }));
    let empty = bad.push(group(Vec::new()));
    let holds = bad.push(group(vec![ids[0], gone]));
    bad.cues.retain(|cue| cue.id != gone);
    for cue in bad.all_cues_mut().filter(|cue| cue.id == ids[1]) {
        if let CueKind::Audio(audio) = &mut Arc::make_mut(cue).kind {
            audio.sends.clear();
        }
    }
    let output = &bad.outputs[0];
    let lost = [output.id];
    let damaged = |cue| cue == ids[0];
    let broken = |cue| cue == ids[2];
    let what = Seen {
        lost: &lost,
        damaged: &damaged,
        ..seen(&broken, &|_| None)
    };
    let found = check(&bad, &Patch::default(), &what);
    let expected = [
        Problem::Lost(output.id),
        Problem::Damaged(ids[0]),
        Problem::NoOutput(ids[1]),
        Problem::Broken(ids[2]),
        Problem::NoTarget(fades),
        Problem::NoTarget(stops),
        Problem::EmptyGroup(empty),
        Problem::NoTarget(holds),
        Problem::Unassigned(output.id),
    ];
    assert_eq!(found, expected);
    let fails: Vec<bool> = found.iter().map(|problem| problem.fails()).collect();
    assert!(fails.is_sorted_by(|a, b| a >= b), "{fails:?}");
    assert!(!Problem::Unassigned(output.id).fails());
}

#[test]
fn r52_what_is_to_be_looked_at() {
    let mut show = Show::new("x");
    let mut cue = audio("/shows/winter/in");
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.part.from_ms = 5000;
    }
    let inside = show.push(cue);
    let outside = show.push(audio("/music/out"));
    let what = Seen {
        folder: Some(Path::new("/shows/winter")),
        ..seen(&|_| false, &|_| Some(4000))
    };
    let found = check(&show, &assigned(&show), &what);
    assert_eq!(
        found,
        [Problem::PartIgnored(inside), Problem::Outside(outside)]
    );
    assert!(!found.iter().any(|problem| problem.fails()));
}
