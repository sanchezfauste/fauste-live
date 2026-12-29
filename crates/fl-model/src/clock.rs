//! Cues that are fired at a time of the day (spec of phase 8, §3.6). It only
//! keeps account; [`crate::Live`] says what each thing does.

use std::collections::BTreeMap;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{CueId, Show};

const DAY_MS: i64 = 86_400_000;

/// A failure is mended in minutes. What was accepted longer ago has to be
/// accepted again (R103).
const FAILURE_MS: i64 = 3 * 3_600_000;

/// How often what is kept says until when the clock was followed.
const KEEP_MS: i64 = 600_000;

/// What the clock of the computer says, in the place where it is. It may jump.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wall {
    /// Any count of the days of the calendar.
    pub day: i64,
    /// Since midnight, as the clock tells it.
    pub ms: u32,
}

impl Wall {
    /// Milliseconds that grow with the days.
    fn whole(self) -> i64 {
        self.day
            .saturating_mul(DAY_MS)
            .saturating_add(self.ms.into())
    }
}

/// What became of the time of a cue in a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Settled {
    /// By its time or by a GO (R106).
    Fired,
    /// By the operator, who can take it back (R104).
    Cancelled,
    Missed,
}

/// The next time of a cue, for the operator (R104).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct NextTime {
    pub cue: CueId,
    /// Rounded up.
    pub left_secs: u32,
    pub cancelled: bool,
}

/// What of the times goes on after a failure (R103).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeptTimes {
    accepted: bool,
    /// Every time until here was attended to.
    since: i64,
    settled: Vec<(CueId, i64, Settled)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    /// The show is in Rehearsal.
    #[default]
    Off,
    /// The operator has not accepted them.
    Waits,
    On,
}

#[derive(Debug, Default)]
pub(crate) struct Times {
    phase: Phase,
    /// The last thing that the clock said.
    seen: Option<i64>,
    since: i64,
    /// By the cue and the day.
    settled: BTreeMap<(CueId, i64), Settled>,
    /// Those whose time came and that are not ready, and until when they are
    /// waited for (R105).
    late: Vec<(CueId, Duration)>,
    restored: Option<KeptTimes>,
    /// The next moment, with the clock of the show.
    next: Option<Duration>,
}

/// The last time that a clock said `secs`, up to `now`.
fn last_before(secs: u32, now: i64) -> i64 {
    let at = now.div_euclid(DAY_MS) * DAY_MS + i64::from(secs) * 1000;
    if at > now { at - DAY_MS } else { at }
}

fn day_of(at: i64) -> i64 {
    at.div_euclid(DAY_MS)
}

impl Times {
    /// The operator goes to Show, which accepts them (R103).
    pub fn accept(&mut self) {
        if self.phase != Phase::On {
            // From now on: what the clock already said is over.
            self.phase = Phase::On;
            self.restored = None;
            self.since = self.seen.unwrap_or(self.since);
        }
    }

    pub fn end(&mut self) {
        self.phase = Phase::Off;
        self.seen = None;
        self.next = None;
        self.late.clear();
        self.restored = None;
    }

    /// The show is opened in Show: nobody accepted them yet.
    pub fn wait(&mut self) {
        self.phase = Phase::Waits;
    }

    pub fn restore(&mut self, kept: KeptTimes) {
        if self.phase == Phase::Waits && kept.accepted {
            self.restored = Some(kept);
        }
    }

    pub fn kept(&self) -> KeptTimes {
        // The clock has not been looked at yet.
        if let Some(kept) = &self.restored {
            return kept.clone();
        }
        let settled = self.settled.iter();
        KeptTimes {
            accepted: self.phase == Phase::On,
            since: self.since,
            settled: settled
                .map(|((cue, day), how)| (*cue, *day, *how))
                .collect(),
        }
    }

    pub fn is_on(&self) -> bool {
        self.phase == Phase::On
    }

    pub fn waits(&self) -> bool {
        self.phase == Phase::Waits
    }

    pub fn next(&self) -> Option<Duration> {
        self.next
    }

