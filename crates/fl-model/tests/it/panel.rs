use fl_model::{
    Action, Again, Command, CueId, CueKind, Edit, Event, GroupCue, Mode, NewCue, Notice, Show,
    StopTarget,
};

use crate::support::{Stage, audio, fade, started, started_voice, stop};

/// A list of two cues, and a panel with `cues`, all ready.
fn stage(cues: Vec<NewCue>) -> (Stage, Vec<CueId>) {
    let mut s = Stage::with(2);
    for cue in cues {
        let index = usize::MAX;
        s.edit(Edit::AddButton {
            index,
            cue,
            page: String::new(),
        });
    }
    let ids: Vec<CueId> = s.live.show().panel.iter().map(|b| b.cue.id).collect();
    for id in &ids {
        s.event(Event::MediaReady(*id));
    }
    (s, ids)
}

fn again(s: &mut Stage, cue: CueId, again: Again) {
    let key = String::new();
    s.edit(Edit::UpdateButton {
        cue,
        key,
        again,
        page: String::new(),
    });
}

#[test]
fn r47_the_panel_is_fired_in_both_modes_and_leaves_the_standby() {
    for mode in [Mode::Rehearsal, Mode::Show] {
        let (mut s, panel) = stage(vec![audio("horn")]);
        s.apply(Command::SetMode(mode));
        let standby = s.live.standby();
        assert_eq!(started(&s.apply(Command::Press(panel[0]))), panel);
        assert_eq!(s.live.standby(), standby);
        // The interval of GO does not count the panel.
        assert_eq!(started(&s.apply(Command::Go { repeat: false })).len(), 1);
    }
}

#[test]
fn r47_go_and_the_standby_never_reach_the_panel() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    let list = s.ids();
    s.apply(Command::Standby(panel[0]));
    assert_eq!(s.live.standby(), Some(list[0]));
    s.go();
    s.go();
    assert_eq!(s.live.standby(), None);
    assert_eq!(s.go(), [Action::Notice(Notice::EndOfList)]);
}

#[test]
fn r47_a_press_is_only_for_the_panel() {
    let (mut s, _) = stage(vec![audio("horn")]);
    s.apply(Command::SetMode(Mode::Show));
    let first = s.ids()[0];
    assert_eq!(s.apply(Command::Press(first)), []);
}

#[test]
fn r47_a_panel_cue_waits_and_loads_as_any_other() {
    let mut horn = audio("horn");
    horn.wait_ms = 300;
    let (mut s, panel) = stage(vec![horn]);
    s.event(Event::MediaLoading(panel[0]));
    assert_eq!(s.apply(Command::Press(panel[0])), []);
    assert_eq!(s.pass(500), []);
    assert!(s.live.timers()[0].loading);
    assert_eq!(started(&s.event(Event::MediaReady(panel[0]))), panel);
}

#[test]
fn r47_what_a_panel_cue_waits_is_discarded_by_the_stops() {
    let mut horn = audio("horn");
    horn.wait_ms = 300;
    let (mut s, panel) = stage(vec![horn]);
    s.apply(Command::Press(panel[0]));
    s.apply(Command::FadeStopAll);
    assert_eq!(s.pass(1000), []);
}

#[test]
fn r47_a_group_and_a_fade_reach_the_panel() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    let group = NewCue::new(
        "g",
        CueKind::Group(GroupCue {
            cues: panel.clone(),
            order: None,
        }),
    );
    for cue in [fade(panel[0], -20.0, false), group] {
        s.edit(Edit::AddCue { index: 0, cue });
    }
    let first = s.ids()[0];
    s.apply(Command::Standby(first));
    assert_eq!(started(&s.go()), panel);
    assert!(matches!(s.go()[..], [Action::Fade { .. }]));
}

#[test]
fn r49_a_press_stops_it_by_default() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    let voice = started_voice(&s.apply(Command::Press(panel[0])));
    s.wait(1000);
    let fade_ms = s.config.stop.fade_ms;
    let stopped = [Action::Stop { voice, fade_ms }];
    assert_eq!(s.apply(Command::Press(panel[0])), stopped);
}

#[test]
fn r49_a_press_may_start_it_again() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    again(&mut s, panel[0], Again::Restart);
    let first = started_voice(&s.apply(Command::Press(panel[0])));
    let actions = s.apply(Command::Press(panel[0]));
    let cut = Action::Stop {
        voice: first,
        fade_ms: 0,
    };
    assert!(actions.contains(&cut));
    assert_eq!(s.live.voices().len(), 1);
}

#[test]
fn r49_a_press_may_stop_but_not_what_the_same_hand_just_started() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    again(&mut s, panel[0], Again::Stop);
    let voice = started_voice(&s.apply(Command::Press(panel[0])));
    s.wait(100);
    assert_eq!(s.apply(Command::Press(panel[0])), []);
    s.wait(1000);
    let fade_ms = s.config.stop.fade_ms;
    let stopped = [Action::Stop { voice, fade_ms }];
    assert_eq!(s.apply(Command::Press(panel[0])), stopped);
    // It is going away: the next one starts it.
    s.wait(1000);
    assert_eq!(started(&s.apply(Command::Press(panel[0]))), panel);
}

