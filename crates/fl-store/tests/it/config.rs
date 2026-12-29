//! The configuration of this computer.

use fl_model::{Config, Place, ScreenRef};
use fl_store::{load_config, save_config};

#[test]
fn r122_the_screen_of_the_projection_is_remembered() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("config.json");
    let mut config = Config::default();
    config.projection.place = Place::Screen(ScreenRef {
        name: "HDMI-1".into(),
        x: 1920,
        y: 0,
        width: 1920,
        height: 1080,
    });
    config.interface.language = "ca-ES".into();
    save_config(&file, &config).unwrap();
    assert_eq!(load_config(&file), (config, vec![]));
    // One that is not known takes nothing else with it.
    let text = r#"{"projection":{"place":"moon"},"interface":{"language":"ca-ES"}}"#;
    std::fs::write(&file, text).unwrap();
    let (config, warnings) = load_config(&file);
    assert_eq!(config.interface.language, "ca-ES");
    assert_eq!(config.projection.place, Place::None);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
}
