//! The strip of an output (R162, R164).

use fl_model::{ControlConfig, Desk, Level, OutputId, Patch, Pickup, Problem, Seen, Show, check};

const MAIN: OutputId = OutputId(1);

#[test]
fn r162_a_muted_output_is_silent_and_keeps_its_level() {
    let mut patch = Patch::default();
    patch.set_level(MAIN, Level::new(-6.0));
    let before = patch.clone();
    patch.set_muted(MAIN, true);
    assert_eq!((patch.gain(MAIN), patch.level(MAIN).db()), (0.0, -6.0));
    // It stays after closing, with no device assigned.
    let text = serde_json::to_string(&patch).unwrap();
    assert_eq!(serde_json::from_str::<Patch>(&text).unwrap(), patch);
    patch.set_muted(MAIN, false);
    assert_eq!(patch, before);
    assert_eq!(patch.gain(MAIN), Level::new(-6.0).gain());
}

#[test]
fn r162_the_check_names_a_muted_output() {
    let show = Show::new("Show");
    let output = show.outputs[0].id;
    let control = ControlConfig::default();
    let seen = Seen {
        broken: &|_| false,
        damaged: &|_| false,
        channels: &|_| None,
        length_ms: &|_| None,
        screen: true,
        video: true,
        lost: &[],
        control: &control,
        midi_outputs: &[],
        folder: None,
    };
    let mut patch = Patch::default();
    let muted = |patch: &Patch| {
        let found = check(&show, patch, &seen);
        found.contains(&Problem::Muted(output))
    };
    assert!(!muted(&patch));
    patch.set_muted(output, true);
    assert!(muted(&patch));
    assert!(Problem::Muted(output).fails());
}

#[test]
fn r164_a_controller_takes_the_level_when_it_passes_by_it() {
    let desk = Desk::OUTPUT;
    let mut pickup = Pickup::default();
    let now = Level::UNITY;
    // From the bottom: nothing until it gets there.
    for step in 0..60_u8 {
        let to = f32::from(step) / 127.0;
        assert_eq!(pickup.moved(to, now), None, "{step}");
    }
    let there = pickup.moved(desk.at(0.0), now);
    assert_eq!(there, Some(Level::UNITY));
    // From then on it goes with it, also far in one step.
    let low = pickup.moved(0.2, now).unwrap();
    assert!((low.db() - desk.db(0.2)).abs() < 0.01);
    assert_eq!(pickup.moved(0.0, low), Some(Level::OFF));
    // The operator moves it on the screen: it lets go.
    let other = Level::new(6.0);
    assert_eq!(pickup.moved(0.1, other), None);
    // A quick hand passes by it between two messages.
    assert!(pickup.moved(1.0, other).is_some());
}

#[test]
fn r164_the_steps_of_a_controller_have_silence_unity_and_the_top() {
    let mut pickup = Pickup::default();
    let mut now = Level::OFF;
    let mut heard = Vec::new();
    for step in 0..=127_u8 {
        now = pickup.moved(f32::from(step) / 127.0, now).unwrap();
        heard.push(now);
    }
    assert_eq!(heard[0], Level::OFF);
    assert!(heard.contains(&Level::UNITY));
    assert!((heard[127].db() - 12.0).abs() < 0.001);
    assert!(heard.windows(2).all(|two| two[0].db() < two[1].db()));
}
