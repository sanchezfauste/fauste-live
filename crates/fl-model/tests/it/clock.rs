//! Cues at a time of the day (spec of phase 8, §3.6).

use fl_model::{Action, Command, CueId, Event, KeptTimes, Live, Mode, NewCue, Notice, Then, Wall};

use crate::support::{Stage, audio, started, started_voice};

const HOUR: u32 = 3600;
const NINE_PM: u32 = 21 * HOUR;

/// Three cues, the second at nine in the evening, and the clock of a wall.
struct Night {
    s: Stage,
    ids: Vec<CueId>,
    wall: Wall,
}

impl Night {
    /// In Show since a minute before.
    fn new() -> Self {
        Self::of(vec![audio("a"), audio("b"), audio("c")])
    }

    fn of(cues: Vec<NewCue>) -> Self {
        let s = Stage::new(cues);
        let ids = s.ids();
        let wall = at(1, NINE_PM - 60);
        let mut night = Self { s, ids, wall };
        let timed = night.ids[1];
        night.s.update(timed, |cue| cue.at = Some(NINE_PM));
        night.s.apply(Command::SetMode(Mode::Show));
        night.look();
        night
    }

    fn look(&mut self) -> Vec<Action> {
        self.s.live.clock(self.wall, self.s.now, &self.s.config)
    }

    /// Both clocks go on, and are looked at every second.
    fn pass(&mut self, secs: u32) -> Vec<Action> {
        let mut actions = Vec::new();
        for _ in 0..secs {
            self.wall = later(self.wall, 1000);
            actions.extend(self.s.pass(1000));
            actions.extend(self.look());
        }
        actions
    }

    /// Only the clock of the wall moves.
    fn jump(&mut self, wall: Wall) -> Vec<Action> {
        self.wall = wall;
        self.look()
    }

    fn on(&mut self, id: CueId) {
        self.s.apply(Command::Standby(id));
    }
}

fn at(day: i64, secs: u32) -> Wall {
    Wall {
        day,
        ms: secs * 1000,
    }
}

fn later(wall: Wall, ms: u32) -> Wall {
    let ms = wall.ms + ms;
    Wall {
        day: wall.day + i64::from(ms / 86_400_000),
        ms: ms % 86_400_000,
    }
}

fn notices(actions: &[Action]) -> Vec<Notice> {
    let notices = actions.iter().filter_map(|action| match action {
        Action::Notice(notice) => Some(*notice),
        _ => None,
    });
    notices.collect()
}

#[test]
fn r101_it_is_fired_at_its_time_once_a_day() {
    let mut night = Night::new();
    let timed = night.ids[1];
    assert!(started(&night.pass(59)).is_empty());
    let fired = night.pass(1);
    assert_eq!(started(&fired), [timed]);
    assert_eq!(notices(&fired), [Notice::AtItsTime(timed)]);
    assert!(started(&night.pass(5000)).is_empty());
    // The clock goes back an hour.
    night.jump(at(1, NINE_PM - 10));
    assert!(started(&night.pass(20)).is_empty());
    night.jump(at(2, NINE_PM - 1));
    assert_eq!(started(&night.pass(1)), [timed]);
}

#[test]
fn r101_with_its_chain_and_only_in_show() {
    let mut night = Night::new();
    let ids = night.ids.clone();
    night.s.apply(Command::SetMode(Mode::Rehearsal));
    let follow = Then::Continue { after_ms: 2000 };
    night.s.update(ids[1], |cue| cue.then = follow);
    assert!(started(&night.pass(120)).is_empty());
    night.s.apply(Command::SetMode(Mode::Show));
    night.jump(at(2, NINE_PM - 1));
    assert_eq!(started(&night.pass(1)), [ids[1]]);
    assert_eq!(started(&night.pass(2)), [ids[2]]);
}

#[test]
fn r101_a_cue_that_is_off_or_a_time_that_no_clock_says_do_nothing() {
    for change in 0..2 {
        let mut night = Night::new();
        let timed = night.ids[1];
        night.s.apply(Command::SetMode(Mode::Rehearsal));
        night.s.update(timed, |cue| match change {
            0 => cue.off = true,
            _ => cue.at = Some(u32::MAX),
        });
        night.s.apply(Command::SetMode(Mode::Show));
        assert!(!night.s.live.follows_clock());
        assert!(notices(&night.pass(120)).is_empty());
    }
}