    /// Follows the clock. Returns the cues whose time came, and how long ago,
    /// the first one first.
    pub fn follow(&mut self, wall: Wall, now: Duration, show: &Show) -> Vec<(CueId, Duration)> {
        let wall = wall.whole();
        if let Some(kept) = self.restored.take()
            && (0..=FAILURE_MS).contains(&wall.saturating_sub(kept.since))
        {
            self.phase = Phase::On;
            self.seen = Some(kept.since);
            self.since = kept.since;
            let settled = kept.settled.into_iter();
            self.settled = settled.map(|(cue, day, how)| ((cue, day), how)).collect();
        }
        let before = self.seen.replace(wall).unwrap_or(wall);
        let today = day_of(wall);
        self.settled.retain(|(_, day), _| (day - today).abs() <= 1);
        let cues = || {
            show.cues
                .iter()
                .filter_map(|cue| Some((cue.id, cue.time()?)))
        };
        let mut due: Vec<(CueId, i64)> = Vec::new();
        if self.phase == Phase::On {
            let last = cues().map(|(cue, at)| (cue, last_before(at, wall)));
            let new = last.filter(|(cue, at)| {
                *at > before && !self.settled.contains_key(&(*cue, day_of(*at)))
            });
            due = new.collect();
            due.sort_by_key(|(_, at)| *at);
        }
        if wall < self.since || wall - self.since > KEEP_MS || !due.is_empty() {
            self.since = wall;
        }
        let nearest = cues()
            .map(|(_, at)| last_before(at, wall) + DAY_MS - wall)
            .min();
        let left = nearest.and_then(|ms| u64::try_from(ms).ok());
        self.next = left
            .filter(|_| self.is_on())
            .map(|ms| now + Duration::from_millis(ms));
        let ago = |at: i64| Duration::from_millis(u64::try_from(wall - at).unwrap_or(0));
        due.into_iter().map(|(cue, at)| (cue, ago(at))).collect()
    }

    /// What became of the time of a cue that has just come.
    pub fn settle(&mut self, cue: CueId, secs: u32, how: Settled) {
        let Some(seen) = self.seen else { return };
        self.settled
            .insert((cue, day_of(last_before(secs, seen))), how);
        self.since = seen;
    }

    /// The operator fired it, and today it does not wait for its time (R106).
    pub fn fired(&mut self, cue: CueId) {
        let Some(seen) = self.seen else { return };
        self.settled.insert((cue, day_of(seen)), Settled::Fired);
        self.since = seen;
    }

    pub fn wait_for(&mut self, cue: CueId, until: Duration) {
        self.late.push((cue, until));
    }

    pub fn forget(&mut self, cue: CueId) {
        self.late.retain(|(late, _)| *late != cue);
    }

    pub fn take_late(&mut self) -> Vec<(CueId, Duration)> {
        std::mem::take(&mut self.late)
    }

    /// The next time of a cue is left out, or not any more (R104).
    pub fn cancel(&mut self, cue: CueId, secs: u32, cancelled: bool) {
        let Some(seen) = self.seen else { return };
        let day = day_of(last_before(secs, seen).saturating_add(DAY_MS));
        let settled = self.settled.get(&(cue, day)).copied();
        match (settled, cancelled) {
            (None, true) => {
                self.settled.insert((cue, day), Settled::Cancelled);
            }
            (Some(Settled::Cancelled), false) => {
                self.settled.remove(&(cue, day));
            }
            _ => {}
        }
    }

    /// Those that come, up to the first one that will be fired.
    pub fn coming(&self, show: &Show) -> Vec<NextTime> {
        let Some(seen) = self.seen.filter(|_| self.phase != Phase::Off) else {
            return Vec::new();
        };
        let mut coming: Vec<NextTime> = Vec::new();
        for (cue, secs) in show
            .cues
            .iter()
            .filter_map(|cue| Some((cue.id, cue.time()?)))
        {
            let at = last_before(secs, seen).saturating_add(DAY_MS);
            let settled = self.settled.get(&(cue, day_of(at)));
            if matches!(settled, Some(Settled::Fired | Settled::Missed)) {
                continue;
            }
            let left = at.saturating_sub(seen).saturating_add(999) / 1000;
            coming.push(NextTime {
                cue,
                left_secs: u32::try_from(left).unwrap_or(u32::MAX),
                cancelled: settled.is_some(),
            });
        }
        coming.sort_by_key(|next| next.left_secs);
        let first = coming.iter().position(|next| !next.cancelled);
        coming.truncate(first.map_or(coming.len(), |first| first + 1));
        coming
    }
}
