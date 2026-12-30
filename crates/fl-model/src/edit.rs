use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::group;
use crate::scene::{self, Item};
use crate::{
    Again, AudioCue, Button, Cue, CueId, CueKind, FadeCue, Layout, Level, NewCue, NewScene, Output,
    OutputId, Scene, SceneId, Show,
};

/// A change of the show. One that names something that is not there does
/// nothing. The indexes count the rows of [`Show::rows`], and `to` those that
/// are left without what moves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Edit {
    Rename(String),
    AddCue {
        index: usize,
        cue: NewCue,
    },
    /// To a group of the list, as a row of it (R152).
    AddInto {
        group: CueId,
        index: usize,
        cue: NewCue,
    },
    /// A new group in the place of the first of these cues, with all of them
    /// (R154).
    Gather {
        cues: Vec<CueId>,
        group: NewCue,
    },
    /// To the end of a group of the list (R153).
    PutInto {
        group: CueId,
        cues: Vec<CueId>,
    },
    /// Out of the group where they are seen, after it (R153).
    TakeOut(Vec<CueId>),
    /// The level that the loudness of new cues asks for, as if they had
    /// entered with it: it is no step of undo (R157).
    MatchNew(Vec<(CueId, Level)>),
    /// A group leaves its cues in their rows (R154).
    RemoveCue(CueId),
    RemoveCues(Vec<CueId>),
    MoveCue {
        cue: CueId,
        to: usize,
    },
    /// Together, in the order that they had.
    MoveCues {
        cues: Vec<CueId>,
        to: usize,
    },
    UpdateCue(Cue),
    /// Several, in one step of undo.
    UpdateCues(Vec<Cue>),
    /// A copy after a cue, or after a button without its key (R111).
    Duplicate(CueId),
    /// Copies of cues of the list, together after the last of them (R151).
    DuplicateCues(Vec<CueId>),
    /// To the panel. The indexes count its buttons.
    AddButton {
        index: usize,
        cue: NewCue,
        page: String,
    },
    MoveButton {
        cue: CueId,
        to: usize,
    },
    /// How it is pressed. Its cue changes with `UpdateCue`.
    UpdateButton {
        cue: CueId,
        key: String,
        again: Again,
        page: String,
    },
    /// Does nothing if there is one with the new name.
    RenamePage {
        from: String,
        to: String,
    },
    AddScene {
        index: usize,
        scene: NewScene,
    },
    /// Its number, its name and its level. The scenes that it holds change
    /// their level with it.
    UpdateScene(Scene),
    /// With all that it holds.
    MoveScene {
        scene: SceneId,
        to: usize,
    },
    RemoveScene {
        scene: SceneId,
        with_contents: bool,
    },
    /// All that a scene holds, or the whole show.
    Renumber(Option<SceneId>),
    AddOutput {
        name: String,
        layout: Layout,
    },
    UpdateOutput(Output),
    RemoveOutput(OutputId),
}

impl Edit {
    pub(crate) fn apply(self, show: &mut Show) {
        let before = show.held();
        self.change(show);
        show.order_what_met(&before);
    }

    fn change(self, show: &mut Show) {
        match self {
            Self::Rename(name) => show.name = name,
            Self::AddCue { index, cue } => {
                show.insert(index, cue);
            }
            Self::AddInto { group, index, cue } => {
                show.insert_into(group, index, cue);
            }
            Self::Gather { cues, group } => gather(show, &cues, group),
            Self::PutInto { group, cues } => put_into(show, group, &cues),
            Self::TakeOut(cues) => take_out(show, &cues),
            Self::MatchNew(levels) => match_new(show, &levels),
            Self::RemoveCue(id) => remove_cues(show, &[id]),
            Self::RemoveCues(ids) => remove_cues(show, &ids),
            Self::MoveCue { cue, to } => move_cues(show, &[cue], to),
            Self::MoveCues { cues, to } => move_cues(show, &cues, to),
            Self::UpdateCue(new) => update_cue(show, new),
            Self::UpdateCues(new) => {
                for new in new {
                    update_cue(show, new);
                }
            }
            Self::Duplicate(id) => duplicate(show, id),
            Self::DuplicateCues(ids) => duplicate_cues(show, &ids),
            Self::AddButton { index, cue, page } => {
                show.insert_button(index, cue, page);
            }
            Self::MoveButton { cue, to } => {
                let from = show.panel.iter().position(|b| b.cue.id == cue);
                if let Some(from) = from {
                    let moved = show.panel.remove(from);
                    show.panel.insert(to.min(show.panel.len()), moved);
                }
            }
            Self::RenamePage { from, to } => {
                if !show.pages().contains(&to.as_str()) {
                    for button in show.panel.iter_mut().filter(|b| b.page == from) {
                        button.page.clone_from(&to);
                    }
                }
            }
            Self::UpdateButton {
                cue,
                key,
                again,
                page,
            } => {
                if show.button(cue).is_none() {
                    return;
                }
                for button in &mut show.panel {
                    if button.cue.id == cue {
                        button.key.clone_from(&key);
                        button.again = again;
                        button.page.clone_from(&page);
                    } else if button.key == key {
                        // One key does one thing.
                        button.key.clear();
                    }
                }
            }
            Self::AddScene { index, scene } => {
                show.insert_scene(index, scene);
            }
            Self::UpdateScene(new) => update_scene(show, new),
            Self::MoveScene { scene, to } => move_scene(show, scene, to),
            Self::RemoveScene {
                scene,
                with_contents,
            } => remove_scene(show, scene, with_contents),
            Self::Renumber(scene) => {
                let mut items = show.items();
                let holder = scene.map(|id| scene::position(&items, id));
                // A scene that is not there is not the whole show.
                if holder != Some(None) {
                    scene::renumber(&mut items, holder.flatten());
                    show.set_items(items);
                }
            }
            Self::AddOutput { name, layout } => {
                show.add_output(&name, layout);
            }
            Self::UpdateOutput(new) => {
                if let Some(output) = show.outputs.iter_mut().find(|o| o.id == new.id) {
                    *output = new;
                }
            }
            Self::RemoveOutput(id) => remove_output(show, id),
        }
    }
}

