//! What of a show would not work (spec §4.14).

use std::path::Path;

use crate::{ControlConfig, Cue, CueId, CueKind, Fault, OutputId, Patch, Show, StopTarget, Then};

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
    /// Whether there is a screen to project on (R127).
    pub screen: bool,
    /// Whether videos can be seen.
    pub video: bool,
    /// The outputs whose device is not there.
    pub lost: &'a [OutputId],
    /// Where the messages go in this computer (R136).
    pub control: &'a ControlConfig,
    /// The MIDI outputs that are connected.
    pub midi_outputs: &'a [String],
    /// Where the show is. `None`: it has no place yet.
    pub folder: Option<&'a Path>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Problem {
    /// The device of an output is not there.
    Lost(OutputId),
    Broken(CueId),
    Damaged(CueId),
    /// Something is to be projected, and there is no screen for it (R127).
    NoScreen,
    /// There are videos, and nothing to read them with (R127).
    NoVideo,
    /// It acts on a cue that is not there.
    NoTarget(CueId),
    EmptyGroup(CueId),
    /// A group in order with a cue that never ends, or with another group in
    /// order: something of it would never sound (R99).
    Blocked(CueId),
    /// The output is muted on this computer (R162).
    Muted(OutputId),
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
    /// Its message would not arrive (R136).
    Unsent(CueId, Fault),
    /// A wait that delays nothing (R159).
    Idle(CueId),
    /// It was turned off (R96).
    Off(CueId),
}

impl Problem {
    /// Whether something will not sound as it should. The rest is only to be
    /// looked at.
    pub fn fails(self) -> bool {
        !matches!(
            self,
            Self::Unassigned(_)
                | Self::PartIgnored(_)
                | Self::Outside(_)
                | Self::Off(_)
                | Self::Idle(_)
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
    let muted = outputs().filter(|output| patch.is_muted(*output));
    found.extend(muted.map(Problem::Muted));
    let unassigned = outputs().filter(|output| patch.route(*output).is_none());
    found.extend(unassigned.map(Problem::Unassigned));
    let on = || show.all_cues().filter(|cue| !cue.off && cue.is_seen());
    if on().next().is_some() && !seen.screen {
        found.push(Problem::NoScreen);
    } else if on().any(|cue| cue.file().is_some()) && !seen.video {
        found.push(Problem::NoVideo);
    }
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
        CueKind::Still(still) => {
            if still.file.is_some() && (seen.broken)(id) {
                found.push(Problem::Broken(id));
            }
            let outside =
                |folder: &Path| still.file.as_ref().is_some_and(|f| !f.starts_with(folder));
            if seen.folder.is_some_and(outside) {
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
        CueKind::Message(message) => {
            if let Err(fault) = message.way(seen.control, seen.midi_outputs) {
                found.push(Problem::Unsent(id, fault));
            }
            true
        }
        CueKind::Wait(_) => {
            let mut groups = show.all_cues();
            // One after another, it is a pause between two of them.
            let is_between = groups.any(|cue| match &cue.kind {
                CueKind::Group(group) => group.order.is_some() && group.cues.contains(&id),
                _ => false,
            });
            let goes_on = cue.then != Then::Nothing && show.following(id).is_some();
            if !goes_on && !is_between {
                found.push(Problem::Idle(id));
            }
            true
        }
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
