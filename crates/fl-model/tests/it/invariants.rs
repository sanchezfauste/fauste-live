use fl_model::{
    Action, Command, CueId, Edit, Event, Layout, Level, Mode, NewScene, OutputId, Row, SceneId,
    StopTarget, VoiceId,
};
use proptest::prelude::*;

use crate::support::{Stage, audio, fade, started, stop};

#[derive(Debug, Clone)]
enum Step {
    Do(Command),
    Tell(Event),
    Wait(u64),
}

/// Ids small enough to hit the cues of the show, and to miss sometimes.
fn cue() -> impl Strategy<Value = CueId> {
    (0..14_u64).prop_map(CueId)
}

fn step() -> impl Strategy<Value = Step> {
    let new_cue = prop_oneof![
        Just(audio("new")),
        (cue(), -120_f32..20.0, any::<bool>()).prop_map(|(c, db, stop)| fade(c, db, stop)),
        (cue(), 0..3000_u32).prop_map(|(c, ms)| stop(StopTarget::Cue(c), ms)),
        (0..3000_u32).prop_map(|ms| stop(StopTarget::All, ms)),
    ];
    let edit = prop_oneof![
        (0..12_usize, new_cue).prop_map(|(index, cue)| Edit::AddCue { index, cue }),
        cue().prop_map(Edit::RemoveCue),
        (cue(), 0..12_usize).prop_map(|(cue, to)| Edit::MoveCue { cue, to }),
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
        3 => edit.prop_map(|edit| Step::Do(Command::Edit(edit))),
        1 => Just(Step::Do(Command::Undo)),
        1 => Just(Step::Do(Command::Redo)),
        4 => cue().prop_map(|id| Step::Tell(Event::MediaReady(id))),
        1 => cue().prop_map(|id| Step::Tell(Event::MediaLoading(id))),
        1 => cue().prop_map(|id| Step::Tell(Event::MediaBroken(id))),
        2 => (0..20_u64).prop_map(|id| Step::Tell(Event::VoiceEnded(VoiceId(id)))),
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
            let played;
            let (actions, may_start) = match step {
                Step::Wait(ms) => {
                    s.wait(ms);
                    continue;
                }
                Step::Do(command) => {
                    let panic = command == Command::Panic;
                    let go = command == Command::Go { repeat: false };
                    let play = match command {
                        Command::Play(id) if s.live.mode() == Mode::Rehearsal => Some(id),
                        _ => None,
                    };
                    played = play.is_some();
                    let actions = s.apply(command);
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
                    let expected = ready.filter(|_| ready == waiting || ready == asked);
                    played = expected.is_some() && ready != waiting;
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
            if let Some(id) = s.live.standby() {
                prop_assert!(show.cue(id).is_some());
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