fn remove_cues(show: &mut Show, ids: &[CueId]) {
    let mut items = show.items();
    // The inner ones first: the group where one is seen takes what it held
    // (R154).
    let mut order = ids.to_vec();
    order.sort_by_key(|id| std::cmp::Reverse(show.cue_row(*id)));
    for id in order {
        let Some(holder) = show.holder(id) else {
            continue;
        };
        let left = group_of(&mut items, id).map_or_else(Vec::new, |group| group.cues.clone());
        if let Some(group) = group_of(&mut items, holder)
            && let Some(at) = group.cues.iter().position(|cue| *cue == id)
        {
            // One in order holds no other (R97).
            let nests = |cue: CueId| group.order.is_some() && show.order(cue).is_some();
            let goes = |cue: &CueId| !group.cues.contains(cue) && !nests(*cue);
            let new: Vec<CueId> = left.into_iter().filter(goes).collect();
            group.cues.splice(at..=at, new);
        }
    }
    items.retain(|item| !is_any(item, ids));
    show.set_items(items);
    show.panel.retain(|button| !ids.contains(&button.cue.id));
}

/// What a group has in its block goes with it (R153).
fn move_cues(show: &mut Show, ids: &[CueId], to: usize) {
    let mut items = show.items();
    let moved = group::take(&mut items, ids);
    group::put(&mut items, to, moved, None);
    show.set_items(items);
}

fn put_into(show: &mut Show, id: CueId, ids: &[CueId]) {
    let mut items = show.items();
    let mut moved = group::take(&mut items, ids);
    // A group does not go into itself.
    if !items.iter().any(|item| is_cue(item, id)) {
        return;
    }
    // Each with its block, in the order in which they are given.
    let mut tops = group::tops(&moved);
    tops.sort_by_key(|top| ids.iter().position(|id| id == top));
    for top in tops {
        let one = group::take(&mut moved, &[top]);
        let row = items.iter().position(|item| is_cue(item, id));
        let end = row.map_or(items.len(), |row| group::block_end(&items, row));
        group::put(&mut items, end, one, Some(id));
    }
    show.set_items(items);
}

fn take_out(show: &mut Show, ids: &[CueId]) {
    // The last one first: each goes right after the group.
    let mut ids: Vec<CueId> = ids.to_vec();
    ids.sort_by_key(|id| std::cmp::Reverse(show.cue_row(*id)));
    for id in ids {
        let Some(holder) = show.holder(id) else {
            continue;
        };
        let mut items = show.items();
        let moved = group::take(&mut items, &[id]);
        if let Some(row) = items.iter().position(|item| is_cue(item, holder)) {
            let end = group::block_end(&items, row);
            group::put(&mut items, end, moved, None);
            show.set_items(items);
        }
    }
}

fn gather(show: &mut Show, ids: &[CueId], new: NewCue) {
    let mut items = show.items();
    let goes = |item: &Item| match item {
        // A jump goes in no group (R110).
        Item::Cue(cue) => ids.contains(&cue.id) && !matches!(cue.kind, CueKind::GoTo(_)),
        Item::Scene(_) => false,
    };
    let Some(at) = items.iter().position(goes) else {
        return;
    };
    let own: Vec<CueId> = items.iter().filter(|i| goes(i)).filter_map(id_of).collect();
    let moved = group::take(&mut items, &own);
    show.set_items(items);
    let id = show.insert(at, new);
    let mut items = show.items();
    if let Some(row) = items.iter().position(|item| is_cue(item, id)) {
        group::put(&mut items, row + 1, moved, Some(id));
    }
    show.set_items(items);
}

/// Only what is as it entered: the operator may have changed it.
fn match_new(show: &mut Show, levels: &[(CueId, Level)]) {
    for (id, level) in levels {
        if let Some(cue) = show.all_cues_mut().find(|cue| cue.id == *id)
            && matches!(&cue.kind, CueKind::Audio(audio) if audio.level == Level::UNITY)
            && let CueKind::Audio(audio) = &mut Arc::make_mut(cue).kind
        {
            audio.level = *level;
        }
    }
}

