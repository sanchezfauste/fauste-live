use fl_model::{DeviceRef, Layout, Level, OutputId, Patch, Route, Show};

fn device(name: &str) -> DeviceRef {
    DeviceRef {
        backend: "offline".into(),
        device: name.into(),
    }
}

fn route(name: &str, channels: &[u16]) -> Route {
    Route {
        device: device(name),
        channels: channels.to_vec(),
    }
}

#[test]
fn r18_the_patch_is_not_in_the_show() {
    let mut show = Show::new("x");
    show.add_output("Effects", Layout::Mono);
    let mut patch = Patch::default();
    patch.set(show.outputs[0].id, Some(route("usb", &[0, 1])));
    assert!(!serde_json::to_string(&show).unwrap().contains("usb"));
    let text = serde_json::to_string(&patch).unwrap();
    assert_eq!(serde_json::from_str::<Patch>(&text).unwrap(), patch);
}

#[test]
fn r19_an_output_with_no_patch_has_no_route() {
    let mut patch = Patch::default();
    assert_eq!(patch.route(OutputId(1)), None);
    patch.set(OutputId(1), Some(route("usb", &[0, 1])));
    assert!(patch.route(OutputId(1)).is_some());
    patch.set(OutputId(1), None);
    assert_eq!(patch.route(OutputId(1)), None);
}

#[test]
fn r20_outputs_may_share_channels() {
    let mut patch = Patch::default();
    patch.set(OutputId(1), Some(route("usb", &[0, 1])));
    patch.set(OutputId(2), Some(route("usb", &[0, 1])));
    assert_eq!(patch.route(OutputId(1)), patch.route(OutputId(2)));
}

#[test]
fn r25_send_elsewhere_moves_only_the_lost_outputs() {
    let mut patch = Patch::default();
    patch.set(OutputId(1), Some(route("usb", &[2, 3])));
    patch.set(OutputId(2), Some(route("hdmi", &[0, 1])));
    assert_eq!(patch.affected(&device("usb")), [OutputId(1)]);
    patch.send_elsewhere(&device("usb"), &device("built-in"), 8);
    assert_eq!(patch.route(OutputId(1)), Some(&route("built-in", &[2, 3])));
    assert_eq!(patch.route(OutputId(2)), Some(&route("hdmi", &[0, 1])));
}

#[test]
fn r25_channels_the_new_device_lacks_fall_back_to_its_first() {
    let mut patch = Patch::default();
    patch.set(OutputId(1), Some(route("usb", &[6, 7])));
    patch.set(OutputId(2), Some(route("usb", &[5])));
    patch.send_elsewhere(&device("usb"), &device("built-in"), 2);
    assert_eq!(patch.route(OutputId(1)).unwrap().channels, [0, 1]);
    assert_eq!(patch.route(OutputId(2)).unwrap().channels, [0]);
    // A mono device takes both sides.
    patch.set(OutputId(1), Some(route("usb", &[6, 7])));
    patch.send_elsewhere(&device("usb"), &device("mono"), 1);
    assert_eq!(patch.route(OutputId(1)).unwrap().channels, [0, 0]);
}

#[test]
fn r76_an_output_has_a_level_on_this_computer() {
    let mut patch = Patch::default();
    let output = OutputId(1);
    assert_eq!(patch.level(output), Level::UNITY);
    // With no device, and it stays when it has one and when it is lost.
    patch.set_level(output, Level::new(-6.0));
    assert_eq!(patch.route(output), None);
    patch.set(output, Some(route("usb", &[2, 3])));
    patch.send_elsewhere(&device("usb"), &device("hdmi"), 2);
    assert_eq!(patch.route(output), Some(&route("hdmi", &[0, 1])));
    patch.set(output, None);
    assert_eq!(patch.level(output), Level::new(-6.0));
    let text = serde_json::to_string(&patch).unwrap();
    assert_eq!(serde_json::from_str::<Patch>(&text).unwrap(), patch);
    // As it was before.
    patch.set_level(output, Level::UNITY);
    assert_eq!(patch, Patch::default());
}

#[test]
fn r76_a_patch_of_before_opens_at_unity() {
    let old = r#"{"1":{"device":{"backend":"offline","device":"usb"},"channels":[2,3]}}"#;
    let patch: Patch = serde_json::from_str(old).unwrap();
    assert_eq!(patch.route(OutputId(1)), Some(&route("usb", &[2, 3])));
    assert_eq!(patch.level(OutputId(1)), Level::UNITY);
}
