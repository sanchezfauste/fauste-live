use fl_model::{
    Action, AtEnd, Command, CueId, CueKind, Edit, Event, GoToCue, GroupCue, InOrder, Layout, Level,
    Message, MessageCue, Mode, NewCue, NewScene, OutputId, Picture, Row, SceneId, StillCue,
    StopTarget, Then, VoiceId, WaitCue, Wall,
};
use proptest::prelude::*;

use crate::support::{Stage, audio, fade, started, stop};

#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
enum Step {
    Do(Command),
    Tell(Event),
    Turn(CueId),
    /// It repeats until GO, and stops the others.
    Repeat(CueId, bool),
    Wait(u64),
    /// Its file is a video that is seen.
    Seen(CueId, bool),
    /// Its time of the day, in seconds from now.
    Timed(CueId, u32),
}

/// Ids small enough to hit the cues of the show, and to miss sometimes.
fn cue() -> impl Strategy<Value = CueId> {
    (0..14_u64).prop_map(CueId)
}

fn go_to(target: CueId) -> NewCue {
    NewCue::new("j", CueKind::GoTo(GoToCue { target }))
}

fn still(black: bool) -> NewCue {
    let file = (!black).then(|| "s.png".into());
    let still = StillCue {
        file,
        ..StillCue::default()
    };
    NewCue::new("s", CueKind::Still(still))
}

fn message() -> NewCue {
    let message = Message::Osc {
        address: "/a".into(),
        arguments: String::new(),
    };
    let to = "x".into();
    NewCue::new("m", CueKind::Message(MessageCue { to, message }))
}

fn cues() -> impl Strategy<Value = Vec<CueId>> {
    prop::collection::vec(cue(), 0..4)
}

fn step() -> impl Strategy<Value = Step> {
    let new_cue = prop_oneof![
        Just(audio("new")),
        (cue(), -120_f32..20.0, any::<bool>()).prop_map(|(c, db, stop)| fade(c, db, stop)),
        (cue(), 0..3000_u32).prop_map(|(c, ms)| stop(StopTarget::Cue(c), ms)),
        (0..3000_u32).prop_map(|ms| stop(StopTarget::All, ms)),
        cue().prop_map(go_to),
        any::<bool>().prop_map(still),
        Just(message()),
    ];
    let edit = prop_oneof![
        (0..12_usize, new_cue).prop_map(|(index, cue)| Edit::AddCue { index, cue }),
        cue().prop_map(Edit::RemoveCue),
        cue().prop_map(Edit::Duplicate),
        (cue(), 0..12_usize).prop_map(|(cue, to)| Edit::MoveCue { cue, to }),
        cues().prop_map(Edit::RemoveCues),
        cues().prop_map(Edit::DuplicateCues),
        (cues(), 0..12_usize).prop_map(|(cues, to)| Edit::MoveCues { cues, to }),
        (0..12_usize, 0..4_u8).prop_map(|(index, depth)| Edit::AddScene {
            index,
            scene: NewScene {
                number: "1".into(),
                name: "s".into(),
                depth
            },
        }),
        (0..14_u64, 0..12_usize).prop_map(|(id, to)| Edit::MoveScene {
            scene: SceneId(id),
            to
        }),
        (0..14_u64, any::<bool>()).prop_map(|(id, with_contents)| Edit::RemoveScene {
            scene: SceneId(id),
            with_contents,
        }),
        Just(Edit::Renumber(None)),
        Just(Edit::AddOutput {
            name: "o".into(),
            layout: Layout::Mono
        }),
        (0..14_u64).prop_map(|id| Edit::RemoveOutput(OutputId(id))),
    ];
    prop_oneof![
        6 => any::<bool>().prop_map(|repeat| Step::Do(Command::Go { repeat })),
        2 => cue().prop_map(|id| Step::Do(Command::Standby(id))),
        1 => Just(Step::Do(Command::StandbyNext)),
        1 => Just(Step::Do(Command::StandbyPrevious)),
        1 => Just(Step::Do(Command::FadeStopAll)),
        1 => cue().prop_map(|id| Step::Do(Command::StopCue(id))),
        3 => cue().prop_map(|id| Step::Do(Command::Play(id))),
        1 => (cue(), -1.0..9.0).prop_map(|(cue, secs)| Step::Do(Command::Seek { cue, secs })),
        1 => Just(Step::Do(Command::SetMode(Mode::Show))),
        1 => Just(Step::Do(Command::SetMode(Mode::Rehearsal))),
        1 => Just(Step::Do(Command::Panic)),
        1 => Just(Step::Do(Command::Black)),
        2 => (cue(), any::<bool>()).prop_map(|(id, stays)| Step::Seen(id, stays)),
        1 => Just(Step::Do(Command::PauseAll)),
        1 => Just(Step::Do(Command::ResumeAll)),
        1 => (cue(), any::<bool>()).prop_map(|(cue, on)| Step::Do(Command::Repeat { cue, on })),
        1 => cue().prop_map(|id| Step::Do(Command::PauseCue(id))),
        1 => cue().prop_map(|id| Step::Do(Command::ResumeCue(id))),
        3 => edit.prop_map(|edit| Step::Do(Command::Edit(edit))),
        1 => Just(Step::Do(Command::Undo)),
        1 => Just(Step::Do(Command::Redo)),
        4 => cue().prop_map(|id| Step::Tell(Event::MediaReady(id))),
        1 => cue().prop_map(|id| Step::Tell(Event::MediaLoading(id))),
        1 => cue().prop_map(|id| Step::Tell(Event::MediaBroken(id))),
        2 => (0..20_u64).prop_map(|id| Step::Tell(Event::VoiceEnded(VoiceId(id)))),
        2 => cue().prop_map(Step::Turn),
        3 => (cue(), any::<bool>()).prop_map(|(id, clears)| Step::Repeat(id, clears)),
        2 => (cue(), 0..4_u32).prop_map(|(id, secs)| Step::Timed(id, secs)),
        4 => (0..1500_u64).prop_map(Step::Wait),
    ]
}