#[test]
fn r102_on_standby_it_is_as_a_go_and_the_go_that_was_coming_is_ignored() {
    let mut night = Night::new();
    let ids = night.ids.clone();
    night.on(ids[1]);
    assert_eq!(started(&night.pass(60)), [ids[1]]);
    assert_eq!(night.s.live.standby(), Some(ids[2]));
    night.s.wait(1900);
    let go = night.s.apply(Command::Go { repeat: false });
    assert_eq!(notices(&go), [Notice::JustFired(ids[1])]);
    assert!(started(&go).is_empty());
    night.s.wait(200);
    let go = night.s.apply(Command::Go { repeat: false });
    assert_eq!(started(&go), [ids[2]]);
}

#[test]
fn r102_otherwise_the_standby_stays() {
    let mut night = Night::new();
    let ids = night.ids.clone();
    assert_eq!(started(&night.pass(60)), [ids[1]]);
    assert_eq!(night.s.live.standby(), Some(ids[0]));
    let go = night.s.apply(Command::Go { repeat: false });
    assert_eq!(started(&go), [ids[0]], "GO is not for the same cue");

    // Unless it is on one that this chain fires.
    let mut night = Night::new();
    night.s.apply(Command::SetMode(Mode::Rehearsal));
    let follow = Then::Follow { after_ms: 0 };
    night.s.update(ids[1], |cue| cue.then = follow);
    night.s.apply(Command::SetMode(Mode::Show));
    night.on(ids[2]);
    assert_eq!(started(&night.pass(60)), [ids[1]]);
    assert_eq!(night.s.live.standby(), None);
}

#[test]
fn r103_a_show_that_opens_in_show_waits_for_the_operator() {
    let mut night = Night::new();
    let show = night.s.live.show().clone();
    night.s.live = Live::new(show, None).in_mode(Mode::Show);
    for id in night.ids.clone() {
        night.s.event(Event::MediaReady(id));
    }
    assert!(night.s.live.times_wait());
    night.pass(30);
    night.s.apply(Command::AcceptTimes);
    assert!(!night.s.live.times_wait());
    assert_eq!(started(&night.pass(30)), [night.ids[1]]);

    // Not accepted, it goes by without a sound.
    let show = night.s.live.show().clone();
    night.s.live = Live::new(show, None).in_mode(Mode::Show);
    night.jump(at(2, NINE_PM - 1));
    assert!(night.pass(10).is_empty());
    night.s.apply(Command::AcceptTimes);
    assert!(night.pass(10).is_empty());
}

/// Dies, and is back when the clock says so.
fn dies(night: &mut Night, back: Wall) -> Vec<Action> {
    let (show, kept) = (night.s.live.show().clone(), night.s.live.kept_times());
    let kept: KeptTimes = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
    let live = Live::resume(show, night.s.live.standby());
    night.s.live = live.in_mode(Mode::Show).with_times(kept);
    for id in night.ids.clone() {
        night.s.event(Event::MediaReady(id));
    }
    night.jump(back)
}

#[test]
fn r103_after_a_failure_they_go_on_as_they_were() {
    // One second before its time.
    let mut night = Night::new();
    let timed = night.ids[1];
    night.pass(59);
    assert_eq!(started(&dies(&mut night, at(1, NINE_PM + 2))), [timed]);
    // Fired already.
    assert!(started(&dies(&mut night, at(1, NINE_PM + 4))).is_empty());

    // It took too long.
    let mut night = Night::new();
    let missed = dies(&mut night, at(1, NINE_PM + 60));
    assert_eq!(notices(&missed), [Notice::Missed(timed)]);
    assert!(started(&missed).is_empty());

    // Cancelled before.
    let mut night = Night::new();
    night.s.apply(Command::CancelTime(timed));
    assert!(dies(&mut night, at(1, NINE_PM + 1)).is_empty());

    // That was no failure: it is another day.
    let mut night = Night::new();
    assert!(dies(&mut night, at(4, NINE_PM + 1)).is_empty());
    assert!(night.s.live.times_wait());
}

#[test]
fn r104_the_next_one_is_seen_and_can_be_cancelled_for_that_day() {
    let mut night = Night::new();
    let timed = night.ids[1];
    let next = night.s.live.times();
    assert_eq!((next.len(), next[0].cue, next[0].left_secs), (1, timed, 60));
    night.s.apply(Command::CancelTime(timed));
    assert!(night.s.live.times()[0].cancelled);
    night.s.apply(Command::RestoreTime(timed));
    assert!(!night.s.live.times()[0].cancelled);
    night.s.apply(Command::CancelTime(timed));
    assert!(night.pass(120).is_empty());
    // Taking it back is late, and tomorrow it has its time.
    night.s.apply(Command::RestoreTime(timed));
    assert!(night.pass(10).is_empty());
    assert!(!night.s.live.times()[0].cancelled);
    night.jump(at(2, NINE_PM - 1));
    assert_eq!(started(&night.pass(1)), [timed]);
}

