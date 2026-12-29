//! Groups that fire their cues one after another (spec of phase 8, §3.5).

use fl_model::{
    Action, Command, CueId, CueKind, Event, GroupCue, InOrder, Level, Loop, Media, NewCue, Notice,
    Patch, Problem, Seen, StopTarget, Then, VoiceId, WaitCue, check,
};

use crate::support::{NOWHERE, Stage, audio, started, started_voice, stop};

/// Cues 3, 4… and the group, which is the first of the list. `times` and
/// `crossfade_ms` are its own.
fn playlist(items: Vec<NewCue>, times: u32, crossfade_ms: u32) -> (Stage, CueId, Vec<CueId>) {
    let cues: Vec<CueId> = (0..items.len()).map(|n| CueId(n as u64 + 3)).collect();
    let order = InOrder {
        crossfade_ms,
        times,
    };
    let group = CueKind::Group(GroupCue {
        cues: cues.clone(),
        order: Some(order),
    });
    let mut all = vec![NewCue::new("list", group)];
    all.extend(items);
    let s = Stage::new(all);
    let ids = s.ids();
    assert_eq!(ids[1..], cues);
    (s, ids[0], cues)
}

fn songs(n: usize) -> Vec<NewCue> {
    (0..n).map(|n| audio(&format!("s{n}"))).collect()
}

fn wait(duration_ms: u32) -> NewCue {
    NewCue::new("w", CueKind::Wait(WaitCue { duration_ms }))
}

fn stops(actions: &[Action]) -> Vec<(VoiceId, u32)> {
    let stops = actions.iter().filter_map(|action| match action {
        Action::Stop { voice, fade_ms } => Some((*voice, *fade_ms)),
        _ => None,
    });
    stops.collect()
}

/// The last voice that started, ended by itself.
fn end(s: &mut Stage) -> Vec<Action> {
    let last = s.live.voices().last().unwrap().id;
    s.wait(1000);
    s.event(Event::VoiceEnded(last))
}

#[test]
fn r97_each_cue_is_fired_when_the_one_before_ends() {
    let (mut s, group, cues) = playlist(songs(3), 1, 0);
    assert_eq!(started(&s.go()), [cues[0]]);
    let going = s.live.going()[0];
    assert_eq!((going.group, going.cue), (group, Some(cues[0])));
    assert_eq!((going.place, going.count), (1, 3));
    assert!(started(&s.pass(5000)).is_empty());
    assert_eq!(started(&end(&mut s)), [cues[1]]);
    assert_eq!(started(&end(&mut s)), [cues[2]]);
    assert!(started(&end(&mut s)).is_empty());
    assert!(s.live.going().is_empty());
}

#[test]
fn r97_the_waits_of_its_cues_count_and_what_follows_them_does_not() {
    let mut items = songs(2);
    items[0].then = Then::Continue { after_ms: 0 };
    items[1].wait_ms = 500;
    let (mut s, _, cues) = playlist(items, 1, 0);
    assert_eq!(started(&s.go()), [cues[0]]);
    assert!(started(&end(&mut s)).is_empty());
    assert!(started(&s.pass(490)).is_empty());
    assert_eq!(started(&s.pass(10)), [cues[1]]);
}

#[test]
fn r97_it_is_repeated_a_number_of_times_or_until_it_is_stopped() {
    for times in [2, 0] {
        let (mut s, group, cues) = playlist(songs(2), times, 0);
        s.go();
        assert_eq!(started(&end(&mut s)), [cues[1]]);
        assert_eq!(started(&end(&mut s)), [cues[0]]);
        assert_eq!(started(&end(&mut s)), [cues[1]]);
        let more = started(&end(&mut s));
        if times == 2 {
            assert!(more.is_empty() && s.live.going().is_empty());
        } else {
            assert_eq!(more, [cues[0]]);
            s.apply(Command::StopCue(group));
            assert!(s.live.going().is_empty());
        }
    }
}

#[test]
fn r97_a_group_at_once_inside_it_ends_with_its_last_cue() {
    let mut items = songs(3);
    let inner = CueKind::Group(GroupCue {
        cues: vec![CueId(3), CueId(4)],
        order: None,
    });
    items.push(NewCue::new("both", inner));
    let (mut s, group, cues) = playlist(items, 1, 0);
    s.update(group, |cue| {
        cue.kind = CueKind::Group(GroupCue {
            cues: vec![CueId(6), CueId(5)],
            order: Some(InOrder::default()),
        });
    });
    assert_eq!(started(&s.go()), [cues[0], cues[1]]);
    assert!(started(&end(&mut s)).is_empty());
    let first = s.live.voices()[0].id;
    assert_eq!(started(&s.event(Event::VoiceEnded(first))), [cues[2]]);
}

