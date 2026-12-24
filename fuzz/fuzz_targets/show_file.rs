#![no_main]
//! Any bytes read as a show must open or be refused without panicking, and a
//! show that opens can be run, edited and written.

use std::path::Path;
use std::time::Duration;

use fl_model::{Command, Config, Edit, Event, Live};

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let Ok((doc, _)) = fl_store::read_show(data, Path::new("/shows")) else {
        return;
    };
    let config = Config::default();
    let cues: Vec<_> = doc.show.cues.iter().map(|cue| cue.id).take(50).collect();
    let mut live = Live::new(doc.show, None);
    let mut now = Duration::ZERO;
    for cue in cues {
        now += Duration::from_secs(1);
        let _ = live.on_event(Event::MediaReady(cue), now, &config);
        let _ = live.apply(Command::Standby(cue), now, &config);
        let _ = live.apply(Command::Go { repeat: false }, now, &config);
        let _ = live.apply(Command::Edit(Edit::MoveCue { cue, to: 0 }), now, &config);
    }
    let _ = live.apply(Command::Edit(Edit::Renumber(None)), now, &config);
    let _ = live.apply(Command::Undo, now, &config);
    let _ = live.apply(Command::Panic, now, &config);
    assert!(live.voices().is_empty());
    live.show().check().expect("a show that opened stays valid");
});
