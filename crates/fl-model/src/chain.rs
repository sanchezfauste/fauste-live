//! What a GO left to be done later: waits, continues and follows (spec §4.10).
//! It only keeps account; [`crate::Live`] says what each thing does.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{CueId, Show, VoiceId};

/// A cue that will be fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Waiting {
    pub cue: CueId,
    /// With the clock of the show.
    pub at: Duration,
    /// Its time came, and its file is not ready (R44).
    pub loading: bool,
    /// When it was paused (R89).
    #[serde(default)]
    pub paused: Option<Duration>,
    /// It comes after this one, whose end or time after it is still counting:
    /// its own wait is the last part of what is left.
    #[serde(default)]
    pub after: Option<CueId>,
}

impl Waiting {
    pub(crate) fn new(cue: CueId, at: Duration) -> Self {
        Self {
            cue,
            at,
            loading: false,
            paused: None,
            after: None,
        }
    }

    /// What is left of its wait. It does not move while it is paused.
    pub fn left(&self, now: Duration) -> Duration {
        self.at.saturating_sub(self.paused.unwrap_or(now))
    }
}

/// Where a cue was fired from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Link {
    /// One for each GO.
    pub chain: u64,
    /// The group that fired it.
    pub group: Option<u64>,
    /// Whether what comes after it is done too.
    pub goes_on: bool,
    /// Whether it is inside a group in order (R97).
    pub in_order: bool,
}