#[test]
fn r97_a_group_at_once_may_hold_one_in_order() {
    let (mut s, group, cues) = playlist(songs(2), 1, 0);
    let outer = CueKind::Group(GroupCue {
        cues: vec![group],
        order: None,
    });
    let mut outer = NewCue::new("outer", outer);
    outer.then = Then::Follow { after_ms: 0 };
    s.edit(fl_model::Edit::AddCue {
        index: 0,
        cue: outer,
    });
    let outer = s.ids()[0];
    // After the outer one comes the group itself.
    s.update(group, |cue| cue.off = false);
    s.apply(Command::Standby(outer));
    assert_eq!(started(&s.go()), [cues[0]]);
    assert_eq!(started(&end(&mut s)), [cues[1]]);
    // It follows the last one of all.
    assert_eq!(started(&end(&mut s)), [cues[0]]);
}

#[test]
fn r97_fired_again_it_starts_over() {
    let (mut s, group, cues) = playlist(songs(2), 1, 0);
    s.go();
    end(&mut s);
    let old = s.live.voices()[0].id;
    let again = s.apply(Command::Play(group));
    assert_eq!(stops(&again), [(old, 0)]);
    assert_eq!(started(&again), [cues[0]]);
    assert_eq!(s.live.going().len(), 1);
}

#[test]
fn r98_two_cues_cross() {
    let (mut s, _, cues) = playlist(songs(2), 1, 2000);
    let first = started_voice(&s.go());
    assert_eq!(s.live.crosses(first), Some((cues[1], 2000)));
    s.wait(5000);
    // The engine makes it shorter for a short cue.
    let crossed = s.event(Event::Crosses {
        voice: first,
        fade_ms: 1500,
    });
    let fades: Vec<_> = crossed
        .iter()
        .filter_map(|action| match action {
            Action::Fade {
                voice,
                to,
                duration_ms,
                stop,
                ..
            } => Some((*voice == first, to.db(), *duration_ms, *stop)),
            _ => None,
        })
        .collect();
    assert_eq!(
        fades,
        [
            (true, Level::OFF.db(), 1500, true),
            (false, 0.0, 1500, false)
        ]
    );
    assert!(crossed.iter().any(
        |action| matches!(action, Action::Start { level, cue, .. } if *level == Level::OFF && *cue == cues[1])
    ));
    assert!(started(&s.event(Event::VoiceEnded(first))).is_empty());
    let second = s.live.voices()[0].id;
    assert_eq!(s.live.crosses(second), None, "it is the last");
    assert!(s.live.voices()[0].level == Level::UNITY);
}

#[test]
fn r98_only_two_audio_cues_without_a_wait() {
    let mut late = songs(2);
    late[1].wait_ms = 100;
    for items in [late, vec![audio("a"), wait(100)], songs(1)] {
        let (mut s, ..) = playlist(items, 0, 2000);
        let first = started_voice(&s.go());
        assert_eq!(s.live.crosses(first), None);
        let ignored = s.event(Event::Crosses {
            voice: first,
            fade_ms: 1000,
        });
        assert_eq!(ignored, []);
    }
    let (mut s, _, cues) = playlist(songs(2), 0, 2000);
    let first = started_voice(&s.go());
    s.event(Event::MediaLoading(cues[1]));
    assert_eq!(s.live.crosses(first), None, "it would be late");
    s.event(Event::MediaReady(cues[1]));
    s.apply(Command::PauseAll);
    assert_eq!(s.live.crosses(first), None);
}

#[test]
fn r99_one_that_is_broken_is_left_out_with_a_notice() {
    let (mut s, group, cues) = playlist(songs(3), 0, 0);
    s.event(Event::MediaBroken(cues[0]));
    assert_eq!(s.live.media(group), Media::Ready);
    let go = s.go();
    assert_eq!(started(&go), [cues[1]]);
    assert_eq!(go[0], Action::Notice(Notice::Broken(cues[0])));
    s.event(Event::MediaBroken(cues[1]));
    s.event(Event::MediaBroken(cues[2]));
    assert_eq!(s.live.media(group), Media::Broken);
    // Nothing of it works any more.
    assert!(started(&end(&mut s)).is_empty());
    assert!(s.live.going().is_empty());
}

#[test]
fn r99_a_round_in_which_nothing_lasts_ends_the_group() {
    let nothing = stop(StopTarget::Cue(CueId(99)), 0);
    let (mut s, ..) = playlist(vec![nothing, wait(0)], 0, 0);
    s.go();
    assert!(s.live.going().is_empty());
    let (mut s, ..) = playlist(vec![wait(10)], 0, 0);
    s.go();
    s.pass(1000);
    assert_eq!(s.live.going().len(), 1);
    // The computer slept.
    s.wait(8 * 3600 * 1000);
    s.pass(10);
    assert_eq!(s.live.going().len(), 1);
}

