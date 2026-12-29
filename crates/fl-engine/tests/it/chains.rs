use fl_engine::director::{EngineNotice, Happened};
use fl_model::{
    Again, AudioCue, Command, CueId, CueKind, Edit, GroupCue, Media, NewCue, Notice, Show, Then,
};

use crate::support::{BLOCK, Rig, Running, sample};

fn chain(run: &mut Running, cue: CueId, wait_ms: u32, then: Then) {
    let mut new = run.director.live().show().cue(cue).unwrap().clone();
    new.wait_ms = wait_ms;
    new.then = then;
    run.apply(Command::Edit(Edit::UpdateCue(new)));
    run.settle();
}

/// The blocks, of 10 ms, in which something is heard.
fn heard(out: &[f32]) -> Vec<usize> {
    let blocks = out.chunks(BLOCK).enumerate();
    let loud = blocks.filter(|(_, block)| block.iter().any(|s| *s != 0.0));
    loud.map(|(index, _)| index).collect()
}

#[test]
fn r41_a_wait_ends_at_its_moment() {
    let mut rig = Rig::new();
    let cue = rig.cue(BLOCK);
    let mut run = rig.start();
    chain(&mut run, cue, 50, Then::Nothing);
    run.go();
    let state = run.state();
    assert_eq!(state.timers.len(), 1);
    assert_eq!(
        (state.timers[0].cue, state.timers[0].left_secs),
        (cue, 0.05)
    );
    assert!(run.director.is_busy());
    let due = run.director.next_due(run.now).unwrap();
    assert_eq!(due.as_millis(), 50);
    let out = run.left(10);
    assert_eq!(heard(&out), [4]);
    assert_eq!(out[BLOCK * 4], sample(0));
    assert_eq!(run.state().timers, []);
}

#[test]
fn r42_a_follow_sounds_after_the_end() {
    let mut rig = Rig::new();
    let first = rig.cue(BLOCK * 3);
    rig.cue(BLOCK);
    let mut run = rig.start();
    chain(&mut run, first, 0, Then::Follow { after_ms: 100 });
    run.go();
    let blocks = heard(&run.left(30));
    assert_eq!(blocks[..3], [0, 1, 2]);
    assert_eq!(blocks.len(), 4);
    // The end is seen by the director a moment later.
    assert!((13..=15).contains(&blocks[3]), "{blocks:?}");
}

#[test]
fn r43_all_that_a_group_fires_is_kept_ready() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 1;
    rig.config.preload.memory_mb = 0;
    let cues: Vec<CueId> = (0..5).map(|_| rig.cue(100)).collect();
    let mut run = rig.start();
    let group = CueKind::Group(GroupCue {
        cues: cues[1..].to_vec(),
        order: None,
    });
    let add = Edit::AddCue {
        index: 0,
        cue: NewCue::new("all", group),
    };
    run.apply(Command::Edit(add));
    let first = run.director.live().show().cues[0].id;
    run.apply(Command::Standby(first));
    run.settle();
    assert_eq!(run.media(first), Media::Ready);
    run.go();
    assert_eq!(run.director.live().voices().len(), 4);
}

#[test]
fn r44_what_a_chain_reaches_is_loaded_even_without_memory() {
    let mut rig = Rig::new();
    rig.config.preload.cues = 0;
    rig.config.preload.memory_mb = 0;
    let first = rig.cue(100);
    let second = rig.cue(100);
    let last = rig.cue(100);
    let mut run = rig.start();
    chain(&mut run, first, 0, Then::Continue { after_ms: 0 });
    run.go();
    assert_eq!(run.director.live().standby(), Some(last));
    run.left(20);
    let started = run.director.live().voices().iter().any(|v| v.cue == second);
    assert!(run.state().timers.is_empty());
    assert!(!started, "it has sounded and ended");
    assert!(
        !run.notices
            .contains(&EngineNotice::Show(Notice::Broken(second)))
    );
}

#[test]
fn r48_the_first_cues_of_the_panel_are_kept_ready_after_those_of_the_list() {
    let mut rig = Rig::new();
    rig.config.panel.ready = 2;
    rig.cue(100);
    let file = |rig: &Rig, name: &str| {
        let file = crate::support::indexed_wav(rig.dir.path(), name, crate::support::RATE, 100);
        NewCue::new(name, CueKind::Audio(AudioCue::new(file, &Show::new("x"))))
    };
    let cues: Vec<NewCue> = ["a", "b", "c"]
        .map(|n| file(&rig, &format!("{n}.wav")))
        .into();
    let mut run = rig.start();
    for cue in cues {
        let index = usize::MAX;
        run.apply(Command::Edit(Edit::AddButton {
            index,
            cue,
            page: String::new(),
        }));
    }
    run.settle();
    let panel: Vec<CueId> = run
        .director
        .live()
        .show()
        .panel
        .iter()
        .map(|b| b.cue.id)
        .collect();
    let ready: Vec<bool> = panel
        .iter()
        .map(|c| run.media(*c) == Media::Ready)
        .collect();
    assert_eq!(ready, [true, true, false]);

    let again = Again::Over;
    let key = String::new();
    let cue = panel[0];
    run.apply(Command::Edit(Edit::UpdateButton {
        cue,
        key,
        again,
        page: String::new(),
    }));
    run.apply(Command::Press(cue));
    run.apply(Command::Press(cue));
    let out = run.left(1);
    // Two of them, one over the other, from the same block.
    assert!((out[10] - 2.0 * sample(10)).abs() < 1.0e-6);
    // One that was not ready sounds as soon as it is.
    run.apply(Command::Press(panel[2]));
    run.settle();
    assert_eq!(run.director.live().voices().last().unwrap().cue, panel[2]);
}

#[test]
fn i1_what_happens_is_recorded_with_its_moment() {
    let mut rig = Rig::new();
    let a = rig.cue(4800);
    let mut running = rig.open();
    running.director.take_records();
    let at = running.now;
    running.apply(Command::Undo);
    running.go();
    running.hear("main", 100);
    running.settle();
    let records = running.director.take_records();
    assert!(records.iter().all(|record| record.at >= at));
    let what: Vec<Happened> = records.into_iter().map(|record| record.what).collect();
    let go = Happened::Operator(Box::new(Command::Go { repeat: false }));
    assert_eq!(what, [go, Happened::Starts(a), Happened::Ends(a)]);
}