proptest! {
    #[test]
    fn random_shows_keep_the_invariants(steps in prop::collection::vec(step(), 1..120)) {
        let mut s = Stage::loading(vec![audio("a"), audio("b"), audio("c")]);
        s.config.engine.max_voices = 4;
        for step in steps {
            let standby = s.live.standby();
            let waiting = s.live.waiting();
            let asked = s.live.asked();
            let entering = s.live.entering();
            let played;
            let (actions, may_start) = match step {
                Step::Wait(ms) => {
                    s.wait(ms);
                    let ms = u32::try_from(s.now.as_millis()).unwrap();
                    let is_show = s.live.mode() == Mode::Show;
                    let now = s.now;
                    let actions = s.live.clock(Wall { day: 0, ms }, now, &s.config);
                    for cue in started(&actions) {
                        let show = s.live.show();
                        let timed = show.cue(cue).is_some_and(|cue| cue.at.is_some());
                        prop_assert!(is_show && timed, "only at its time");
                    }
                    continue;
                }
                Step::Timed(id, secs) => {
                    let at = u32::try_from(s.now.as_secs()).unwrap() + secs;
                    if s.live.show().cue(id).is_some() {
                        prop_assert!(started(&s.update(id, |cue| cue.at = Some(at))).is_empty());
                    }
                    continue;
                }
                Step::Turn(id) => {
                    if s.live.show().cue(id).is_some() {
                        prop_assert!(started(&s.update(id, |cue| cue.off = !cue.off)).is_empty());
                    }
                    continue;
                }
                Step::Seen(id, stays) => {
                    if s.live.show().cue(id).is_some() {
                        s.update(id, |cue| {
                            if let CueKind::Audio(audio) = &mut cue.kind {
                                let at_end = if stays { AtEnd::Stay } else { AtEnd::Black };
                                audio.picture = Some(Picture { at_end, ..Picture::default() });
                            }
                        });
                    }
                    continue;
                }
                Step::Repeat(id, clears) => {
                    if s.live.show().cue(id).is_some_and(|cue| cue.file().is_some()) {
                        let done = s.update(id, |cue| {
                            cue.then = Then::AtGo;
                            if let CueKind::Audio(audio) = &mut cue.kind {
                                audio.clears = clears.then(Default::default);
                            }
                        });
                        prop_assert!(started(&done).is_empty());
                    }
                    continue;
                }
                Step::Do(command) => {
                    let panic = command == Command::Panic;
                    let dark = matches!(command, Command::Panic | Command::Black | Command::FadeStopAll);
                    let go = command == Command::Go { repeat: false };
                    let play = match command {
                        Command::Play(id) if s.live.mode() == Mode::Rehearsal => Some(id),
                        _ => None,
                    };
                    played = play.is_some();
                    let actions = s.apply(command);
                    if dark {
                        prop_assert_eq!(s.live.screen().shown, None);
                    }
                    if panic {
                        prop_assert!(s.live.voices().is_empty());
                    }
                    (actions, if go { standby } else { play })
                }
                Step::Tell(event) => {
                    let ready = match event {
                        Event::MediaReady(id) => Some(id),
                        _ => None,
                    };
                    let ended = match event {
                        Event::VoiceEnded(voice) => entering.filter(|e| e.after == voice),
                        _ => None,
                    };
                    let expected = ready.filter(|_| ready == waiting || ready == asked);
                    let may_be_paused = |v: &fl_model::Voice| ended.is_some_and(|e| e.after == v.id) && v.paused;
                    let ended = ended.filter(|_| !s.live.voices().iter().any(may_be_paused));
                    let expected = expected.or(ended.map(|entering| entering.cue));
                    played = ready.is_some() && expected.is_some() && ready != waiting;
                    (s.event(event), expected)
                }
            };

            let starts = started(&actions);
            prop_assert!(starts.len() <= 1, "one GO, one cue");
            if let Some(cue) = starts.first() {
                prop_assert_eq!(Some(*cue), may_start, "only a GO or a play makes a sound");
            }
            if played {
                prop_assert_eq!(s.live.standby(), standby, "a play moves no standby");
            }
            if s.live.mode() == Mode::Show {
                prop_assert_eq!(s.live.asked(), None);
            }
            for action in &actions {
                if let Action::Start { level, .. } | Action::Fade { to: level, .. } = action {
                    prop_assert!((Level::OFF.db()..=12.0).contains(&level.db()));
                }
            }

            let show = s.live.show();
            prop_assert!(!show.outputs.is_empty());
            prop_assert!(s.live.voices().len() <= 4);
            for voice in s.live.voices() {
                prop_assert!(show.cue(voice.cue).is_some());
            }
            if let Some(shown) = s.live.screen().shown {
                prop_assert!(show.cue(shown.cue).is_some_and(|cue| cue.is_seen()));
                let of_it = |v: &fl_model::Voice| Some(v.id) == shown.voice && v.cue == shown.cue;
                prop_assert!(shown.voice.is_none() || s.live.voices().iter().any(of_it));
            }
            if let Some(id) = s.live.standby() {
                prop_assert!(show.cue(id).is_some_and(|cue| cue.rests()));
            }
            if let Some(entering) = s.live.entering() {
                prop_assert_eq!(s.live.standby(), Some(entering.cue));
                prop_assert!(s.live.voices().iter().any(|v| v.id == entering.after && v.stops_at.is_none()));
            }
            if let Some(id) = s.live.waiting() {
                prop_assert_eq!(s.live.standby(), Some(id));
            }
            let mut ids: Vec<_> = show.cues.iter().map(|c| c.id).collect();
            ids.sort();
            ids.dedup();
            prop_assert_eq!(ids.len(), show.cues.len());

            // The rows are the cues in their order, and every scene.
            let (mut cues, mut depths) = (Vec::new(), Vec::new());
            for row in show.rows() {
                match row {
                    Row::Cue(cue) => cues.push(cue.clone()),
                    Row::Scene(scene) => depths.push(scene.depth),
                }
            }
            prop_assert_eq!(&cues, &show.cues);
            prop_assert_eq!(depths.len(), show.scenes.len());
            prop_assert!(depths.first().is_none_or(|first| *first == 0));
            prop_assert!(depths.windows(2).all(|pair| pair[1] <= pair[0] + 1));
        }
    }
}