fn duplicate(show: &mut Show, id: CueId) {
    let Some(index) = show.panel.iter().position(|b| b.cue.id == id) else {
        duplicate_cues(show, &[id]);
        return;
    };
    let new = CueId(show.free_id());
    if let Some(button) = show.panel.get(index).cloned() {
        let mut copy = Cue::clone(&button.cue);
        copy.id = new;
        copy.at = None;
        let button = Button {
            cue: Arc::new(copy),
            key: String::new(),
            ..button
        };
        show.panel.insert(index + 1, button);
    }
}

fn duplicate_cues(show: &mut Show, ids: &[CueId]) {
    let mut items = show.items();
    // A group is copied with its block.
    let mut copies = group::take(&mut items.clone(), ids);
    let Some(last) = group::tops(&copies).pop() else {
        return;
    };
    let old: Vec<CueId> = copies.iter().filter_map(id_of).collect();
    let mut new_ids: HashMap<CueId, CueId> = HashMap::new();
    for id in old {
        new_ids.insert(id, CueId(show.free_id()));
    }
    for item in &mut copies {
        let Item::Cue(cue) = item else { continue };
        let cue = Arc::make_mut(cue);
        if let Some(id) = new_ids.get(&cue.id) {
            cue.id = *id;
        }
        // Nothing is fired twice by mistake (R111).
        cue.at = None;
        for target in cue.kind.targets_mut() {
            if let Some(new) = new_ids.get(target) {
                *target = *new;
            }
        }
    }
    let Some(row) = items.iter().position(|item| is_cue(item, last)) else {
        return;
    };
    let first = group::block_end(&items, row);
    // They are numbered one after another.
    let mut numbered = items.clone();
    for (at, item) in (first..).zip(&mut copies) {
        if let Item::Cue(cue) = item {
            Arc::make_mut(cue).number = scene::next_cue_number(&numbered, at);
        }
        numbered.insert(at, item.clone());
    }
    // In the group where the last one is seen, if it is in one.
    group::put(&mut items, first, copies, show.holder(last));
    show.set_items(items);
}

fn id_of(item: &Item) -> Option<CueId> {
    match item {
        Item::Cue(cue) => Some(cue.id),
        Item::Scene(_) => None,
    }
}

fn group_of(items: &mut [Item], id: CueId) -> Option<&mut crate::GroupCue> {
    let Item::Cue(cue) = items.iter_mut().find(|item| is_cue(item, id))? else {
        return None;
    };
    match &mut Arc::make_mut(cue).kind {
        CueKind::Group(group) => Some(group),
        _ => None,
    }
}

fn is_cue(item: &Item, id: CueId) -> bool {
    matches!(item, Item::Cue(cue) if cue.id == id)
}

fn is_any(item: &Item, ids: &[CueId]) -> bool {
    matches!(item, Item::Cue(cue) if ids.contains(&cue.id))
}

fn update_cue(show: &mut Show, new: Cue) {
    if let Some(cue) = show.all_cues_mut().find(|cue| cue.id == new.id) {
        *cue = Arc::new(new);
    }
}

fn update_scene(show: &mut Show, new: Scene) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, new.id) else {
        return;
    };
    let end = scene::block_end(&items, start);
    let Some(old) = show.scene(new.id).map(|scene| scene.depth) else {
        return;
    };
    for item in items.iter_mut().take(end).skip(start) {
        if let Item::Scene(scene) = item {
            let inside = scene.depth.saturating_sub(old);
            scene.depth = new.depth.saturating_add(inside);
            if scene.id == new.id {
                scene.number.clone_from(&new.number);
                scene.name.clone_from(&new.name);
            }
        }
    }
    show.set_items(items);
}

fn move_scene(show: &mut Show, id: SceneId, to: usize) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, id) else {
        return;
    };
    let Some(depth) = show.scene(id).map(|scene| scene.depth) else {
        return;
    };
    let end = scene::block_end(&items, start);
    let moved: Vec<Item> = items.drain(start..end).collect();
    let to = scene::landing(&items, to, depth);
    items.splice(to..to, moved);
    show.set_items(items);
}

fn remove_scene(show: &mut Show, id: SceneId, with_contents: bool) {
    let mut items = show.items();
    let Some(start) = scene::position(&items, id) else {
        return;
    };
    let end = if with_contents {
        scene::block_end(&items, start)
    } else {
        start + 1
    };
    items.drain(start..end);
    show.set_items(items);
}

fn remove_output(show: &mut Show, id: OutputId) {
    show.outputs.retain(|output| output.id != id);
    for cue in show.all_cues_mut() {
        let sends = match &cue.kind {
            CueKind::Audio(audio) => &audio.sends,
            CueKind::Fade(fade) => &fade.sends,
            _ => continue,
        };
        if !sends.iter().any(|send| send.output == id) {
            continue;
        }
        if let CueKind::Audio(AudioCue { sends, .. }) | CueKind::Fade(FadeCue { sends, .. }) =
            &mut Arc::make_mut(cue).kind
        {
            sends.retain(|send| send.output != id);
        }
    }
}