#[test]
fn r99_the_check_warns_of_one_that_never_ends() {
    let problems = |s: &Stage| {
        let no = |_| false;
        let seen = Seen {
            screen: true,
            video: true,
            broken: &no,
            damaged: &no,
            channels: &|_| None,
            length_ms: &|_| None,
            lost: &[],
            folder: None,
            control: &NOWHERE,
            midi_outputs: &[],
        };
        check(s.live.show(), &Patch::default(), &seen)
    };
    let endless = |s: &mut Stage, id| {
        s.update(id, |cue| {
            if let CueKind::Audio(audio) = &mut cue.kind {
                audio.part.looped = Some(Loop {
                    from_ms: 0,
                    to_ms: 1000,
                    times: None,
                });
            }
        });
    };
    let (mut s, group, cues) = playlist(songs(2), 1, 0);
    let blocked = Problem::Blocked(group);
    assert!(!problems(&s).contains(&blocked));
    endless(&mut s, cues[1]);
    assert!(!problems(&s).contains(&blocked), "nothing comes after it");
    endless(&mut s, cues[0]);
    assert!(problems(&s).contains(&blocked) && blocked.fails());

    // One in order inside another is not fired.
    let (mut s, group, _) = playlist(songs(1), 1, 0);
    let inner = CueKind::Group(GroupCue {
        cues: vec![group],
        order: Some(InOrder::default()),
    });
    s.edit(fl_model::Edit::AddCue {
        index: 9,
        cue: NewCue::new("outer", inner),
    });
    let outer = *s.ids().last().unwrap();
    assert!(problems(&s).contains(&Problem::Blocked(outer)));
    assert!(started(&s.apply(Command::Play(outer))).is_empty());
}

#[test]
fn r100_it_goes_to_the_next_one() {
    for crossfade in [0, 2000] {
        let (mut s, group, cues) = playlist(songs(2), 1, crossfade);
        let first = started_voice(&s.go());
        let next = s.apply(Command::NextIn(group));
        assert_eq!(started(&next), [cues[1]]);
        if crossfade == 0 {
            assert_eq!(stops(&next), [(first, 300)]);
        } else {
            assert!(next.iter().any(
                |a| matches!(a, Action::Fade { voice, duration_ms: 2000, stop: true, .. } if *voice == first)
            ));
        }
        assert!(started(&s.event(Event::VoiceEnded(first))).is_empty());
        // After the last one it ends.
        assert!(started(&s.apply(Command::NextIn(group))).is_empty());
        assert!(s.live.going().is_empty());
        assert_eq!(s.apply(Command::NextIn(group)), []);
    }
}

#[test]
fn r100_to_stop_the_one_that_sounds_stops_the_group() {
    for how in 0..4 {
        let (mut s, group, cues) = playlist(songs(2), 0, 1000);
        let first = started_voice(&s.go());
        match how {
            0 => s.apply(Command::StopCue(cues[0])),
            1 => s.apply(Command::StopCue(group)),
            2 => s.apply(Command::FadeStopAll),
            _ => s.apply(Command::Panic),
        };
        assert!(s.live.going().is_empty(), "{how}");
        assert!(started(&s.event(Event::VoiceEnded(first))).is_empty());
        assert!(started(&s.pass(5000)).is_empty());
    }
}

#[test]
fn r100_what_follows_a_group_follows_its_last_cue() {
    let (mut s, group, _) = playlist(songs(2), 1, 0);
    s.update(group, |cue| cue.then = Then::Follow { after_ms: 100 });
    s.edit(fl_model::Edit::AddCue {
        index: 9,
        cue: audio("after"),
    });
    let after = *s.ids().last().unwrap();
    s.event(Event::MediaReady(after));
    s.go();
    end(&mut s);
    assert!(started(&end(&mut s)).is_empty());
    assert_eq!(started(&s.pass(100)), [after]);
}

#[test]
fn r89_a_group_in_order_is_paused_between_two_cues() {
    let mut items = songs(2);
    items[1].wait_ms = 500;
    let (mut s, _, cues) = playlist(items, 1, 0);
    s.go();
    end(&mut s);
    s.apply(Command::PauseAll);
    assert!(started(&s.pass(3000)).is_empty());
    s.apply(Command::ResumeAll);
    assert_eq!(started(&s.pass(500)), [cues[1]]);
}

#[test]
fn e1_only_the_next_files_of_a_long_group_are_needed() {
    let (mut s, group, cues) = playlist(songs(9), 0, 0);
    assert_eq!(s.live.needs(group), cues[..2]);
    s.event(Event::MediaBroken(cues[0]));
    assert_eq!(s.live.needs(group), cues[1..3]);
    s.go();
    assert_eq!(s.live.coming()[..2], cues[2..4]);
}
