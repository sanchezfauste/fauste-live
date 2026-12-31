//! The document: cues and outputs.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::group;
use crate::scene::Item;
use crate::{
    Balance, Channels, Level, MessageCue, NewScene, Part, Picture, Scene, SceneId, StillCue,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct CueId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct OutputId(pub u64);

/// The channels of an output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    Mono,
    Stereo,
}

impl Layout {
    /// The gains of the left and right sides into each channel (R20).
    pub fn matrix(self) -> &'static [[f32; 2]] {
        match self {
            Self::Mono => &[[0.5, 0.5]],
            Self::Stereo => &[[1.0, 0.0], [0.0, 1.0]],
        }
    }
}

/// A named destination of the sound (R17).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
    pub id: OutputId,
    pub name: String,
    pub layout: Layout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Violet,
    Pink,
    Grey,
}

/// One step of the list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cue {
    pub id: CueId,
    /// A label: it may repeat or be empty (R1).
    pub number: String,
    pub name: String,
    pub notes: String,
    pub colour: Option<Colour>,
    /// What it waits before it does anything (R41).
    #[serde(default)]
    pub wait_ms: u32,
    /// What comes after it (R42).
    #[serde(default)]
    pub then: Then,
    /// It keeps its place, and nothing fires it (R94).
    #[serde(default, skip_serializing_if = "is_false")]
    pub off: bool,
    /// It is fired then, in seconds since midnight (R101).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u32>,
    pub kind: CueKind,
}

fn is_false(value: &bool) -> bool {
    !value
}

/// Whether a cue fires the next one of the list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Then {
    #[default]
    Nothing,
    /// This long after it starts.
    Continue { after_ms: u32 },
    /// This long after it ends.
    Follow { after_ms: u32 },
    /// It repeats until a GO, and then the next one enters (R82). Only for
    /// audio cues.
    AtGo,
}

impl Then {
    /// Whether the next cue is fired by this one, and not by a GO.
    pub fn goes_on(self) -> bool {
        matches!(self, Self::Continue { .. } | Self::Follow { .. })
    }
}

impl Cue {
    /// Whether the standby can be on it (R94, R107).
    pub fn rests(&self) -> bool {
        !self.off && !matches!(self.kind, CueKind::GoTo(_))
    }

    /// The time of the day at which it is fired, if it has one that a clock
    /// can say (R101).
    pub fn time(&self) -> Option<u32> {
        self.at.filter(|at| *at < 86_400 && self.rests())
    }

    /// Whether the other is this one with nothing but its levels changed.
    pub(crate) fn only_levels(&self, other: &Self) -> bool {
        let (CueKind::Audio(own), CueKind::Audio(new)) = (&self.kind, &other.kind) else {
            return false;
        };
        let same_outputs = own.sends.len() == new.sends.len()
            && own
                .sends
                .iter()
                .zip(&new.sends)
                .all(|(a, b)| a.output == b.output);
        same_outputs && {
            let mut like = other.clone();
            like.kind = self.kind.clone();
            like == *self
                && own.file == new.file
                && own.part.only_levels(&new.part)
                && own.duck == new.duck
                && own.clears == new.clears
                && own.picture == new.picture
        }
    }

    /// Whether it repeats until a GO (R82).
    pub fn repeats(&self) -> bool {
        self.then == Then::AtGo && matches!(self.kind, CueKind::Audio(_))
    }

    /// Whether it sounds until somebody ends it.
    pub fn never_ends(&self) -> bool {
        match &self.kind {
            CueKind::Audio(audio) => {
                let loops = audio.part.valid(None).loops;
                self.repeats() || loops.iter().any(|looped| looped.times.is_none())
            }
            _ => false,
        }
    }

    /// The audio file it plays, if it plays one.
    pub fn file(&self) -> Option<&PathBuf> {
        match &self.kind {
            CueKind::Audio(audio) => Some(&audio.file),
            _ => None,
        }
    }

    /// The file that it needs, to be heard or seen.
    pub fn source(&self) -> Option<&PathBuf> {
        match &self.kind {
            CueKind::Audio(audio) => Some(&audio.file),
            CueKind::Still(still) => still.file.as_ref(),
            _ => None,
        }
    }

