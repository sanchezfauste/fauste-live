use fl_model::{AudioCue, Channels, Command, CueKind, Edit, Patch, Problem, Seen, Show, check};

use crate::support::{NOWHERE, Stage, audio};

fn of(left: &[u16], right: &[u16]) -> Channels {
    Channels {
        left: left.to_vec(),
        right: right.to_vec(),
    }
}

#[test]
fn r50_only_the_channels_that_the_file_has_are_played() {
    let chosen = of(&[4, 9], &[5]);
    assert_eq!(chosen.valid(Some(10)), Some(chosen.clone()));
    assert_eq!(chosen.valid(None), Some(chosen.clone()), "not known yet");
    assert_eq!(chosen.valid(Some(6)), Some(of(&[4], &[5])));
    // One side may be silent if the operator wants.
    assert_eq!(of(&[2], &[]).valid(Some(4)), Some(of(&[2], &[])));
}

#[test]
fn r50_a_choice_with_nothing_to_play_is_never_silence() {
    assert_eq!(of(&[4], &[5]).valid(Some(4)), None);
    assert_eq!(of(&[], &[]).valid(Some(8)), None);
    assert_eq!(of(&[], &[]).valid(None), None);
    // Stereo and mono have nothing to choose.
    assert_eq!(of(&[1], &[0]).valid(Some(2)), None);
}

#[test]
fn r50_the_check_says_when_the_choice_is_ignored() {
    let mut show = Show::new("x");
    let mut cue = audio("a");
    if let CueKind::Audio(audio) = &mut cue.kind {
        audio.channels = Some(Box::new(of(&[4], &[5])));
    }
    let id = show.push(cue);
    show.push(audio("plain"));
    let problems = |count: Option<u16>| {
        let seen = Seen {
            screen: true,
            video: true,
            broken: &|_| false,
            damaged: &|_| false,
            channels: &|_| count,
            length_ms: &|_| None,
            lost: &[],
            folder: None,
            control: &NOWHERE,
            midi_outputs: &[],
        };
        let mut found = check(&show, &Patch::default(), &seen);
        found.retain(|problem| !matches!(problem, Problem::Unassigned(_)));
        found
    };
    assert_eq!(problems(None), []);
    assert_eq!(problems(Some(6)), []);
    for count in [2, 5] {
        assert_eq!(problems(Some(count)), [Problem::ChannelsIgnored(id)]);
    }
    assert!(Problem::ChannelsIgnored(id).fails());
}

#[test]
fn r50_a_choice_on_a_cue_that_sounds_waits_for_the_next_time() {
    let mut stage = Stage::with(1);
    let id = stage.ids()[0];
    stage.go();
    let mut new = stage.live.show().cue(id).unwrap().clone();
    if let CueKind::Audio(audio) = &mut new.kind {
        audio.channels = Some(Box::new(of(&[2], &[3])));
    }
    let done = stage.apply(Command::Edit(Edit::UpdateCue(new)));
    assert_eq!(done, []);
    assert_eq!(stage.live.voices().len(), 1);
}

#[test]
fn a_show_from_before_the_channels_opens() {
    let old = AudioCue::new("a".into(), &Show::new("x"));
    let mut json = serde_json::to_value(&old).unwrap();
    json.as_object_mut().unwrap().remove("channels").unwrap();
    assert_eq!(serde_json::from_value::<AudioCue>(json).unwrap(), old);
}
