use std::sync::Arc;

use fl_model::{AudioCue, Config, CueKind, Layout, Level, Show};

use crate::support::{audio, fade, show, stop};

#[test]
fn r1_the_order_is_the_list_and_numbers_may_repeat() {
    let mut show = show(vec![audio("b"), audio("a"), audio("c")]);
    for cue in &mut show.cues {
        Arc::make_mut(cue).number = "7".into();
    }
    let names: Vec<_> = show.cues.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["b", "a", "c"]);
    let first = show.cues[0].id;
    assert_eq!(show.next_after(first), Some(show.cues[1].id));
    assert_eq!(show.next_after(show.cues[2].id), None);
}

#[test]
fn r2_a_new_audio_cue_goes_to_the_first_output_only() {
    let mut show = Show::new("x");
    show.add_output("Effects", Layout::Stereo);
    let cue = AudioCue::new("rain.wav".into(), &show);
    assert_eq!(cue.level, Level::UNITY);
    assert_eq!(cue.sends.len(), 1);
    assert_eq!(cue.sends[0].output, show.outputs[0].id);
    assert_eq!(cue.sends[0].level, Level::UNITY);
}

#[test]
fn r17_a_new_show_has_one_stereo_output_called_main() {
    let show = Show::new("x");
    assert_eq!(show.outputs.len(), 1);
    assert_eq!(show.outputs[0].name, "Main");
    assert_eq!(show.outputs[0].layout, Layout::Stereo);
}

#[test]
fn r20_a_mono_output_sums_at_minus_six_decibels() {
    assert_eq!(Layout::Mono.matrix(), [[0.5, 0.5]]);
    assert_eq!(Layout::Stereo.matrix(), [[1.0, 0.0], [0.0, 1.0]]);
}

#[test]
fn a_level_that_is_not_a_number_is_silence() {
    assert_eq!(Level::new(f32::NAN), Level::OFF);
    assert_eq!(Level::new(f32::NEG_INFINITY), Level::OFF);
    assert_eq!(Level::new(500.0).db(), 12.0);
    assert_eq!(Level::OFF.gain(), 0.0);
    assert_eq!(Level::UNITY.gain(), 1.0);
    assert!((Level::new(-20.0).gain() - 0.1).abs() < 1e-6);
    let read: Level = serde_json::from_str("1e30").unwrap();
    assert_eq!(read.db(), 12.0);
}

#[test]
fn a_show_survives_a_round_trip_through_json() {
    let mut show = show(vec![audio("a")]);
    let id = show.cues[0].id;
    show.push(fade(id, -20.0, true));
    show.push(stop(fl_model::StopTarget::All, 0));
    show.push(stop(fl_model::StopTarget::Cue(id), 10));
    let text = serde_json::to_string(&show).unwrap();
    assert_eq!(serde_json::from_str::<Show>(&text).unwrap(), show);
}

#[test]
fn an_id_is_never_used_twice_even_in_a_damaged_file() {
    let mut show = show(vec![audio("a"), audio("b")]);
    let text = serde_json::to_string(&show).unwrap();
    // A file whose counter went back: the next id must still be free.
    let mut value: serde_json::Value = serde_json::from_str(&text).unwrap();
    value["next_id"] = 0.into();
    let mut read: Show = serde_json::from_value(value).unwrap();
    let new = read.push(audio("c"));
    assert!(show.cue(new).is_none());
    assert_eq!(show.push(audio("c")), new);
    assert!(matches!(read.cue(new).unwrap().kind, CueKind::Audio(_)));
}

#[test]
fn config_values_out_of_range_are_corrected_and_named() {
    let mut config = Config::default();
    assert!(config.clamp().is_empty());
    assert_eq!(config.go.min_interval_ms, 300);
    assert_eq!(config.stop.fade_ms, 2000);
    assert_eq!(config.engine.max_voices, 64);
    assert_eq!(config.engine.declick_ms, 5);
    assert_eq!(config.edit.undo_levels, 200);
    config.go.min_interval_ms = 9000;
    config.engine.max_voices = 0;
    assert_eq!(config.clamp(), ["go.min_interval_ms", "engine.max_voices"]);
    assert_eq!(config.go.min_interval_ms, 2000);
    assert_eq!(config.engine.max_voices, 1);
}