#[test]
fn r105_what_is_not_ready_in_time_is_not_fired() {
    let mut night = Night::new();
    let timed = night.ids[1];
    night.s.event(Event::MediaLoading(timed));
    assert!(night.pass(63).is_empty());
    night.s.event(Event::MediaReady(timed));
    assert_eq!(started(&night.pass(1)), [timed]);

    let mut night = Night::new();
    night.s.event(Event::MediaLoading(timed));
    assert_eq!(notices(&night.pass(70)), [Notice::Missed(timed)]);
    night.s.event(Event::MediaReady(timed));
    assert!(started(&night.pass(10)).is_empty());

    let mut night = Night::new();
    night.s.event(Event::MediaBroken(timed));
    assert_eq!(notices(&night.pass(60)), [Notice::Missed(timed)]);
}

#[test]
fn r105_nor_when_all_is_paused_or_the_clock_passed_over_it() {
    let mut night = Night::new();
    let timed = night.ids[1];
    night.s.apply(Command::Go { repeat: false });
    night.s.apply(Command::PauseAll);
    let missed = night.pass(60);
    assert_eq!(notices(&missed), [Notice::Missed(timed)]);

    // The computer slept, or the hour changed.
    let mut night = Night::new();
    let missed = night.jump(at(1, NINE_PM + HOUR));
    assert_eq!(notices(&missed), [Notice::Missed(timed)]);
    assert!(started(&missed).is_empty());
}

#[test]
fn r105_the_stops_end_what_was_late() {
    for stop in [
        Command::FadeStopAll,
        Command::Panic,
        Command::StopCue(CueId(3)),
    ] {
        let mut night = Night::new();
        let timed = night.ids[1];
        assert_eq!(timed, CueId(3));
        night.s.event(Event::MediaLoading(timed));
        night.pass(61);
        night.s.apply(stop);
        night.s.event(Event::MediaReady(timed));
        assert!(started(&night.pass(10)).is_empty());
    }
}

#[test]
fn r106_one_that_go_fired_that_day_is_not_fired_again() {
    let mut night = Night::new();
    let timed = night.ids[1];
    night.on(timed);
    night.s.apply(Command::Go { repeat: false });
    assert!(night.s.live.times().is_empty());
    assert!(started(&night.pass(120)).is_empty());
    night.jump(at(2, NINE_PM - 1));
    assert_eq!(started(&night.pass(1)), [timed]);

    // A GO asked for it, and it enters after the one that repeats.
    let mut first = audio("a");
    first.then = Then::AtGo;
    let mut night = Night::of(vec![first, audio("b")]);
    let after = started_voice(&night.s.apply(Command::Go { repeat: false }));
    night.s.go();
    assert!(night.s.live.entering().is_some());
    assert!(started(&night.pass(60)).is_empty());
    assert_eq!(started(&night.s.event(Event::VoiceEnded(after))), [timed]);
}

#[test]
fn r101_around_midnight() {
    let mut night = Night::new();
    let timed = night.ids[1];
    let set = |night: &mut Night, secs| {
        night.s.apply(Command::SetMode(Mode::Rehearsal));
        night.s.update(timed, |cue| cue.at = Some(secs));
        night.s.apply(Command::SetMode(Mode::Show));
        night.jump(at(5, 24 * HOUR - 2));
    };
    // Seen a moment after the change of the day, two nights.
    set(&mut night, 24 * HOUR - 1);
    for day in [6, 7] {
        night.jump(at(day - 1, 24 * HOUR - 2));
        assert_eq!(started(&night.jump(at(day, 0))), [timed], "{day}");
    }
    let mut night = Night::new();
    set(&mut night, 0);
    assert_eq!(night.s.live.times()[0].left_secs, 2);
    assert_eq!(started(&night.pass(3)), [timed]);
    assert!(started(&night.pass(100)).is_empty());
}

#[test]
fn r111_a_copy_has_no_time() {
    let mut night = Night::new();
    night.s.apply(Command::SetMode(Mode::Rehearsal));
    night.s.edit(fl_model::Edit::Duplicate(night.ids[1]));
    let times = night.s.live.show().cues.iter().filter(|c| c.at.is_some());
    assert_eq!(times.count(), 1);
}
