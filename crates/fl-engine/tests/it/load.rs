//! Many voices, and many hours (spec §10).

use std::sync::Arc;
use std::time::Duration;

use fl_model::{
    Balance, Clears, Command, CueKind, Curve, Edit, FadeCue, GroupCue, InOrder, Layout, Level,
    Mode, NewCue, Send, StopCue, StopTarget, Then,
};

use crate::support::{BLOCK, RATE, Rig, Running, channel, sample};

#[test]
fn sixty_four_voices_on_four_outputs_lose_nothing() {
    const VOICES: usize = 64;
    const FRAMES: usize = RATE as usize * 4;
    let mut rig = Rig::new();
    rig.backend.add_device("card", 8);
    let mut outputs = vec![rig.show.outputs[0].id];
    outputs.extend(["B", "C", "D"].map(|name| rig.show.add_output(name, Layout::Stereo)));
    for (n, output) in (0_u16..).zip(&outputs) {
        rig.route(*output, "card", &[n * 2, n * 2 + 1]);
    }
    for voice in 0..VOICES {
        rig.cue_into(FRAMES, &[outputs[voice % 4]]);
    }
    let mut run = rig.start();
    let mut heard = Vec::new();
    for _ in 0..VOICES {
        run.go();
        heard.extend(run.hear("card", 1));
    }
    assert_eq!(run.director.live().voices().len(), VOICES);
    heard.extend(run.hear("card", FRAMES / BLOCK));
    for output in 0..4 {
        let left = channel(&heard, output * 2, 8);
        // Voice `v` starts in block `v`. The sums are exact.
        let starts = (output..VOICES).step_by(4).map(|v| v * BLOCK);
        let starts: Vec<usize> = starts.collect();
        for (at, value) in left.iter().enumerate() {
            let sounding = starts.iter().filter_map(|start| at.checked_sub(*start));
            let expected: f32 = sounding.filter(|i| *i < FRAMES).map(sample).sum();
            assert_eq!(*value, expected, "output {output}, frame {at}");
        }
    }
    assert!(run.director.live().voices().is_empty());
}

/// Random numbers that are the same each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

fn operate(run: &mut Running, dice: &mut Dice) {
    let cues: Vec<_> = run.director.live().show().cues.iter().collect();
    let cue = cues[dice.roll(cues.len() as u64) as usize].as_ref().clone();
    match dice.roll(45) {
        0..20 => run.go(),
        20..25 => run.apply(Command::Standby(cue.id)),
        25..27 => run.apply(Command::StandbyNext),
        27..29 => run.apply(Command::StopCue(cue.id)),
        29 => run.apply(Command::FadeStopAll),
        30 => run.apply(Command::Panic),
        31..34 => {
            let mut cue = cue;
            cue.name = dice.roll(1000).to_string();
            run.apply(Command::Edit(Edit::UpdateCue(cue)));
        }
        34 => run.apply(Command::Undo),
        35 => run.device("main").unplug(),
        36..38 => run.apply(Command::PauseAll),
        38..41 => run.apply(Command::ResumeAll),
        41 => {
            let going = run.state().going;
            if let Some(group) = going.first() {
                run.apply(Command::NextIn(group.group));
            }
        }
        42 => run.apply(Command::SetMode(Mode::Show)),
        43 => run.apply(Command::SetMode(Mode::Rehearsal)),
        _ => run.device("main").replug(),
    }
}

/// The memory of this process in KiB, where the system tells it.
fn memory() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with("VmRSS:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Returns the memory after the first tenth and at the end.
fn hours_of_a_show(simulated: Duration, seed: u64) -> (Option<u64>, Option<u64>) {
    let mut rig = Rig::new();
    let mut sounds = Vec::new();
    for n in 0..30 {
        // From effects of half a second to music of a minute.
        let secs = [1, 6, 120][n % 3];
        let last = rig.cue(RATE as usize * secs / 2);
        sounds.push(last);
        if n % 5 == 4 {
            let fade = FadeCue {
                target: last,
                level: (n % 2 == 0).then(|| Level::new(-12.0)),
                sends: vec![Send {
                    level: Level::new(-6.0),
                    balance: Balance::new(0.5),
                    ..Send::to(rig.show.outputs[0].id)
                }],
                duration_ms: 3000,
                curve: Curve::EqualPower,
                stop_target: n % 2 == 0,
            };
            rig.show.push(NewCue::new("", CueKind::Fade(fade)));
            let target = StopTarget::Cue(last);
            let stop = StopCue {
                target,
                fade_ms: 500,
            };
            rig.show.push(NewCue::new("", CueKind::Stop(stop)));
            // The last sounds one after another, until somebody stops them.
            let order = InOrder {
                crossfade_ms: 500,
                times: u32::from(n % 2 == 0),
            };
            let group = GroupCue {
                cues: sounds.split_off(0),
                order: Some(order),
            };
            rig.show.push(NewCue::new("", CueKind::Group(group)));
        }
    }
    // It repeats until GO, stops the others, or has a time of the day.
    for (n, cue) in rig.show.cues.iter_mut().enumerate() {
        let cue = Arc::make_mut(cue);
        let CueKind::Audio(audio) = &mut cue.kind else {
            continue;
        };
        match n % 9 {
            1 => cue.then = Then::AtGo,
            4 => audio.clears = Some(Clears::default()),
            7 => cue.at = Some(n as u32 * 600),
            _ => {}
        }
    }
    let first = rig.show.cues[0].id;
    let mut run = rig.start();
    let mut dice = Dice(seed);
    let blocks = simulated.as_millis() as u64 / 10;
    let (mut early, mut heard) = (None, false);
    let mut next = 0;
    for block in 0..blocks {
        if block == next {
            operate(&mut run, &mut dice);
            next = block + 1 + dice.roll(400);
        }
        run.wall.lock().unwrap().ms = block as u32 * 10;
        heard |= run.left(1).iter().any(|sample| *sample != 0.0);
        run.notices.clear();
        if block == blocks / 10 {
            early = memory();
        }
    }
    assert!(heard);
    // It ends as it began: silent, whole, and ready for the next GO.
    run.device("main").replug();
    run.left(300);
    run.apply(Command::SetMode(Mode::Rehearsal));
    run.apply(Command::Panic);
    run.left(5);
    assert!(run.director.live().voices().is_empty());
    assert!(run.left(20).iter().all(|sample| *sample == 0.0));
    run.apply(Command::Standby(first));
    run.settle();
    run.go();
    assert_eq!(run.left(1)[0], sample(0));
    (early, memory())
}

#[test]
fn ten_minutes_of_a_show() {
    for seed in [1, 2] {
        hours_of_a_show(Duration::from_mins(5), seed);
    }
}

/// `cargo test --release -p fl-engine --test it eight_hours -- --ignored`
#[test]
#[ignore = "takes minutes"]
fn eight_hours_of_a_show() {
    let (early, end) = hours_of_a_show(Duration::from_hours(8), 3);
    if let (Some(early), Some(end)) = (early, end) {
        assert!(end < early + 20_000, "from {early} to {end} KiB");
    }
}