#[test]
fn r49_a_press_may_put_another_one_over_it() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    again(&mut s, panel[0], Again::Over);
    for _ in 0..3 {
        let actions = s.apply(Command::Press(panel[0]));
        assert!(matches!(actions[..], [Action::Start { .. }]), "{actions:?}");
    }
    assert_eq!(s.live.voices().len(), 3);
    // All that names the cue reaches the three.
    assert_eq!(s.apply(Command::StopCue(panel[0])).len(), 3);
    s.config.engine.max_voices = 3;
    let full = [Action::Notice(Notice::TooManyVoices(panel[0]))];
    assert_eq!(s.apply(Command::Press(panel[0])), full);
}

#[test]
fn r10_a_fade_reaches_every_voice_of_its_target() {
    let (mut s, panel) = stage(vec![audio("horn")]);
    again(&mut s, panel[0], Again::Over);
    s.apply(Command::Press(panel[0]));
    s.apply(Command::Press(panel[0]));
    s.edit(Edit::AddCue {
        index: 0,
        cue: fade(panel[0], -20.0, false),
    });
    let first = s.ids()[0];
    s.apply(Command::Standby(first));
    assert_eq!(s.go().len(), 2);
}

#[test]
fn r47_the_panel_is_edited_and_undone() {
    let (mut s, panel) = stage(vec![audio("a"), audio("b"), stop(StopTarget::All, 0)]);
    let order =
        |s: &Stage| -> Vec<CueId> { s.live.show().panel.iter().map(|b| b.cue.id).collect() };
    s.edit(Edit::MoveButton {
        cue: panel[2],
        to: 0,
    });
    assert_eq!(order(&s), [panel[2], panel[0], panel[1]]);
    s.update(panel[0], |cue| cue.name = "bell".into());
    assert_eq!(s.live.show().cue(panel[0]).unwrap().name, "bell");
    s.edit(Edit::RemoveCue(panel[0]));
    assert_eq!(order(&s), [panel[2], panel[1]]);
    s.apply(Command::Undo);
    assert_eq!(order(&s), [panel[2], panel[0], panel[1]]);
    assert_eq!(s.ids().len(), 2, "the list is as it was");
}

#[test]
fn r47_a_key_is_of_one_button() {
    let (mut s, panel) = stage(vec![audio("a"), audio("b")]);
    for cue in &panel {
        s.edit(Edit::UpdateButton {
            cue: *cue,
            key: "A".into(),
            again: Again::Restart,
            page: String::new(),
        });
    }
    let keys: Vec<&str> = s.live.show().panel.iter().map(|b| &*b.key).collect();
    assert_eq!(keys, ["", "A"]);
}

#[test]
fn a_show_without_a_panel_is_read_and_a_repeated_id_is_not() {
    let (s, _) = stage(vec![audio("a")]);
    let mut json = serde_json::to_value(s.live.show()).unwrap();
    let read = |json: &serde_json::Value| serde_json::from_value::<Show>(json.clone()).unwrap();
    assert!(read(&json).check().is_ok());
    json["panel"][0]["cue"]["id"] = json["cues"][0]["id"].clone();
    assert!(read(&json).check().is_err());
    json.as_object_mut().unwrap().remove("panel");
    assert!(read(&json).panel.is_empty());
}

#[test]
fn r80_the_pages_are_in_the_order_of_their_first_buttons() {
    let (mut s, panel) = stage(vec![audio("a"), audio("b"), audio("c")]);
    let pages = |s: &Stage| -> Vec<String> {
        let pages = s.live.show().pages();
        pages.into_iter().map(str::to_owned).collect()
    };
    let to = |s: &mut Stage, cue, page: &str| {
        s.edit(Edit::UpdateButton {
            cue,
            key: String::new(),
            again: Again::Restart,
            page: page.into(),
        });
    };
    assert_eq!(pages(&s), [""]);
    to(&mut s, panel[1], "Act 2");
    assert_eq!(pages(&s), ["", "Act 2"]);
    s.edit(Edit::MoveButton {
        cue: panel[1],
        to: 0,
    });
    assert_eq!(pages(&s), ["Act 2", ""]);
    let rename = |s: &mut Stage, from: &str, to: &str| {
        s.edit(Edit::RenamePage {
            from: from.into(),
            to: to.into(),
        });
    };
    rename(&mut s, "", "Act 1");
    assert_eq!(pages(&s), ["Act 2", "Act 1"]);
    // Two pages never become one by their name.
    rename(&mut s, "Act 1", "Act 2");
    assert_eq!(pages(&s), ["Act 2", "Act 1"]);
    // One without buttons is not there, and undo brings it back.
    s.edit(Edit::RemoveCue(panel[1]));
    assert_eq!(pages(&s), ["Act 1"]);
    s.apply(Command::Undo);
    assert_eq!(pages(&s), ["Act 2", "Act 1"]);
}

#[test]
fn r80_a_show_of_before_has_one_page() {
    let (s, _) = stage(vec![audio("a")]);
    let json = serde_json::to_string(s.live.show()).unwrap();
    assert!(!json.contains("page"));
    let show: Show = serde_json::from_str(&json).unwrap();
    assert_eq!(show.pages(), [""]);
}
