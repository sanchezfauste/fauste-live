//! A datagram of OSC, which anybody on the network may send (R65).
#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let _ = fl_control::osc::orders(bytes);
    let mut presses = fl_control::midi::Presses::default();
    for message in bytes.chunks(3) {
        let _ = presses.press(message);
    }
});
