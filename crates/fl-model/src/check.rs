//! What of a show would not work (spec §4.14).

use std::path::Path;

use crate::{Cue, CueId, CueKind, OutputId, Patch, Show, StopTarget};

/// What the check needs to know from outside the show.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    /// Its file is missing or cannot be read.
    pub broken: &'a dyn Fn(CueId) -> bool,
    /// Its file was read to its end, and it is not whole (R53).
    pub damaged: &'a dyn Fn(CueId) -> bool,
    /// How many channels its file has, when it is known.
    pub channels: &'a dyn Fn(CueId) -> Option<u16>,
    /// How long its file is, when it is known.
    pub length_ms: &'a dyn Fn(CueId) -> Option<u32>,
    /// The outputs whose device is not there.
    pub lost: &'a [OutputId],
    /// Where the show is. `None`: it has no place yet.
    pub folder: Option<&'a Path>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Problem {
    /// The device of an output is not there.
    Lost(OutputId),
    Broken(CueId),
    Damaged(CueId),
    /// It acts on a cue that is not there.
    NoTarget(CueId),
    EmptyGroup(CueId),
    /// A group in order with a cue that never ends, or with another group in
    /// order: something of it would never sound (R99).
    Blocked(CueId),
    /// It has no output to sound through.
    NoOutput(CueId),
    /// Its file does not have the channels that were chosen (R50).
    ChannelsIgnored(CueId),
    /// The output is not assigned to a device (R19).
    Unassigned(OutputId),
    /// A value of its part is ignored (R39).
    PartIgnored(CueId),
    /// Its file is not in the folder of the show (S2).
    Outside(CueId),
    /// It leads back to itself with no cue on the way (R109).
    Circle(CueId),
    /// It was turned off (R96).
    Off(CueId),
}

impl Problem {
    /// Whether something will not sound as it should. The rest is only to be
    /// looked at.
    pub fn fails(self) -> bool {
        !matches!(
            self,
            Self::Unassigned(_) | Self::PartIgnored(_) | Self::Outside(_) | Self::Off(_)
        )
    }
}

/// What would not work, the gravest first, in the order of the show (R52).
pub fn check(show: &Show, patch: &Patch, seen: &Seen) -> Vec<Problem> {
    let outputs = || show.outputs.iter().map(|output| output.id);
    let mut found: Vec<Problem> = outputs()
        .filter(|output| seen.lost.contains(output))
        .map(Problem::Lost)
        .collect();
    let unassigned = outputs().filter(|output| patch.route(*output).is_none());
    found.extend(unassigned.map(Problem::Unassigned));
    for cue in show.all_cues() {
        of_cue(show, cue, seen, &mut found);
    }
    // It keeps the order of those that are equal.
    found.sort_by_key(|problem| !problem.fails());
    found
}

fn of_cue(show: &Show, cue: &Cue, seen: &Seen, found: &mut Vec<Problem>) {
    let id = cue.id;
    if cue.off {
        found.push(Problem::Off(id));
        return;
    }
    let is_there = |target: CueId| show.cue(target).is_some();
    let targets = match &cue.kind {
        CueKind::Audio(audio) => {
            if (seen.broken)(id) {
                found.push(Problem::Broken(id));
            } else if (seen.damaged)(id) {
                found.push(Problem::Damaged(id));
            }
            let sounds = |output| show.outputs.iter().any(|one| one.id == output);
            if !audio.sends.iter().any(|send| sounds(send.output)) {
                found.push(Problem::NoOutput(id));
            }
            let count = (seen.channels)(id);
            if let Some(chosen) = audio.channels.as_deref()
                && chosen.valid(count).as_ref() != Some(chosen)
            {
                found.push(Problem::ChannelsIgnored(id));
            }
            if audio.part.valid((seen.length_ms)(id)) != audio.part {
                found.push(Problem::PartIgnored(id));
            }
            if seen
                .folder
                .is_some_and(|folder| !audio.file.starts_with(folder))
            {
                found.push(Problem::Outside(id));
            }
            true
        }
        CueKind::Fade(fade) => is_there(fade.target),
        CueKind::Leave(leave) => is_there(leave.target),
        CueKind::Stop(stop) => match stop.target {
            StopTarget::Cue(target) => is_there(target),
            StopTarget::All => true,
        },
        CueKind::GoTo(jump) => {
            if show.is_circle(id) {
                found.push(Problem::Circle(id));
            }
            show.position(jump.target).is_some()
        }
        CueKind::Wait(_) => true,
        CueKind::Group(group) => {
            if show.members(id).is_empty() {
                found.push(Problem::EmptyGroup(id));
                true
            } else {
                if show.is_blocked(id) {
                    found.push(Problem::Blocked(id));
                }
                group.cues.iter().all(|cue| is_there(*cue))
            }
        }
    };
    if !targets {
        found.push(Problem::NoTarget(id));
    }
}
