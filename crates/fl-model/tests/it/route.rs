//! Moving a sound between outputs (R139 to R142).

use fl_model::{Action, Balance, Command, CueKind, Edit, FadeCue, Layout, Level, OutputId, Send};

use crate::support::{Stage, fade};

fn into(output: OutputId, db: f32) -> Send {
    Send {
        level: Level::new(db),
        ..Send::to(output)
    }
}

/// A sound, a fade of it as `make` leaves it, and a second output.
fn stage(make: impl Fn(&mut FadeCue, [OutputId; 2])) -> (Stage, [OutputId; 2]) {
    let mut s = Stage::with(1);
    let main = s.live.show().outputs[0].id;
    s.apply(Command::Edit(Edit::AddOutput {
        name: "Side".into(),
        layout: Layout::Stereo,
    }));
    let side = s.live.show().outputs[1].id;
    let mut cue = fade(s.ids()[0], -20.0, false);
    if let CueKind::Fade(fade) = &mut cue.kind {
        make(fade, [main, side]);
    }
    s.apply(Command::Edit(Edit::AddCue { index: 1, cue }));
    (s, [main, side])
}

#[test]
fn r139_it_moves_only_the_outputs_that_it_names() {
    let (mut s, [main, side]) = stage(|fade, [_, side]| {
        fade.level = None;
        fade.sends = vec![into(side, -6.0)];
    });
    s.go();
    let actions = s.go();
    let [
        Action::Route {
            sends,
            duration_ms: 4000,
            ..
        },
    ] = &actions[..]
    else {
        panic!("{actions:?}")
    };
    assert_eq!(*sends, [into(side, -6.0)]);
    let voice = &s.live.voices()[0];
    assert_eq!(voice.level, Level::UNITY);
    assert_eq!(voice.sends, [Send::to(main), into(side, -6.0)]);
}

#[test]
fn r139_both_go_in_the_same_time_and_it_can_end_what_it_moved() {
    let (mut s, _) = stage(|fade, [_, side]| fade.sends = vec![into(side, 0.0)]);
    s.go();
    assert!(matches!(
        s.go()[..],
        [
            Action::Route {
                duration_ms: 4000,
                ..
            },
            Action::Fade {
                duration_ms: 4000,
                stop: false,
                ..
            }
        ]
    ));
    let (mut s, _) = stage(|fade, [_, side]| {
        fade.level = None;
        fade.stop_target = true;
        fade.sends = vec![into(side, 0.0)];
    });
    s.go();
    let actions = s.go();
    assert!(
        matches!(actions[..], [Action::Route { .. }, Action::Fade { to, stop: true, .. }]
            if to == Level::UNITY)
    );
}

#[test]
fn r139_a_fade_with_nothing_sounding_says_so() {
    let (mut s, _) = stage(|fade, [_, side]| {
        fade.level = None;
        fade.sends = vec![into(side, 0.0)];
    });
    let fade = s.ids()[1];
    s.apply(Command::Standby(fade));
    assert!(matches!(s.go()[..], [Action::Notice(_)]));
}

#[test]
fn r142_an_edit_changes_only_what_it_touches() {
    let (mut s, [main, side]) = stage(|fade, [main, side]| {
        fade.level = None;
        fade.sends = vec![into(main, -30.0), into(side, 0.0)];
    });
    s.go();
    s.go();
    let id = s.ids()[0];
    let mut cue = s.live.show().cue(id).unwrap().clone();
    let CueKind::Audio(audio) = &mut cue.kind else {
        unreachable!()
    };
    audio.level = Level::new(-3.0);
    s.apply(Command::Edit(Edit::UpdateCue(cue.clone())));
    let voice = &s.live.voices()[0];
    assert_eq!(voice.sends, [into(main, -30.0), into(side, 0.0)]);
    let CueKind::Audio(audio) = &mut cue.kind else {
        unreachable!()
    };
    audio.sends[0].balance = Balance::new(0.5);
    s.apply(Command::Edit(Edit::UpdateCue(cue.clone())));
    let turned = Send {
        balance: Balance::new(0.5),
        ..Send::to(main)
    };
    assert_eq!(s.live.voices()[0].sends, [turned, into(side, 0.0)]);
    // It does not go to that output any more.
    let CueKind::Audio(audio) = &mut cue.kind else {
        unreachable!()
    };
    audio.sends.clear();
    s.apply(Command::Edit(Edit::UpdateCue(cue)));
    assert_eq!(s.live.voices()[0].sends, [into(side, 0.0)]);
}

#[test]
fn r141_a_balance_only_lowers() {
    assert_eq!(Balance::new(0.0).gains(), [1.0, 1.0]);
    assert_eq!(Balance::new(-1.0).gains(), [1.0, 0.0]);
    assert_eq!(Balance::new(0.25).gains(), [0.75, 1.0]);
    assert_eq!(Balance::new(9.0).side(), 1.0);
    assert_eq!(Balance::new(f32::NAN).side(), 0.0);
}

#[test]
fn r139_the_fades_of_before_are_read_and_written_as_they_were() {
    let old =
        r#"{"target":1,"level":-20.0,"duration_ms":4000,"curve":"linear","stop_target":false}"#;
    let read: FadeCue = serde_json::from_str(old).unwrap();
    assert_eq!(read.level, Some(Level::new(-20.0)));
    assert!(read.sends.is_empty());
    assert_eq!(serde_json::to_string(&read).unwrap(), old);
    let send: Send = serde_json::from_str(r#"{"output":1,"level":0.0}"#).unwrap();
    assert!(send.balance.is_centre());
    let far: Send = serde_json::from_str(r#"{"output":1,"level":0.0,"balance":-7}"#).unwrap();
    assert_eq!(far.balance.side(), -1.0);
}

#[test]
fn r139_an_output_that_is_removed_leaves_the_fades() {
    let (mut s, [main, side]) = stage(|fade, [main, side]| {
        fade.sends = vec![into(main, 0.0), into(side, 0.0)];
    });
    s.apply(Command::Edit(Edit::RemoveOutput(side)));
    let show = s.live.show();
    let CueKind::Fade(fade) = &show.cues[1].kind else {
        unreachable!()
    };
    assert_eq!(fade.sends, [into(main, 0.0)]);
}
