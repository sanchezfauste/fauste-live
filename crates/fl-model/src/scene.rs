//! Scenes: the titles that part the list (R26 to R30). They are kept beside
//! the cues, each one with its place among them, so nothing can fire one.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::{Cue, CueId, Show};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct SceneId(pub u64);

/// A title. It holds what follows it, up to the next one of its level or of
/// a higher one (R26).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    pub id: SceneId,
    /// A label, as that of a cue.
    pub number: String,
    pub name: String,
    /// How many scenes hold this one.
    pub depth: u8,
    /// How many cues of the show come before it.
    pub(crate) at: usize,
}

/// A scene that is not in a show yet, so it has no id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewScene {
    pub number: String,
    pub name: String,
    pub depth: u8,
}

/// A row of the list, as the operator sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Row<'a> {
    Scene(&'a Scene),
    Cue(&'a Arc<Cue>),
}

/// The same, while an edit moves it.
#[derive(Debug, Clone)]
pub(crate) enum Item {
    Scene(Scene),
    Cue(Arc<Cue>),
}

impl Item {
    fn depth(&self) -> Option<u8> {
        match self {
            Self::Scene(scene) => Some(scene.depth),
            Self::Cue(_) => None,
        }
    }

    fn number(&self) -> &str {
        match self {
            Self::Scene(scene) => &scene.number,
            Self::Cue(cue) => &cue.number,
        }
    }

    fn set_number(&mut self, number: String) {
        match self {
            Self::Scene(scene) => scene.number = number,
            Self::Cue(cue) if cue.number != number => Arc::make_mut(cue).number = number,
            Self::Cue(_) => {}
        }
    }
}

impl Show {
    /// The cues and the titles, in order. The indexes of [`crate::Edit`]
    /// count these rows.
    pub fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        let mut scenes = self.scenes.iter().peekable();
        let mut cues = self.cues.iter().enumerate().peekable();
        std::iter::from_fn(move || {
            let next = cues.peek().map_or(usize::MAX, |(index, _)| *index);
            if let Some(scene) = scenes.next_if(|scene| scene.at <= next) {
                return Some(Row::Scene(scene));
            }
            cues.next().map(|(_, cue)| Row::Cue(cue))
        })
    }

    /// The scenes that hold a cue.
    pub fn holders(&self, id: CueId) -> Vec<SceneId> {
        let mut holders: Vec<&Scene> = Vec::new();
        for row in self.rows() {
            match row {
                Row::Cue(cue) if cue.id == id => return holders.iter().map(|s| s.id).collect(),
                Row::Cue(_) => {}
                Row::Scene(scene) => {
                    holders.retain(|above| above.depth < scene.depth);
                    holders.push(scene);
                }
            }
        }
        Vec::new()
    }

    /// The first cue of the scene that holds what is before a place among the
    /// cues.
    pub fn scene_start(&self, until: usize) -> usize {
        let starts = self.scenes.iter().map(|scene| scene.at);
        starts.filter(|at| *at < until).max().unwrap_or(0)
    }

    pub fn scene(&self, id: SceneId) -> Option<&Scene> {
        self.scenes.iter().find(|scene| scene.id == id)
    }

    /// The row of a cue.
    pub fn cue_row(&self, id: CueId) -> Option<usize> {
        self.rows()
            .position(|row| matches!(row, Row::Cue(cue) if cue.id == id))
    }

    /// The row of a scene, and the first one that it does not hold.
    pub fn scene_rows(&self, id: SceneId) -> Option<(usize, usize)> {
        let items = self.items();
        let start = position(&items, id)?;
        Some((start, block_end(&items, start)))
    }

    pub(crate) fn items(&self) -> Vec<Item> {
        let own = |row: Row<'_>| match row {
            Row::Scene(scene) => Item::Scene(scene.clone()),
            Row::Cue(cue) => Item::Cue(cue.clone()),
        };
        self.rows().map(own).collect()
    }

    /// Puts the rows back. No level is skipped: what loses the scene that
    /// held it goes up.
    pub(crate) fn set_items(&mut self, items: Vec<Item>) {
        self.cues.clear();
        self.scenes.clear();
        let mut holding: Vec<u8> = Vec::new();
        for item in items {
            match item {
                Item::Cue(cue) => self.cues.push(cue),
                Item::Scene(mut scene) => {
                    while holding.last().is_some_and(|above| *above >= scene.depth) {
                        holding.pop();
                    }
                    let depth = u8::try_from(holding.len()).unwrap_or(u8::MAX);
                    holding.push(scene.depth);
                    scene.depth = depth;
                    scene.at = self.cues.len();
                    self.scenes.push(scene);
                }
            }
        }
    }

    /// Makes good the scenes of a file, which may come damaged: their places,
    /// their levels, and ids that others have.
    pub fn tidy_scenes(&mut self) {
        self.scenes.sort_by_key(|scene| scene.at);
        let cues = self.cues.iter().map(|cue| cue.id.0);
        let mut seen: std::collections::HashSet<u64> = cues
            .chain(self.outputs.iter().map(|output| output.id.0))
            .collect();
        for index in 0..self.scenes.len() {
            let repeated = self.scenes.get(index).is_some_and(|s| !seen.insert(s.id.0));
            if repeated {
                let id = self.free_id();
                seen.insert(id);
                if let Some(scene) = self.scenes.get_mut(index) {
                    scene.id = SceneId(id);
                }
            }
        }
        let items = self.items();
        self.set_items(items);
    }

    /// The number to offer to a cue that goes into a row (R29). Empty when
    /// its scene has none.
    pub fn next_cue_number(&self, index: usize) -> String {
        next_cue_number(&self.items(), index)
    }

    /// The number to offer to a scene of a level that goes into a row.
    pub fn next_scene_number(&self, index: usize, depth: u8) -> String {
        let items = self.items();
        let before = items.get(..index.min(items.len())).unwrap_or_default();
        let holds = |item: &Item| item.depth().is_some_and(|above| above < depth);
        next_number(&items, before.iter().rposition(holds))
    }
}