    pub fn set_source(&mut self, file: PathBuf) {
        match &mut self.kind {
            CueKind::Audio(audio) => audio.file = file,
            CueKind::Still(still) if still.file.is_some() => still.file = Some(file),
            _ => {}
        }
    }

    /// Whether it puts something on the screen (R115, R116).
    pub fn is_seen(&self) -> bool {
        match &self.kind {
            CueKind::Audio(audio) => audio.picture.is_some(),
            CueKind::Still(_) => true,
            _ => false,
        }
    }
}

/// A cue that is not in a show yet, so it has no id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewCue {
    pub number: String,
    pub name: String,
    pub notes: String,
    pub colour: Option<Colour>,
    #[serde(default)]
    pub wait_ms: u32,
    #[serde(default)]
    pub then: Then,
    pub kind: CueKind,
}

impl NewCue {
    pub fn new(name: &str, kind: CueKind) -> Self {
        Self {
            number: String::new(),
            name: name.to_owned(),
            notes: String::new(),
            colour: None,
            wait_ms: 0,
            then: Then::Nothing,
            kind,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CueKind {
    Audio(AudioCue),
    Fade(FadeCue),
    Stop(StopCue),
    /// Leaves the loop of a cue (R38).
    Leave(LeaveCue),
    /// Lasts a time and does nothing.
    Wait(WaitCue),
    /// Fires several cues at once.
    Group(GroupCue),
    /// Takes the standby to another cue of the list (R107).
    GoTo(GoToCue),
    /// Puts a picture or black on the screen (R115).
    Still(StillCue),
    /// Sends a message to another device (R128).
    Message(MessageCue),
}

impl CueKind {
    /// The cues that it acts on.
    pub(crate) fn targets_mut(&mut self) -> &mut [CueId] {
        match self {
            Self::Fade(fade) => std::slice::from_mut(&mut fade.target),
            Self::Leave(leave) => std::slice::from_mut(&mut leave.target),
            Self::GoTo(jump) => std::slice::from_mut(&mut jump.target),
            Self::Stop(StopCue {
                target: StopTarget::Cue(target),
                ..
            }) => std::slice::from_mut(target),
            Self::Group(group) => &mut group.cues,
            Self::Stop(_) | Self::Audio(_) | Self::Still(_) | Self::Wait(_) | Self::Message(_) => {
                &mut []
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioCue {
    #[serde(with = "crate::file_name")]
    pub file: PathBuf,
    pub level: Level,
    /// An output with no send gets nothing.
    pub sends: Vec<Send>,
    /// What of the file is played.
    #[serde(default)]
    pub part: Part,
    /// Those of a file with more than two that it plays (R50). `None`: all of
    /// them, reduced to stereo.
    #[serde(default)]
    pub channels: Option<Box<Channels>>,
    /// What it does to the others while it sounds (R55).
    #[serde(default)]
    pub duck: Option<Duck>,
    /// It stops the others when it starts (R92).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clears: Option<Clears>,
    /// Its file is a video that is seen (R116).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<Picture>,
}

/// How a cue stops the others when it starts to sound (R92).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clears {
    pub fade_ms: u32,
    /// Those of the panel too.
    #[serde(default)]
    pub panel: bool,
}

impl Default for Clears {
    fn default() -> Self {
        Self {
            fade_ms: 2000,
            panel: false,
        }
    }
}

/// How a cue lowers the others while it sounds (R55).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Duck {
    /// Over the level that they have. Above 0 dB it does nothing.
    pub level: Level,
    /// How long they take to go down.
    pub down_ms: u32,
    /// How long they take to return.
    pub up_ms: u32,
}

impl Default for Duck {
    fn default() -> Self {
        Self {
            level: Level::new(-12.0),
            down_ms: 300,
            up_ms: 1000,
        }
    }
}

impl AudioCue {
    /// A file at its own level, into the first output of the show (R2).
    pub fn new(file: PathBuf, show: &Show) -> Self {
        Self {
            file,
            level: Level::UNITY,
            sends: show
                .outputs
                .first()
                .map(|output| Send::to(output.id))
                .into_iter()
                .collect(),
            part: Part::default(),
            channels: None,
            duck: None,
            clears: None,
            picture: None,
        }
    }
}

/// The level of a cue into an output.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Send {
    pub output: OutputId,
    pub level: Level,
    /// Between its two sides (R141). One of one channel has none.
    #[serde(default, skip_serializing_if = "Balance::is_centre")]
    pub balance: Balance,
}

impl Send {
    /// A sound as it is.
    pub fn to(output: OutputId) -> Self {
        Self {
            output,
            level: Level::UNITY,
            balance: Balance::CENTRE,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    Linear,
    EqualPower,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FadeCue {
    pub target: CueId,
    /// Of the whole cue. `None`: it stays as it is (R139).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<Level>,
    /// Into some outputs. The others stay as they are (R139).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sends: Vec<Send>,
    pub duration_ms: u32,
    pub curve: Curve,
    pub stop_target: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WaitCue {
    pub duration_ms: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupCue {
    pub cues: Vec<CueId>,
    /// One after another. `None`: all at once (R97).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<InOrder>,
}

/// How a group fires its cues one after another (R97).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct InOrder {
    /// Between two audio cues. 0: none.
    #[serde(default)]
    pub crossfade_ms: u32,
    /// 0: until it is stopped.
    pub times: u32,
}

impl Default for InOrder {
    fn default() -> Self {
        Self {
            crossfade_ms: 0,
            times: 1,
        }
    }
}

/// What a walk does with a group inside another.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inside {
    Open,
    Keep,
    LeaveOut,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaveCue {
    pub target: CueId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoToCue {
    pub target: CueId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopCue {
    pub target: StopTarget,
    /// 0 is a cut, with a de-click.
    pub fade_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopTarget {
    Cue(CueId),
    All,
}

/// A cue of the panel, fired freely (R47).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Button {
    /// Shared, as those of the list.
    pub cue: Arc<Cue>,
    /// By the name that the interface knows. Empty: none.
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub again: Again,
    /// The name of its page (R80). Empty: the one of a panel without pages.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub page: String,
}

/// What a press does to a panel cue that sounds (R49).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Again {
    Restart,
    #[default]
    Stop,
    /// Another one, over it.
    Over,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub name: String,
    pub outputs: Vec<Output>,
    /// Shared, so that a step of undo costs little.
    pub cues: Vec<Arc<Cue>>,
    /// The titles that part the list, in order (R26).
    #[serde(default)]
    pub scenes: Vec<Scene>,
    /// The cues that GO never reaches (R47).
    #[serde(default)]
    pub panel: Vec<Button>,
    /// The next free id, for cues, scenes and outputs.
    next_id: u64,
}

impl Show {
    /// An empty show with one stereo output, Main (R17).
    pub fn new(name: &str) -> Self {
        let mut show = Self {
            name: name.to_owned(),
            outputs: Vec::new(),
            cues: Vec::new(),
            scenes: Vec::new(),
            panel: Vec::new(),
            next_id: 1,
        };
        show.add_output("Main", Layout::Stereo);
        show
    }

    /// Whether a show that comes from outside can be used.
    pub fn check(&self) -> Result<(), String> {
        if self.outputs.is_empty() {
            return Err("it has no output".to_owned());
        }
        let cues = self.all_cues().map(|cue| cue.id.0);
        let outputs = self.outputs.iter().map(|output| output.id.0);
        let mut seen = std::collections::HashSet::new();
        match cues.chain(outputs).find(|id| !seen.insert(*id)) {
            Some(id) => Err(format!("the id {id} is repeated")),
            None => Ok(()),
        }
    }

    /// Those of the list and those of the panel.
    pub fn all_cues(&self) -> impl Iterator<Item = &Arc<Cue>> {
        let panel = self.panel.iter().map(|button| &button.cue);
        self.cues.iter().chain(panel)
    }

    pub fn all_cues_mut(&mut self) -> impl Iterator<Item = &mut Arc<Cue>> {
        let panel = self.panel.iter_mut().map(|button| &mut button.cue);
        self.cues.iter_mut().chain(panel)
    }

    /// A cue of the list or of the panel.
    pub fn cue(&self, id: CueId) -> Option<&Cue> {
        self.all_cues().find(|cue| cue.id == id).map(Arc::as_ref)
    }

    pub fn button(&self, id: CueId) -> Option<&Button> {
        self.panel.iter().find(|button| button.cue.id == id)
    }

    /// The pages of the panel, in the order of their first buttons (R80).
    pub fn pages(&self) -> Vec<&str> {
        let mut pages: Vec<&str> = Vec::new();
        for button in &self.panel {
            if !pages.contains(&button.page.as_str()) {
                pages.push(&button.page);
            }
        }
        pages
    }

    /// Its place in the list. A cue of the panel has none.
    pub fn position(&self, id: CueId) -> Option<usize> {
        self.cues.iter().position(|cue| cue.id == id)
    }

    /// The cue after `id` in the list where the standby can rest. It does not
    /// follow the jumps, which is the way out of them (R109).
    pub fn next_after(&self, id: CueId) -> Option<CueId> {
        let mut after = self.cues.iter().skip(self.position(id)?).skip(1);
        after.find(|cue| cue.rests()).map(|cue| cue.id)
    }

    /// The cue before `id` where the standby can rest.
    pub fn previous_before(&self, id: Option<CueId>) -> Option<CueId> {
        let end = id
            .and_then(|id| self.position(id))
            .unwrap_or(self.cues.len());
        let before = self.cues.iter().take(end);
        before.rev().find(|cue| cue.rests()).map(|cue| cue.id)
    }

    /// The cue that comes after `id` for a chain (R42): the next one of the
    /// list. What a group fires is not after it (R43), and a jump ends the
    /// chain (R108). One that is off is there, because its times count (R95).
    pub fn following(&self, id: CueId) -> Option<CueId> {
        let next = self.next_but(id, &self.members(id))?;
        self.jump(next).is_none().then_some(next)
    }

    /// The cue for the standby after firing `id`: the first one that firing
    /// it does not fire (R42).
    pub fn after_chain(&self, id: CueId) -> Option<CueId> {
        self.chain(id).1
    }

    /// All that firing a cue fires, and what [`Self::after_chain`] says.
    pub fn chain(&self, mut id: CueId) -> (Vec<CueId>, Option<CueId>) {
        let mut fired = vec![id];
        fired.extend(self.members(id).into_iter().map(|(cue, _)| cue));
        while self.cue(id).is_some_and(|cue| cue.then.goes_on()) {
            let Some(next) = self.following(id) else {
                break;
            };
            id = next;
            fired.push(id);
            fired.extend(self.members(id).into_iter().map(|(cue, _)| cue));
        }
        let from = self.position(id).and_then(|at| at.checked_add(1));
        let next = from.and_then(|from| self.rest_from(from, fired.clone()));
        (fired, next)
    }

    /// Where the standby goes when it would go to `id`: there, or on past
    /// what is off (R94) and through the jumps (R107).
    pub fn rest_at(&self, id: CueId) -> Option<CueId> {
        self.rest_from(self.position(id)?, Vec::new())
    }

    /// The first cue where the standby can rest.
    pub fn first_rest(&self) -> Option<CueId> {
        self.rest_from(0, Vec::new())
    }

    /// `passed`: those that are not looked at.
    fn rest_from(&self, mut index: usize, mut passed: Vec<CueId>) -> Option<CueId> {
        let mut jumped = Vec::new();
        loop {
            let cue = self.cues.get(index)?;
            if passed.contains(&cue.id) {
                index += 1;
            } else if let Some(to) = self.jump(cue.id).filter(|_| !jumped.contains(&cue.id)) {
                jumped.push(cue.id);
                index = to;
                // They may be fired again from there.
                passed.clear();
            } else if cue.rests() {
                return Some(cue.id);
            } else {
                // What a group holds is left out with it.
                passed.extend(self.members(cue.id).into_iter().map(|(cue, _)| cue));
                index += 1;
            }
        }
    }

    /// The place where a jump leads. `None`: it is not one, it is off, or
    /// its target is not in the list.
    fn jump(&self, id: CueId) -> Option<usize> {
        let cue = self.cue(id).filter(|cue| !cue.off)?;
        match cue.kind {
            CueKind::GoTo(jump) => self.position(jump.target),
            _ => None,
        }
    }

    /// Whether a jump comes back to itself without a cue on the way (R109).
    pub fn is_circle(&self, id: CueId) -> bool {
        let mut seen = Vec::new();
        let mut at = self.jump(id);
        while let Some(cue) = at.and_then(|index| self.cues.get(index)) {
            if cue.id == id {
                return true;
            }
            if cue.rests() || seen.contains(&cue.id) {
                return false;
            }
            seen.push(cue.id);
            let below = || self.position(cue.id)?.checked_add(1);
            at = self.jump(cue.id).or_else(below);
        }
        false
    }

    fn next_but(&self, id: CueId, fired: &[(CueId, Duration)]) -> Option<CueId> {
        let rest = self.cues.iter().skip(self.position(id)?).skip(1);
        // A jump that leads nowhere is not there (R109).
        let nowhere =
            |cue: &Cue| matches!(cue.kind, CueKind::GoTo(_)) && self.jump(cue.id).is_none();
        let mut ids = rest.filter(|cue| !nowhere(cue)).map(|cue| cue.id);
        ids.find(|id| !fired.iter().any(|(cue, _)| cue == id))
    }

    /// All that a group fires, each cue once, with the time from the group to
    /// it (R43, R46). A group inside it adds its own wait, and what is off is
    /// left out (R95). Of another cue, nothing.
    pub fn members(&self, group: CueId) -> Vec<(CueId, Duration)> {
        self.walk(group, |_| Inside::Open)
    }

    /// How a group in order goes (R97). `None`: it is not one.
    pub fn order(&self, id: CueId) -> Option<InOrder> {
        match &self.cue(id)?.kind {
            CueKind::Group(group) => group.order,
            _ => None,
        }
    }

    /// What a group fires by itself: a group in order does the rest. It holds
    /// no other in order, so that it always ends its way down. `in_order`:
    /// it is inside one.
    pub fn fires(&self, group: CueId, in_order: bool) -> Vec<(CueId, Duration)> {
        if self.order(group).is_none() {
            return self.walk(group, |cue| match (self.order(cue), in_order) {
                (None, _) => Inside::Open,
                (Some(_), false) => Inside::Keep,
                (Some(_), true) => Inside::LeaveOut,
            });
        }
        let Some(CueKind::Group(held)) = self.cue(group).map(|cue| &cue.kind) else {
            return Vec::new();
        };
        let mut items: Vec<(CueId, Duration)> = Vec::new();
        for cue in held.cues.iter().filter_map(|id| self.cue(*id)) {
            let is_new = !items.iter().any(|(id, _)| *id == cue.id);
            if cue.rests() && is_new && self.order(cue.id).is_none() {
                items.push((cue.id, Duration::from_millis(cue.wait_ms.into())));
            }
        }
        items
    }

    /// Whether some cue of a group in order would never sound (R99).
    pub fn is_blocked(&self, group: CueId) -> bool {
        let Some(CueKind::Group(held)) = self.cue(group).map(|cue| &cue.kind) else {
            return false;
        };
        let Some(order) = held.order else {
            return false;
        };
        let is_in_order = |id: CueId| {
            let inside = self.walk(id, |cue| match self.order(cue) {
                Some(_) => Inside::Keep,
                None => Inside::Open,
            });
            self.order(id).is_some() || inside.iter().any(|(id, _)| self.order(*id).is_some())
        };
        let never_ends = |id: CueId| match self.cue(id) {
            Some(cue) if matches!(cue.kind, CueKind::Group(_)) => {
                let mut leaves = self.members(id).into_iter();
                leaves.any(|(id, _)| self.cue(id).is_some_and(Cue::never_ends))
            }
            Some(cue) => cue.never_ends(),
            None => false,
        };
        let items = self.fires(group, false);
        let more = usize::from(order.times == 1);
        let before_another = items.len().saturating_sub(more);
        held.cues.iter().any(|id| is_in_order(*id))
            || items
                .iter()
                .take(before_another)
                .any(|(id, _)| never_ends(*id))
    }

    fn walk(&self, group: CueId, inside: impl Fn(CueId) -> Inside) -> Vec<(CueId, Duration)> {
        if !self
            .cue(group)
            .is_some_and(|cue| matches!(cue.kind, CueKind::Group(_)))
        {
            return Vec::new();
        }
        let mut seen = vec![group];
        let mut members = Vec::new();
        let mut open = vec![(group, Duration::ZERO)];
        while let Some((id, start)) = open.pop() {
            let Some(cue) = self.cue(id) else { continue };
            let held = match &cue.kind {
                CueKind::Group(held) => match inside(id) {
                    _ if id == group => held,
                    Inside::Open => held,
                    Inside::Keep => {
                        members.push((id, start));
                        continue;
                    }
                    Inside::LeaveOut => continue,
                },
                // The standby goes through it, and nothing fires it (R110).
                CueKind::GoTo(_) => continue,
                _ => {
                    members.push((id, start));
                    continue;
                }
            };
            // The last one is opened first.
            for id in held.cues.iter().rev() {
                if let Some(cue) = self.cue(*id).filter(|cue| !cue.off && !seen.contains(id)) {
                    seen.push(*id);
                    let wait = Duration::from_millis(cue.wait_ms.into());
                    open.push((*id, start + wait));
                }
            }
        }
        members
    }

    /// Adds a cue at the end.
    pub fn push(&mut self, cue: NewCue) -> CueId {
        self.insert(usize::MAX, cue)
    }

    /// Adds a cue as a row, or at the end when it is past it.
    pub fn insert(&mut self, index: usize, cue: NewCue) -> CueId {
        let cue = self.give_id(cue);
        let id = cue.id;
        let mut items = self.items();
        group::put(&mut items, index, vec![Item::Cue(Arc::new(cue))], None);
        self.set_items(items);
        id
    }

    /// Adds a cue to a group of the list, as a row of its block. Past its
    /// end, it is the last one.
    pub fn insert_into(&mut self, group: CueId, index: usize, cue: NewCue) -> CueId {
        let end = self.cue_end(group).unwrap_or(usize::MAX);
        let start = self.cue_row(group).map_or(end, |row| row + 1);
        let cue = self.give_id(cue);
        let id = cue.id;
        let mut items = self.items();
        let at = index.clamp(start.min(end), end);
        group::put(&mut items, at, vec![Item::Cue(Arc::new(cue))], Some(group));
        self.set_items(items);
        id
    }

    /// Adds a cue to the panel, or at its end when `index` is past it.
    pub fn insert_button(&mut self, index: usize, cue: NewCue, page: String) -> CueId {
        let cue = Arc::new(self.give_id(cue));
        let id = cue.id;
        let button = Button {
            cue,
            key: String::new(),
            again: Again::default(),
            page,
        };
        self.panel.insert(index.min(self.panel.len()), button);
        id
    }

    fn give_id(&mut self, cue: NewCue) -> Cue {
        let id = CueId(self.free_id());
        let NewCue {
            number,
            name,
            notes,
            colour,
            wait_ms,
            then,
            kind,
        } = cue;
        Cue {
            id,
            number,
            name,
            notes,
            colour,
            wait_ms,
            then,
            off: false,
            at: None,
            kind,
        }
    }

    /// Adds a scene as a row. What follows it, up to the next one of its
    /// level, is from now on its own.
    pub fn insert_scene(&mut self, index: usize, scene: NewScene) -> SceneId {
        let id = SceneId(self.free_id());
        let NewScene {
            number,
            name,
            depth,
        } = scene;
        let scene = Scene {
            id,
            number,
            name,
            depth,
            at: 0,
        };
        let mut items = self.items();
        group::put(&mut items, index, vec![Item::Scene(scene)], None);
        self.set_items(items);
        id
    }

    pub fn add_output(&mut self, name: &str, layout: Layout) -> OutputId {
        let id = OutputId(self.free_id());
        self.outputs.push(Output {
            id,
            name: name.to_owned(),
            layout,
        });
        id
    }

    /// An id never used before. The counter is checked against the ids in
    /// use, because a file may come damaged.
    pub(crate) fn free_id(&mut self) -> u64 {
        let cues = self.all_cues().map(|cue| cue.id.0);
        let outputs = self.outputs.iter().map(|output| output.id.0);
        let scenes = self.scenes.iter().map(|scene| scene.id.0);
        let used = cues.chain(outputs).chain(scenes).max().unwrap_or(0);
        let id = self.next_id.max(used.saturating_add(1));
        self.next_id = id.saturating_add(1);
        id
    }

    /// The counter never goes back, so an undone cue does not give its id
    /// to another one.
    pub(crate) fn keep_ids_of(&mut self, other: &Self) {
        self.next_id = self.next_id.max(other.next_id);
    }

    /// Whether both have the same content, whatever ids they will give.
    pub(crate) fn same_content(&self, other: &Self) -> bool {
        self.name == other.name
            && self.outputs == other.outputs
            && self.cues == other.cues
            && self.scenes == other.scenes
            && self.panel == other.panel
    }
}