proptest! {
    /// Any chain ends, also with groups that hold each other, and nothing
    /// that waited sounds after the stops.
    #[test]
    fn random_chains_end_and_the_stops_silence_them(
        cues in prop::collection::vec(
            (0..6_u8, 0..400_u32, 0..3_u8, prop::collection::vec(cue(), 0..5)),
            1..10,
        ),
        off in prop::collection::vec(cue(), 0..4),
        steps in prop::collection::vec((0..6_u8, cue(), 0..600_u64), 1..30),
        panic in any::<bool>(),
    ) {
        let new = cues.into_iter().map(|(kind, ms, then, held)| {
            let target = held.first().copied().unwrap_or(CueId(3));
            let mut cue = match kind {
                0 => audio("a"),
                1 => fade(target, -9.0, ms > 200),
                2 => stop(if ms > 200 { StopTarget::All } else { StopTarget::Cue(target) }, ms),
                3 => NewCue::new("w", CueKind::Wait(WaitCue { duration_ms: ms })),
                4 if ms % 2 == 0 => go_to(target),
                4 if ms % 3 == 0 => message(),
                4 => still(ms > 200),
                _ => {
                    let in_order = InOrder { crossfade_ms: ms, times: ms % 3 };
                    let order = (ms % 2 == 0).then_some(in_order);
                    NewCue::new("g", CueKind::Group(GroupCue { cues: held, order }))
                }
            };
            cue.wait_ms = ms / 100 * 50;
            cue.then = match then {
                0 => Then::Nothing,
                1 => Then::Continue { after_ms: ms / 2 },
                _ => Then::Follow { after_ms: ms / 3 },
            };
            cue
        });
        let mut s = Stage::new(new.collect());
        for id in off {
            if s.live.show().cue(id).is_some() {
                s.update(id, |cue| cue.off = true);
            }
        }
        for (what, id, ms) in steps {
            match what {
                0 | 1 => { s.apply(Command::Go { repeat: false }); }
                2 => { s.apply(Command::StopCue(id)); }
                3 => { s.apply(Command::NextIn(id)); }
                4 => {
                    let first = s.live.voices().first().map(|voice| voice.id);
                    first.map(|voice| s.event(Event::Crosses { voice, fade_ms: 200 }));
                }
                _ => {
                    let first = s.live.voices().first().map(|voice| voice.id);
                    first.map(|voice| s.event(Event::VoiceEnded(voice)));
                }
            }
            s.pass(ms);
        }
        s.apply(if panic { Command::Panic } else { Command::FadeStopAll });
        prop_assert!(s.live.timers().is_empty() && s.live.coming().is_empty() && s.live.going().is_empty());
        let voices: Vec<VoiceId> = s.live.voices().iter().map(|voice| voice.id).collect();
        for voice in voices {
            prop_assert!(started(&s.event(Event::VoiceEnded(voice))).is_empty());
        }
        prop_assert!(started(&s.pass(2000)).is_empty());
    }
}
