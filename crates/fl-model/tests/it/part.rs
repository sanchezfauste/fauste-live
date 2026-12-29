use fl_model::{
    Action, AudioCue, Command, CueKind, Edit, LeaveCue, Level, Loop, NewCue, Notice, Part, Point,
    Show, drawn_db, drawn_gain,
};

use crate::support::{Stage, audio, notice, started_voice};

fn part(from_ms: u32, to_ms: Option<u32>) -> Part {
    Part {
        from_ms,
        to_ms,
        ..Part::default()
    }
}

fn looped(from_ms: u32, to_ms: u32) -> Vec<Loop> {
    vec![Loop {
        from_ms,
        to_ms,
        times: None,
    }]
}

#[test]
fn r39_what_cannot_be_played_is_as_if_it_were_not_there() {
    let good = Part {
        loops: looped(2000, 4000),
        ..part(1000, Some(5000))
    };
    assert_eq!(good.valid(Some(9000)), good);
    assert_eq!(good.valid(None), good);
    // The end is past that of the file, or before the start.
    assert_eq!(part(1000, Some(9500)).valid(Some(9000)), part(1000, None));
    assert_eq!(part(3000, Some(3000)).valid(None), part(3000, None));
    assert_eq!(part(9000, None).valid(Some(9000)), part(0, None));
    // A loop outside the part, too short, backwards or never heard.
    for (from, to) in [(500, 4000), (2000, 5001), (2000, 2049), (4000, 2000)] {
        let bad = Part {
            loops: looped(from, to),
            ..good.clone()
        };
        assert_eq!(bad.valid(Some(9000)).loops, [], "{from} {to}");
    }
    let late = Part {
        loops: looped(2000, 9001),
        ..part(0, None)
    };
    assert_eq!(late.valid(Some(9000)).loops, []);
    assert_eq!(late.valid(None).loops, late.loops);
    let never = Part {
        loops: vec![Loop {
            times: Some(0),
            ..good.loops[0]
        }],
        ..good
    };
    assert_eq!(never.valid(None).loops, []);
}

#[test]
fn r38_the_loop_is_left_by_the_operator_or_by_a_cue() {
    let mut stage = Stage::with(1);
    let id = stage.ids()[0];
    let cue = NewCue::new("leave", CueKind::Leave(LeaveCue { target: id }));
    stage.edit(Edit::AddCue { index: 9, cue });
    let leave = stage.ids()[1];
    stage.apply(Command::Play(leave));
    assert_eq!(stage.apply(Command::LeaveLoop(id)), []);
    let voice = started_voice(&stage.go());
    assert_eq!(
        stage.apply(Command::LeaveLoop(id)),
        [Action::LeaveLoop { voice, all: false }]
    );
    assert_eq!(stage.go(), [Action::LeaveLoop { voice, all: false }]);
    // One that is stopping has no more loop to leave.
    stage.apply(Command::StopCue(id));
    stage.wait(1000);
    assert_eq!(
        stage.apply(Command::Play(leave)),
        notice(Notice::NothingSounding(leave))
    );
}

#[test]
fn r39_a_new_part_does_not_touch_what_sounds() {
    let mut stage = Stage::with(1);
    let id = stage.ids()[0];
    stage.go();
    let actions = stage.update(id, |cue| {
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.part = part(1000, None);
        }
    });
    assert_eq!(actions, []);
}

#[test]
fn a_show_from_before_the_parts_plays_whole() {
    let NewCue { kind, .. } = audio("a");
    let mut old = serde_json::to_value(&kind).unwrap();
    old["audio"].as_object_mut().unwrap().remove("part");
    let kind: CueKind = serde_json::from_value(old).unwrap();
    assert_eq!(
        kind,
        CueKind::Audio(AudioCue::new("a.wav".into(), &Show::new("x")))
    );
}

#[test]
fn r73_the_silences_are_left_out_and_nothing_gets_wider() {
    let length = Some(10_000);
    let trim = |part: Part, sounds| part.trimmed(sounds, length);
    let whole = Part::default();
    assert_eq!(trim(whole.clone(), (500, 9000)), part(500, Some(9000)));
    // One that sounds to its ends stays as it is.
    assert_eq!(trim(whole.clone(), (0, 10_000)), whole);
    assert_eq!(trim(whole.clone(), (500, 10_000)), part(500, None));
    // What the operator chose is inside of what sounds.
    let own = part(2000, Some(4000));
    assert_eq!(trim(own.clone(), (500, 9000)), own);
    assert_eq!(trim(own.clone(), (2500, 9000)), part(2500, Some(4000)));
    assert_eq!(trim(own.clone(), (500, 3000)), part(2000, Some(3000)));
    // What it plays is silent.
    assert_eq!(trim(own.clone(), (5000, 9000)), own);
    // Without the length of the file.
    assert_eq!(whole.trimmed((500, 9000), None), part(500, Some(9000)));
}

