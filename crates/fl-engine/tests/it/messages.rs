//! Messages to other devices (spec of phase 10, §4).

use crossbeam_channel::bounded;
use fl_engine::director::{EngineNotice, Happened};
use fl_model::{CueKind, Message, MessageCue, NewCue, Then, Unsent};

use crate::support::{RATE, Rig};

fn message(to: &str) -> NewCue {
    let message = Message::Osc {
        address: "/go".into(),
        arguments: "1".into(),
    };
    let to = to.into();
    NewCue::new("", CueKind::Message(MessageCue { to, message }))
}

#[test]
fn r131_a_go_leaves_its_message_and_never_waits_for_it() {
    let mut rig = Rig::new();
    // One fits, and nobody takes it.
    let (out, left) = bounded(1);
    rig.messages = Some(out);
    let mut cues = Vec::new();
    for to in ["Lights", "Desk"] {
        let mut cue = message(to);
        cue.then = Then::Continue { after_ms: 0 };
        cues.push(rig.show.push(cue));
    }
    rig.cue(RATE as usize);
    let mut run = rig.start();
    run.go();
    run.left(5);
    assert_eq!(run.state().voices.len(), 1, "the chain goes on");
    let first = left.try_recv().unwrap();
    assert_eq!((first.cue, first.message.to.as_str()), (cues[0], "Lights"));
    let lost = EngineNotice::NotSent {
        cue: cues[1],
        to: "Desk".into(),
        why: Unsent::Late,
    };
    assert_eq!(run.notices, [lost]);
    let records = run.director.take_records().into_iter();
    let sent: Vec<_> = records
        .filter_map(|record| match record.what {
            Happened::Sends(cue) => Some(cue),
            _ => None,
        })
        .collect();
    assert_eq!(sent, cues);
}