/// When a cue ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum End {
    Voice(VoiceId),
    At(Duration),
    /// With the last thing that it fired.
    Group,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    /// A cue before it does what it does.
    Wait(Waiting),
    /// The cue that comes after this one in the list.
    Next { after: CueId, at: Duration },
    /// A group in order fires its next cue, or ends.
    Turn { at: Duration },
    /// A cue that was done and whose end matters. `follow`: this cue fires
    /// the next one, this long after its end.
    Until {
        end: End,
        follow: Option<(CueId, Duration)>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Entry {
    pub id: u64,
    pub link: Link,
    pub step: Step,
    /// Since when it is paused (R89).
    pub paused: Option<Duration>,
}

/// A group in order that is going (R97).
#[derive(Debug, Clone)]
pub(crate) struct Round {
    /// Its entry.
    pub group: u64,
    pub cue: CueId,
    /// Of what it fires.
    pub link: Link,
    pub items: Vec<(CueId, Duration)>,
    /// How many of them were fired or left out.
    pub next: usize,
    /// The one that it fired last.
    pub now: Option<CueId>,
    /// How many times it went to its end.
    pub done: u32,
    /// When this time began.
    pub since: Duration,
    /// How long the next one takes to rise (R98).
    pub rise_ms: Option<u32>,
}

#[derive(Debug, Default)]
pub(crate) struct Chains {
    entries: Vec<Entry>,
    rounds: Vec<Round>,
    last_id: u64,
}

impl Chains {
    fn new_id(&mut self) -> u64 {
        self.last_id += 1;
        self.last_id
    }

    /// The link of what is fired by itself: `goes_on` for a GO.
    pub fn link(&mut self, goes_on: bool) -> Link {
        Link {
            chain: self.new_id(),
            group: None,
            goes_on,
            in_order: false,
        }
    }

    pub fn add(&mut self, link: Link, step: Step) -> u64 {
        let id = self.new_id();
        self.entries.push(Entry {
            id,
            link,
            step,
            paused: None,
        });
        id
    }

    /// Pauses what waits, or only what is of one GO.
    pub fn pause(&mut self, chain: Option<u64>, now: Duration) {
        let of_it = |entry: &&mut Entry| chain.is_none_or(|chain| entry.link.chain == chain);
        for entry in self.entries.iter_mut().filter(of_it) {
            entry.paused.get_or_insert(now);
        }
    }

    /// Everything goes on, as late as it was paused.
    pub fn resume(&mut self, now: Duration) {
        for entry in &mut self.entries {
            let Some(since) = entry.paused.take() else {
                continue;
            };
            let late = now.saturating_sub(since);
            match &mut entry.step {
                Step::Wait(Waiting { at, .. })
                | Step::Next { at, .. }
                | Step::Turn { at }
                | Step::Until {
                    end: End::At(at), ..
                } => *at += late,
                Step::Until { .. } => {}
            }
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.rounds.clear();
    }

    /// Begins a group in order, which already has its entry.
    pub fn begin(&mut self, group: u64, cue: CueId, link: Link, at: Duration) {
        self.rounds.push(Round {
            group,
            cue,
            link,
            items: Vec::new(),
            next: 0,
            now: None,
            done: 0,
            since: at,
            rise_ms: None,
        });
    }

    pub fn rounds(&self) -> &[Round] {
        &self.rounds
    }

    pub fn round(&mut self, group: Option<u64>) -> Option<&mut Round> {
        self.rounds
            .iter_mut()
            .find(|round| Some(round.group) == group)
    }

    /// The group in order that waits for this voice to end.
    pub fn round_of(&self, voice: VoiceId) -> Option<&Round> {
        let entry = self.entries.iter().find(|entry| entry.is_of(voice))?;
        let mut rounds = self.rounds.iter();
        rounds.find(|round| Some(round.group) == entry.link.group)
    }

    /// Ends a group in order, and does what follows it.
    pub fn finish(&mut self, group: u64, at: Duration) {
        self.rounds.retain(|round| round.group != group);
        if let Some(index) = self.entries.iter().position(|e| e.id == group) {
            let entry = self.entries.remove(index);
            if let Step::Until { follow, .. } = entry.step {
                self.ended(entry.link, follow, at);
            }
        }
    }

    /// Takes out what a group in order is doing, and gives its voices.
    /// `whole`: the group too.
    pub fn take_out(&mut self, group: u64, whole: bool) -> Vec<VoiceId> {
        let mut inside = vec![group];
        // What is inside was always added after it.
        for entry in &self.entries {
            if entry
                .link
                .group
                .is_some_and(|group| inside.contains(&group))
            {
                inside.push(entry.id);
            }
        }
        let voice = |entry: &Entry| match entry.step {
            Step::Until {
                end: End::Voice(voice),
                ..
            } if inside.contains(&entry.id) => Some(voice),
            _ => None,
        };
        let voices = self.entries.iter().filter_map(voice).collect();
        if whole {
            self.discard(|entry| inside.contains(&entry.id));
        } else {
            let gone = |entry: &Entry| entry.id != group && inside.contains(&entry.id);
            self.entries.retain(|entry| !gone(entry));
        }
        voices
    }

    /// Takes the first thing whose time has come. One that waits for its file
    /// is taken when `loads` says that it no longer does.
    pub fn take_due(&mut self, now: Duration, loads: impl Fn(CueId) -> bool) -> Option<Entry> {
        let due = |entry: &Entry| match entry.step {
            _ if entry.paused.is_some() => None,
            Step::Wait(w) if w.loading => (!loads(w.cue)).then_some(w.at),
            Step::Wait(Waiting { at, .. })
            | Step::Next { at, .. }
            | Step::Turn { at }
            | Step::Until {
                end: End::At(at), ..
            } => Some(at).filter(|at| *at <= now),
            Step::Until { .. } => None,
        };
        let times = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, entry)| Some((due(entry)?, entry.id, index)));
        let (_, _, index) = times.min()?;
        Some(self.entries.remove(index))
    }

    /// Puts back one that was taken.
    pub fn put_back(&mut self, entry: Entry) {
        self.entries.push(entry);
    }

    /// A voice ended by itself. Returns what was waiting for it.
    pub fn take_voice(&mut self, voice: VoiceId) -> Option<Entry> {
        let ends = |entry: &Entry| matches!(entry.step, Step::Until { end: End::Voice(v), .. } if v == voice);
        let index = self.entries.iter().position(ends)?;
        Some(self.entries.remove(index))
    }

    /// Does what follows something that ended by itself and is no longer
    /// here: what comes after it, and the end of its group.
    pub fn ended(&mut self, link: Link, follow: Option<(CueId, Duration)>, at: Duration) {
        if let Some((after, wait)) = follow {
            let at = at + wait;
            self.add(link, Step::Next { after, at });
        }
        let Some(group) = link.group else { return };
        if self.entries.iter().any(|e| e.link.group == Some(group)) {
            return;
        }
        if self.rounds.iter().any(|round| round.group == group) {
            self.add(link, Step::Turn { at });
            return;
        }
        if let Some(index) = self.entries.iter().position(|e| e.id == group) {
            let entry = self.entries.remove(index);
            if let Step::Until { follow, .. } = entry.step {
                self.ended(entry.link, follow, at);
            }
        }
    }

    pub fn any(&self, is: impl Fn(&Entry) -> bool) -> bool {
        self.entries.iter().any(is)
    }

    /// Discards what `gone` chooses. A group left with nothing was stopped,
    /// so nothing follows it. Returns whether there was something.
    pub fn discard(&mut self, gone: impl Fn(&Entry) -> bool) -> bool {
        let before = self.entries.len();
        let mut groups: Vec<u64> = self
            .entries
            .extract_if(.., |entry| gone(entry))
            .filter_map(|entry| entry.link.group)
            .collect();
        while let Some(group) = groups.pop() {
            if self.entries.iter().any(|e| e.link.group == Some(group)) {
                continue;
            }
            // The one that holds it may be left with nothing too.
            let empty = self.entries.extract_if(.., |entry| entry.id == group);
            groups.extend(empty.filter_map(|entry| entry.link.group));
        }
        let entries = &self.entries;
        self.rounds
            .retain(|round| entries.iter().any(|entry| entry.id == round.group));
        self.entries.len() < before
    }

    /// What will be fired and when it will, the soonest first.
    pub fn waiting(&self, show: &Show) -> Vec<Waiting> {
        let is_on = |waiting: &Waiting| show.cue(waiting.cue).is_some_and(|cue| !cue.off);
        let waits = |entry: &Entry| entry.fires(show).filter(is_on);
        let mut all: Vec<Waiting> = self.entries.iter().filter_map(waits).collect();
        all.sort_by_key(|waiting| waiting.at);
        all
    }

    /// When the first thing that waits for a moment is due.
    pub fn next_due(&self) -> Option<Duration> {
        let going = self.entries.iter().filter(|entry| entry.paused.is_none());
        let moments = going.filter_map(|entry| match entry.step {
            Step::Wait(waiting) => (!waiting.loading).then_some(waiting.at),
            Step::Next { at, .. } | Step::Turn { at } => Some(at),
            Step::Until {
                end: End::At(at), ..
            } => Some(at),
            Step::Until { .. } => None,
        });
        moments.min()
    }

    /// Every cue that will be fired if nobody stops it, the nearest first.
    pub fn coming(&self, show: &Show) -> Vec<CueId> {
        let mut coming = Vec::new();
        for entry in &self.entries {
            let mut next = match entry.step {
                Step::Wait(waiting) => Some(waiting.cue),
                Step::Turn { .. } => None,
                Step::Next { after, .. } => show.following(after),
                Step::Until { follow, .. } => follow.and_then(|(cue, _)| show.following(cue)),
            };
            while let Some(cue) = next.and_then(|id| show.cue(id)) {
                if coming.contains(&cue.id) {
                    break;
                }
                coming.push(cue.id);
                let more = entry.link.goes_on && cue.then.goes_on();
                next = show.following(cue.id).filter(|_| more);
            }
        }
        coming.retain(|id| show.cue(*id).is_some_and(|cue| !cue.off));
        coming
    }
}

impl Entry {
    /// The cue that it will fire, if it only waits for a moment.
    pub fn fires(&self, show: &Show) -> Option<Waiting> {
        let waiting = self.will_fire(show)?;
        Some(Waiting {
            paused: self.paused,
            ..waiting
        })
    }

    fn will_fire(&self, show: &Show) -> Option<Waiting> {
        let next = |after: CueId, at: Duration| {
            let next = show.following(after).and_then(|id| show.cue(id))?;
            Some(Waiting {
                after: Some(after),
                ..Waiting::new(next.id, at + millis(next.wait_ms))
            })
        };
        match self.step {
            Step::Wait(waiting) => Some(waiting),
            Step::Next { after, at } => next(after, at),
            Step::Until {
                end: End::At(at),
                follow: Some((after, wait)),
            } => next(after, at + wait),
            Step::Turn { .. } | Step::Until { .. } => None,
        }
    }

    pub fn is_of(&self, voice: VoiceId) -> bool {
        matches!(self.step, Step::Until { end: End::Voice(v), .. } if v == voice)
    }
}

pub(crate) fn millis(ms: u32) -> Duration {
    Duration::from_millis(ms.into())
}