#[test]
fn r73_a_loop_is_not_cut_and_the_fades_stay() {
    let own = Part {
        loops: looped(300, 9500),
        fade_in_ms: 100,
        fade_out_ms: 200,
        ..Part::default()
    };
    let new = own.trimmed((500, 9000), Some(10_000));
    let expected = Part {
        from_ms: 300,
        to_ms: Some(9500),
        ..own
    };
    assert_eq!(new, expected);
    assert_eq!(new.valid(Some(10_000)), new);
}

fn point(at_ms: u32, db: f32) -> Point {
    Point {
        at_ms,
        level: Level::new(db),
    }
}

#[test]
fn r143_the_level_is_a_straight_line_in_decibels() {
    let points = [point(1000, 0.0), point(3000, -20.0), point(5000, -100.0)];
    assert_eq!(drawn_db(&[], 50.0), 0.0);
    assert_eq!(drawn_db(&points, 0.0), 0.0);
    assert_eq!(drawn_db(&points, 2000.0), -10.0);
    assert_eq!(drawn_db(&points, 3000.0), -20.0);
    assert_eq!(drawn_db(&points, 9000.0), -60.0);
    assert_eq!(drawn_gain(&points, 9000.0), 0.0);
    assert!((drawn_gain(&points, 3000.0) - 0.1).abs() < 1.0e-6);
    // Two in the same moment are a step.
    let step = [point(1000, 0.0), point(1000, -20.0)];
    assert_eq!(drawn_db(&step, 999.0), 0.0);
    assert_eq!(drawn_db(&step, 1000.0), -20.0);
}

#[test]
fn r144_it_only_lowers_and_is_kept_with_the_part() {
    assert_eq!(drawn_db(&[point(0, 12.0)], 0.0), 0.0);
    let own = Part {
        points: vec![point(500, -6.0), point(9500, 0.0)],
        ..Part::default()
    };
    assert_eq!(own.valid(Some(9000)), own);
    assert_eq!(own.trimmed((1000, 8000), Some(9000)).points, own.points);
    // One that another program left without order is read as it is meant.
    let back = Part {
        points: own.points.iter().rev().copied().collect(),
        ..Part::default()
    };
    assert_eq!(back.valid(None), own);
    // Without any, the show is written as before.
    let plain = serde_json::to_string(&Part::default()).unwrap();
    assert!(!plain.contains("points"), "{plain}");
}

#[test]
fn r147_the_loops_are_in_order_and_never_one_over_another() {
    let many = |loops: &[(u32, u32)]| Part {
        loops: loops.iter().flat_map(|(a, b)| looped(*a, *b)).collect(),
        ..Part::default()
    };
    let bad = many(&[(5000, 6000), (1000, 2000), (1500, 3000), (2000, 2500)]);
    let good = many(&[(1000, 2000), (2000, 2500), (5000, 6000)]);
    assert_eq!(bad.valid(Some(9000)), good);
    assert_eq!(good.valid(Some(9000)), good);
    // A show file may say any number.
    let all: Vec<(u32, u32)> = (0..5000).map(|n| (n * 100, n * 100 + 100)).collect();
    assert_eq!(many(&all).valid(None).loops.len(), fl_model::MOST_LOOPS);
}

#[test]
fn r147_the_loop_of_the_shows_of_before_is_read() {
    let read = |json| serde_json::from_str::<Part>(json).unwrap();
    let one = read(r#"{"looped":{"from_ms":1000,"to_ms":2000}}"#);
    assert_eq!(one.loops, looped(1000, 2000));
    assert_eq!(read(r#"{"looped":null}"#), Part::default());
    let text = serde_json::to_string(&one).unwrap();
    assert_eq!(read(&text), one);
}

#[test]
fn r148_leaving_one_of_several_loops_keeps_the_go_for_the_rest() {
    for (count, still) in [(1, false), (2, true)] {
        let mut stage = Stage::with(2);
        let ids = stage.ids();
        let mut cue = stage.live.show().cue(ids[0]).unwrap().clone();
        cue.then = fl_model::Then::AtGo;
        if let CueKind::Audio(audio) = &mut cue.kind {
            audio.part.loops = [looped(1000, 2000), looped(3000, 4000)].concat();
            audio.part.loops.truncate(count);
        }
        stage.edit(Edit::UpdateCue(cue));
        let voice = started_voice(&stage.go());
        let one = Action::LeaveLoop { voice, all: false };
        assert_eq!(stage.apply(Command::LeaveLoop(ids[0])), [one]);
        assert_eq!(stage.live.holding().is_some(), still);
        let all = Action::LeaveLoop { voice, all: true };
        assert_eq!(stage.go().contains(&all), still, "r149");
    }
}
