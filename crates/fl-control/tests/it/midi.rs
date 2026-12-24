use fl_control::midi::Presses;
use fl_model::Trigger;

/// Which of the values of one controller are presses.
fn presses(values: &[u8]) -> Vec<bool> {
    let mut presses = Presses::default();
    let mut press = |value: &u8| presses.press(&[0xB2, 20, *value]).is_some();
    values.iter().map(&mut press).collect()
}

#[test]
fn r62_each_kind_of_message_is_a_press_of_its_own() {
    let mut presses = Presses::default();
    let note = Trigger::Note {
        channel: 9,
        note: 36,
    };
    let controller = Trigger::Controller {
        channel: 0,
        controller: 64,
    };
    let program = Trigger::Program {
        channel: 15,
        program: 5,
    };
    assert_eq!(presses.press(&[0x99, 36, 100]), Some(note));
    assert_eq!(presses.press(&[0xB0, 64, 127]), Some(controller));
    assert_eq!(presses.press(&[0xCF, 5]), Some(program));
}

#[test]
fn r62_a_release_is_nothing() {
    let mut presses = Presses::default();
    for release in [[0x89, 36, 64], [0x99, 36, 0], [0xB0, 64, 0]] {
        assert_eq!(presses.press(&release), None);
    }
}

#[test]
fn r62_a_pedal_counts_once_however_it_sends() {
    // Down and up.
    assert_eq!(presses(&[127, 0, 127, 0]), [true, false, true, false]);
    // Never up.
    assert_eq!(presses(&[127, 127, 127]), [true, true, true]);
    // One that sweeps, and trembles while it is down.
    let sweep = [10, 50, 70, 100, 127, 126, 127, 90, 40, 5, 80];
    let pressed: Vec<usize> = presses(&sweep)
        .iter()
        .enumerate()
        .filter_map(|(i, pressed)| pressed.then_some(i))
        .collect();
    assert_eq!(pressed, [2, 10]);
}

#[test]
fn r65_what_is_not_understood_is_ignored() {
    let mut presses = Presses::default();
    let odd: [&[u8]; 9] = [
        &[],
        &[0x90],
        &[0x90, 60],
        &[0x90, 200, 100],
        &[0x90, 60, 200],
        &[0xB0, 7, 255],
        &[0xF8],
        &[0xE0, 0, 64],
        &[0xF0, 1, 2, 0xF7],
    ];
    for message in odd {
        assert_eq!(presses.press(message), None, "{message:?}");
    }
}