pub(crate) fn next_cue_number(items: &[Item], index: usize) -> String {
    let before = items.get(..index.min(items.len())).unwrap_or_default();
    let holder = before.iter().rposition(|item| item.depth().is_some());
    next_number(items, holder)
}

pub(crate) fn position(items: &[Item], id: SceneId) -> Option<usize> {
    items
        .iter()
        .position(|item| matches!(item, Item::Scene(scene) if scene.id == id))
}

/// The first row that the scene in `start` does not hold.
pub(crate) fn block_end(items: &[Item], start: usize) -> usize {
    let Some(depth) = items.get(start).and_then(Item::depth) else {
        return start.saturating_add(1).min(items.len());
    };
    let rest = items.iter().enumerate().skip(start.saturating_add(1));
    rest.filter(|(_, item)| item.depth().is_some_and(|other| other <= depth))
        .map(|(index, _)| index)
        .next()
        .unwrap_or(items.len())
}

/// The first row from `index` where a scene of this level leaves to the
/// others the cues that they have (R28).
pub(crate) fn landing(items: &[Item], index: usize, depth: u8) -> usize {
    let rest = items.iter().enumerate().skip(index);
    rest.filter(|(_, item)| item.depth().is_some_and(|other| other <= depth))
        .map(|(index, _)| index)
        .next()
        .unwrap_or(items.len())
}

fn next_number(items: &[Item], holder: Option<usize>) -> String {
    let prefix = match holder.and_then(|index| items.get(index)) {
        Some(scene) if scene.number().is_empty() => return String::new(),
        Some(scene) => format!("{}.", scene.number()),
        None => String::new(),
    };
    let last = held(items, holder)
        .into_iter()
        .filter_map(|index| {
            items
                .get(index)?
                .number()
                .strip_prefix(&prefix)?
                .parse()
                .ok()
        })
        .max()
        .unwrap_or(0_u64);
    let next = last.checked_add(1);
    next.map_or_else(String::new, |next| format!("{prefix}{next}"))
}

/// The rows right under a scene, or right under the show.
fn held(items: &[Item], holder: Option<usize>) -> Vec<usize> {
    let mut index = holder.map_or(0, |holder| holder.saturating_add(1));
    let end = holder.map_or(items.len(), |holder| block_end(items, holder));
    let mut rows = Vec::new();
    while index < end {
        rows.push(index);
        index = block_end(items, index);
    }
    rows
}

/// Gives numbers in order to all that a scene holds, or to the whole show
/// (R30).
pub(crate) fn renumber(items: &mut [Item], holder: Option<usize>) {
    let mut holders = vec![holder];
    while let Some(holder) = holders.pop() {
        let scene = holder.and_then(|index| items.get(index));
        let prefix = match scene.map(Item::number) {
            Some("") | None => String::new(),
            Some(number) => format!("{number}."),
        };
        for (n, index) in held(items, holder).into_iter().enumerate() {
            let Some(item) = items.get_mut(index) else {
                continue;
            };
            item.set_number(format!("{prefix}{}", n + 1));
            if item.depth().is_some() {
                holders.push(Some(index));
            }
        }
    }
}
