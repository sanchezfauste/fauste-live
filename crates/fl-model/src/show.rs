//! The document: cues and outputs.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::scene::Item;
use crate::{Channels, Level, NewScene, Part, Scene, SceneId};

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
    Blue,
    Violet,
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
    pub kind: CueKind,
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
}

impl Cue {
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
            like == *self && own.file == new.file && own.part == new.part && own.duck == new.duck
        }
    }

    /// The audio file it plays, if it plays one.
    pub fn file(&self) -> Option<&PathBuf> {
        match &self.kind {
            CueKind::Audio(audio) => Some(&audio.file),
            _ => None,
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
                .map(|output| Send {
                    output: output.id,
                    level: Level::UNITY,
                })
                .into_iter()
                .collect(),
            part: Part::default(),
            channels: None,
            duck: None,
        }
    }
}

/// The level of a cue into an output.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Send {
    pub output: OutputId,
    pub level: Level,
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
    pub level: Level,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaveCue {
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
    #[default]
    Restart,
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

    /// The cue after `id` in the list.
    pub fn next_after(&self, id: CueId) -> Option<CueId> {
        let next = self.position(id)?.checked_add(1)?;
        self.cues.get(next).map(|cue| cue.id)
    }

    /// The cue that comes after `id` for a chain (R42): the next one of the
    /// list. What a group fires is not after it (R43).
    pub fn following(&self, id: CueId) -> Option<CueId> {
        self.next_but(id, &self.members(id))
    }

    /// The first cue after `id` that firing it does not fire (R42).
    pub fn after_chain(&self, mut id: CueId) -> Option<CueId> {
        let mut fired = self.members(id);
        while self.cue(id)?.then != Then::Nothing {
            id = self.following(id)?;
            fired.extend(self.members(id));
        }
        self.next_but(id, &fired)
    }

    fn next_but(&self, id: CueId, fired: &[(CueId, Duration)]) -> Option<CueId> {
        let rest = self.cues.iter().skip(self.position(id)?).skip(1);
        let mut ids = rest.map(|cue| cue.id);
        ids.find(|id| !fired.iter().any(|(cue, _)| cue == id))
    }

    /// All that a group fires, each cue once, with the time from the group to
    /// it (R43, R46). A group inside it adds its own wait. Of another cue,
    /// nothing.
    pub fn members(&self, group: CueId) -> Vec<(CueId, Duration)> {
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
            let CueKind::Group(held) = &cue.kind else {
                members.push((id, start));
                continue;
            };
            // The last one is opened first.
            for id in held.cues.iter().rev() {
                if let Some(cue) = self.cue(*id).filter(|_| !seen.contains(id)) {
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
        items.insert(index.min(items.len()), Item::Cue(Arc::new(cue)));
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
        items.insert(index.min(items.len()), Item::Scene(scene));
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
