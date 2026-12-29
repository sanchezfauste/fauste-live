//! Cues at a time of the day.

use fl_model::{Command, Edit, Media, Mode, Wall};

use crate::support::{Rig, sample};

#[test]
fn r101_the_director_looks_at_the_clock() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 0;
    rig.config.preload.memory_mb = 0;
    rig.cue(800);
    rig.cue(800);
    let timed = rig.cue(800);
    let mut run = rig.start();
    let mut cue = run.director.live().show().cue(timed).unwrap().clone();
    cue.at = Some(3600);
    run.apply(Command::Edit(Edit::UpdateCue(cue)));
    *run.wall.lock().unwrap() = Wall {
        day: 1,
        ms: 3_599_000,
    };
    run.apply(Command::SetMode(Mode::Show));
    run.settle();
    assert_eq!(run.media(timed), Media::Ready, "it is kept ready");
    let state = run.state();
    assert_eq!((state.times[0].cue, state.times[0].left_secs), (timed, 1));
    let due = run.director.next_due(run.now).unwrap();
    assert_eq!(due.as_millis(), 1000);
    assert!(!run.director.is_busy());
    assert!(run.left(5).iter().all(|value| *value == 0.0));
    run.wall.lock().unwrap().ms = 3_600_000;
    let heard = run.left(5);
    assert!(heard.contains(&sample(0)) && heard.contains(&sample(200)));
}
