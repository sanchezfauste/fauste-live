//! The document: cues and outputs.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::scene::Item;
use crate::{Level, NewScene, Part, Scene, SceneId};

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
    pub kind: CueKind,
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
            like == *self && own.file == new.file && own.part == new.part
        }
    }

    /// The audio file it plays, if it plays one.
    pub fn file(&self) -> Option<&PathBuf> {
        match &self.kind {
            CueKind::Audio(audio) => Some(&audio.file),
            CueKind::Fade(_) | CueKind::Stop(_) | CueKind::Leave(_) => None,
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
    pub kind: CueKind,
}

impl NewCue {
    pub fn new(name: &str, kind: CueKind) -> Self {
        Self {
            number: String::new(),
            name: name.to_owned(),
            notes: String::new(),
            colour: None,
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub name: String,
    pub outputs: Vec<Output>,
    /// Shared, so that a step of undo costs little.
    pub cues: Vec<Arc<Cue>>,
    /// The titles that part the list, in order (R26).
    #[serde(default)]
    pub scenes: Vec<Scene>,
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
        let cues = self.cues.iter().map(|cue| cue.id.0);
        let outputs = self.outputs.iter().map(|output| output.id.0);
        let mut seen = std::collections::HashSet::new();
        match cues.chain(outputs).find(|id| !seen.insert(*id)) {
            Some(id) => Err(format!("the id {id} is repeated")),
            None => Ok(()),
        }
    }

    pub fn cue(&self, id: CueId) -> Option<&Cue> {
        self.cues.iter().find(|cue| cue.id == id).map(Arc::as_ref)
    }

    pub fn position(&self, id: CueId) -> Option<usize> {
        self.cues.iter().position(|cue| cue.id == id)
    }

    /// The cue after `id` in the list.
    pub fn next_after(&self, id: CueId) -> Option<CueId> {
        let next = self.position(id)?.checked_add(1)?;
        self.cues.get(next).map(|cue| cue.id)
    }

    /// Adds a cue at the end.
    pub fn push(&mut self, cue: NewCue) -> CueId {
        self.insert(usize::MAX, cue)
    }

    /// Adds a cue as a row, or at the end when it is past it.
    pub fn insert(&mut self, index: usize, cue: NewCue) -> CueId {
        let id = CueId(self.free_id());
        let NewCue {
            number,
            name,
            notes,
            colour,
            kind,
        } = cue;
        let cue = Cue {
            id,
            number,
            name,
            notes,
            colour,
            kind,
        };
        let mut items = self.items();
        items.insert(index.min(items.len()), Item::Cue(Arc::new(cue)));
        self.set_items(items);
        id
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
        let cues = self.cues.iter().map(|cue| cue.id.0);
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
    }
}
